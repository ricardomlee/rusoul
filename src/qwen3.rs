use std::fs::File;
use std::path::PathBuf;
use std::time::Instant;

use anyhow::{bail, Context, Result};
use candle::quantized::gguf_file;
use candle::{Device, Tensor};
use candle_transformers::generation::{LogitsProcessor, Sampling};
use candle_transformers::models::quantized_qwen3::ModelWeights as Qwen3;
use clap::ValueEnum;
use hf_hub::{api::sync::Api, Repo, RepoType};
use tokenizers::Tokenizer;

use crate::dialogue::{DialogueModel, GenerationOptions, GenerationStats, Message, Role};
use crate::token_output_stream::TokenOutputStream;

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Qwen3Size {
    #[value(name = "0.6b")]
    Small,
    #[value(name = "1.7b")]
    Light,
    #[value(name = "4b")]
    Default,
    #[value(name = "8b")]
    Quality,
}

impl Qwen3Size {
    pub fn label(self) -> &'static str {
        match self {
            Self::Small => "0.6B",
            Self::Light => "1.7B",
            Self::Default => "4B",
            Self::Quality => "8B",
        }
    }

    fn tokenizer_repo(self) -> &'static str {
        match self {
            Self::Small => "Qwen/Qwen3-0.6B",
            Self::Light => "Qwen/Qwen3-1.7B",
            Self::Default => "Qwen/Qwen3-4B",
            Self::Quality => "Qwen/Qwen3-8B",
        }
    }

    fn quantized_model(self) -> (&'static str, &'static str) {
        match self {
            Self::Small => ("unsloth/Qwen3-0.6B-GGUF", "Qwen3-0.6B-Q4_K_M.gguf"),
            Self::Light => ("unsloth/Qwen3-1.7B-GGUF", "Qwen3-1.7B-Q4_K_M.gguf"),
            Self::Default => ("unsloth/Qwen3-4B-GGUF", "Qwen3-4B-Q4_K_M.gguf"),
            Self::Quality => ("unsloth/Qwen3-8B-GGUF", "Qwen3-8B-Q4_K_M.gguf"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum ComputeDevice {
    Auto,
    Cpu,
    Cuda,
}

#[derive(Debug, Clone)]
pub struct Qwen3Config {
    pub size: Qwen3Size,
    pub device: ComputeDevice,
    pub model_path: Option<PathBuf>,
    pub tokenizer_path: Option<PathBuf>,
}

impl Default for Qwen3Config {
    fn default() -> Self {
        Self {
            size: Qwen3Size::Small,
            device: ComputeDevice::Auto,
            model_path: None,
            tokenizer_path: None,
        }
    }
}

pub struct CandleQwen3 {
    model: Qwen3,
    tokenizer: Tokenizer,
    device: Device,
    size: Qwen3Size,
}

impl CandleQwen3 {
    pub fn load(config: &Qwen3Config) -> Result<Self> {
        let device = select_device(config.device)?;
        let model_path = match &config.model_path {
            Some(path) => path.clone(),
            None => download_model(config.size)?,
        };
        let tokenizer_path = match &config.tokenizer_path {
            Some(path) => path.clone(),
            None => download_tokenizer(config.size)?,
        };

        let tokenizer = Tokenizer::from_file(&tokenizer_path).map_err(anyhow::Error::msg)?;
        let mut file = File::open(&model_path)
            .with_context(|| format!("failed to open model {}", model_path.display()))?;
        let content =
            gguf_file::Content::read(&mut file).map_err(|error| error.with_path(&model_path))?;
        let model = Qwen3::from_gguf(content, &mut file, &device)
            .with_context(|| format!("failed to load Qwen3 {}", config.size.label()))?;

        Ok(Self {
            model,
            tokenizer,
            device,
            size: config.size,
        })
    }

    pub fn device_name(&self) -> &'static str {
        match self.device.location() {
            candle::DeviceLocation::Cpu => "CPU",
            candle::DeviceLocation::Cuda { .. } => "CUDA",
            candle::DeviceLocation::Metal { .. } => "Metal",
        }
    }

    pub fn size(&self) -> Qwen3Size {
        self.size
    }
}

impl DialogueModel for CandleQwen3 {
    fn generate(
        &mut self,
        messages: &[Message],
        options: &GenerationOptions,
        on_text: &mut dyn FnMut(&str),
    ) -> Result<GenerationStats> {
        if messages.is_empty() {
            bail!("at least one dialogue message is required");
        }

        self.model.clear_kv_cache();
        let prompt = render_chatml(messages, options.thinking);
        let encoding = self
            .tokenizer
            .encode(prompt, true)
            .map_err(anyhow::Error::msg)?;
        let prompt_tokens = encoding.get_ids();
        let mut output = TokenOutputStream::new(self.tokenizer.clone());
        let eos = output
            .token_id("<|im_end|>")
            .context("Qwen3 tokenizer does not define <|im_end|>")?;
        let mut sampler = create_sampler(options);
        let mut generated = Vec::with_capacity(options.max_new_tokens);
        let mut visible_text = VisibleTextFilter::new(!options.thinking);

        let prompt_started = Instant::now();
        let input = Tensor::new(prompt_tokens, &self.device)?.unsqueeze(0)?;
        let logits = self.model.forward(&input, 0)?.squeeze(0)?;
        let mut next_token = sampler.sample(&logits)?;
        let prompt_time = prompt_started.elapsed();
        let generation_started = Instant::now();

        for index in 0..options.max_new_tokens {
            if next_token == eos {
                break;
            }

            generated.push(next_token);
            if let Some(text) = output.next_token(next_token)? {
                visible_text.push(&text, on_text);
            }

            let input = Tensor::new(&[next_token], &self.device)?.unsqueeze(0)?;
            let logits = self
                .model
                .forward(&input, prompt_tokens.len() + index)?
                .squeeze(0)?;
            let logits = if options.repeat_penalty == 1.0 {
                logits
            } else {
                let start = generated.len().saturating_sub(options.repeat_last_n);
                candle_transformers::utils::apply_repeat_penalty(
                    &logits,
                    options.repeat_penalty,
                    &generated[start..],
                )?
            };
            next_token = sampler.sample(&logits)?;
        }

        if let Some(text) = output.decode_rest()? {
            visible_text.push(&text, on_text);
        }
        visible_text.finish(on_text);

        Ok(GenerationStats {
            prompt_tokens: prompt_tokens.len(),
            generated_tokens: generated.len(),
            prompt_time,
            generation_time: generation_started.elapsed(),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FilterState {
    Checking,
    SuppressingThink,
    Passing,
}

struct VisibleTextFilter {
    state: FilterState,
    buffer: String,
}

impl VisibleTextFilter {
    fn new(strip_thinking: bool) -> Self {
        Self {
            state: if strip_thinking {
                FilterState::Checking
            } else {
                FilterState::Passing
            },
            buffer: String::new(),
        }
    }

    fn push(&mut self, text: &str, on_text: &mut dyn FnMut(&str)) {
        if self.state == FilterState::Passing {
            on_text(text);
            return;
        }

        self.buffer.push_str(text);
        if self.state == FilterState::Checking {
            if "<think>".starts_with(&self.buffer) {
                return;
            }
            if self.buffer.starts_with("<think>") {
                self.buffer.drain(.."<think>".len());
                self.state = FilterState::SuppressingThink;
            } else {
                self.state = FilterState::Passing;
                on_text(&self.buffer);
                self.buffer.clear();
                return;
            }
        }

        if let Some(end) = self.buffer.find("</think>") {
            let visible = self.buffer[end + "</think>".len()..]
                .trim_start()
                .to_string();
            self.buffer.clear();
            self.state = FilterState::Passing;
            if !visible.is_empty() {
                on_text(&visible);
            }
        }
    }

    fn finish(&mut self, on_text: &mut dyn FnMut(&str)) {
        if self.state == FilterState::Checking && !self.buffer.is_empty() {
            on_text(&self.buffer);
        }
        self.buffer.clear();
    }
}

fn render_chatml(messages: &[Message], thinking: bool) -> String {
    let last_user = messages
        .iter()
        .rposition(|message| message.role == Role::User);
    let mut prompt = String::new();
    for (index, message) in messages.iter().enumerate() {
        prompt.push_str("<|im_start|>");
        prompt.push_str(message.role.as_str());
        prompt.push('\n');
        prompt.push_str(&message.content);
        if !thinking && Some(index) == last_user {
            prompt.push_str("\n/no_think");
        }
        prompt.push_str("<|im_end|>\n");
    }
    prompt.push_str("<|im_start|>assistant\n");
    prompt
}

fn create_sampler(options: &GenerationOptions) -> LogitsProcessor {
    let sampling = if options.temperature <= 0.0 {
        Sampling::ArgMax
    } else {
        match (options.top_k, options.top_p) {
            (None, None) => Sampling::All {
                temperature: options.temperature,
            },
            (Some(k), None) => Sampling::TopK {
                k,
                temperature: options.temperature,
            },
            (None, Some(p)) => Sampling::TopP {
                p,
                temperature: options.temperature,
            },
            (Some(k), Some(p)) => Sampling::TopKThenTopP {
                k,
                p,
                temperature: options.temperature,
            },
        }
    };
    LogitsProcessor::from_sampling(options.seed, sampling)
}

fn download_model(size: Qwen3Size) -> Result<PathBuf> {
    let (repo, filename) = size.quantized_model();
    Api::new()?
        .repo(Repo::new(repo.to_string(), RepoType::Model))
        .get(filename)
        .with_context(|| format!("failed to download {repo}/{filename}"))
}

fn download_tokenizer(size: Qwen3Size) -> Result<PathBuf> {
    let repo = size.tokenizer_repo();
    Api::new()?
        .model(repo.to_string())
        .get("tokenizer.json")
        .with_context(|| format!("failed to download {repo}/tokenizer.json"))
}

fn select_device(requested: ComputeDevice) -> Result<Device> {
    match requested {
        ComputeDevice::Cpu => Ok(Device::Cpu),
        ComputeDevice::Cuda => cuda_device(),
        ComputeDevice::Auto => {
            #[cfg(feature = "cuda")]
            {
                cuda_device()
            }
            #[cfg(not(feature = "cuda"))]
            {
                Ok(Device::Cpu)
            }
        }
    }
}

#[cfg(feature = "cuda")]
fn cuda_device() -> Result<Device> {
    Device::new_cuda(0).context("failed to initialize CUDA device 0")
}

#[cfg(not(feature = "cuda"))]
fn cuda_device() -> Result<Device> {
    bail!("RuSoul was built without the `cuda` feature; rebuild with --features cuda")
}

#[cfg(test)]
mod tests {
    use super::{render_chatml, Qwen3Size, VisibleTextFilter};
    use crate::dialogue::Message;

    #[test]
    fn non_thinking_directive_is_added_to_latest_user_turn() {
        let prompt = render_chatml(
            &[
                Message::system("Be concise."),
                Message::user("First"),
                Message::assistant("Done"),
                Message::user("Second"),
            ],
            false,
        );
        assert_eq!(prompt.matches("/no_think").count(), 1);
        assert!(prompt.contains("Second\n/no_think<|im_end|>"));
        assert!(prompt.ends_with("<|im_start|>assistant\n"));
    }

    #[test]
    fn model_sizes_map_to_expected_labels() {
        assert_eq!(Qwen3Size::Small.label(), "0.6B");
        assert_eq!(Qwen3Size::Default.label(), "4B");
    }

    #[test]
    fn non_thinking_output_hides_streamed_reasoning_wrapper() {
        let mut filter = VisibleTextFilter::new(true);
        let mut output = String::new();
        for chunk in ["<thi", "nk>\n", "\n</th", "ink>\n\n你", "好"] {
            filter.push(chunk, &mut |text| output.push_str(text));
        }
        filter.finish(&mut |text| output.push_str(text));
        assert_eq!(output, "你好");
    }

    #[test]
    fn ordinary_output_is_not_delayed_after_prefix_mismatch() {
        let mut filter = VisibleTextFilter::new(true);
        let mut output = String::new();
        for chunk in ["你", "好"] {
            filter.push(chunk, &mut |text| output.push_str(text));
        }
        assert_eq!(output, "你好");
    }
}
