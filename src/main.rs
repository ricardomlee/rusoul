use std::io::{self, Write};
use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::{Args, Parser, Subcommand};
use rusoul::dialogue::{DialogueModel, GenerationOptions, Message};
use rusoul::hearing::{AudireProcess, AudireProcessConfig, Hearing};
use rusoul::qwen3::{CandleQwen3, ComputeDevice, Qwen3Config, Qwen3Size};
use rusoul::voice::{GptSovitsProcess, GptSovitsProcessConfig, Voice};
use rusoul::ProjectIdentity;

const DEFAULT_SYSTEM_PROMPT: &str = "You are RuSoul, a local personal AI companion owned by the user. Be warm, honest, concise, and useful. Never claim to be human or conscious. Reply in the user's language.";

#[derive(Debug, Parser)]
#[command(version, about = "A local-first personal AI companion built in Rust")]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Talk to a local quantized Qwen3 model running in Candle.
    Chat(ChatArgs),
    /// Transcribe one audio file, answer locally, and synthesize the response.
    VoiceTurn(Box<VoiceTurnArgs>),
}

#[derive(Debug, Args)]
struct ChatArgs {
    #[command(flatten)]
    brain: BrainArgs,

    /// System instruction for the local companion.
    #[arg(long, default_value = DEFAULT_SYSTEM_PROMPT)]
    system: String,

    /// Run one prompt and exit. Without this flag, an interactive chat starts.
    #[arg(long)]
    prompt: Option<String>,
}

#[derive(Debug, Clone, Args)]
struct BrainArgs {
    /// Qwen3 model size. The first run downloads its Q4_K_M GGUF weights.
    #[arg(long, value_enum, default_value = "0.6b")]
    model: Qwen3Size,

    /// Compute backend. Auto uses CUDA when compiled with the cuda feature.
    #[arg(long, value_enum, default_value = "auto")]
    device: ComputeDevice,

    /// Use a local GGUF model instead of downloading the selected model.
    #[arg(long)]
    model_file: Option<PathBuf>,

    /// Use a local tokenizer.json instead of downloading it.
    #[arg(long)]
    tokenizer_file: Option<PathBuf>,

    /// Maximum number of new tokens per response.
    #[arg(short = 'n', long, default_value_t = 256)]
    max_tokens: usize,

    #[arg(long, default_value_t = 0.7)]
    temperature: f64,

    #[arg(long, default_value_t = 0.8)]
    top_p: f64,

    #[arg(long, default_value_t = 20)]
    top_k: usize,

    /// Enable Qwen3 reasoning output. Disabled by default for voice latency.
    #[arg(long)]
    thinking: bool,
}

#[derive(Debug, Args)]
struct VoiceTurnArgs {
    /// WAV file containing one user utterance.
    audio: PathBuf,

    #[command(flatten)]
    brain: BrainArgs,

    #[arg(long, default_value = DEFAULT_SYSTEM_PROMPT)]
    system: String,

    #[arg(long, default_value = "audire")]
    audire_bin: PathBuf,

    #[arg(long, default_value = "whisper")]
    asr_backend: String,

    #[arg(long, default_value = "auto")]
    asr_device: String,

    #[arg(long, default_value = "zh")]
    language: String,

    #[arg(long, default_value = "gpt-sovits")]
    tts_bin: PathBuf,

    #[arg(long, default_value = "diana")]
    voice: String,

    #[arg(long, default_value = "voices")]
    voices_dir: PathBuf,

    #[arg(long, default_value = "models")]
    models_dir: PathBuf,

    #[arg(long, default_value = "auto")]
    tts_device: String,

    #[arg(short, long, default_value = "outputs/rusoul-response.wav")]
    output: PathBuf,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Some(Command::Chat(args)) => chat(args),
        Some(Command::VoiceTurn(args)) => voice_turn(*args),
        None => {
            let project = ProjectIdentity::RUSOUL;
            println!("{} — {}", project.name, project.mission);
            println!("Hear. Think. Speak. Locally.");
            println!("Run `rusoul chat --help` to start the local Candle LLM.");
            Ok(())
        }
    }
}

fn chat(args: ChatArgs) -> Result<()> {
    let (mut model, options) = load_brain(&args.brain)?;
    let mut messages = vec![Message::system(args.system)];

    if let Some(prompt) = args.prompt {
        run_turn(&mut model, &mut messages, prompt, &options)?;
        return Ok(());
    }

    eprintln!("Interactive chat started. Type /quit to exit, /clear to forget this session.");
    loop {
        print!("you> ");
        io::stdout().flush()?;
        let mut input = String::new();
        if io::stdin().read_line(&mut input)? == 0 {
            break;
        }
        let input = input.trim();
        if input.is_empty() {
            continue;
        }
        match input {
            "/quit" | "/exit" => break,
            "/clear" => {
                messages.truncate(1);
                eprintln!("Session history cleared.");
            }
            _ => {
                run_turn(&mut model, &mut messages, input.to_string(), &options)?;
            }
        }
    }
    Ok(())
}

fn voice_turn(args: VoiceTurnArgs) -> Result<()> {
    let mut hearing = AudireProcess::new(AudireProcessConfig {
        binary: args.audire_bin,
        backend: args.asr_backend,
        device: args.asr_device,
        language: Some(args.language),
    });
    eprintln!("Listening with Audire...");
    let heard = hearing.transcribe_file(&args.audio)?;
    if heard.text.trim().is_empty() {
        anyhow::bail!(
            "Audire did not recognize speech in {}",
            args.audio.display()
        );
    }
    println!("you> {}", heard.text);
    eprintln!(
        "[audio {:.2}s; ASR {:.2}s]",
        heard.audio_seconds, heard.processing_seconds
    );

    let (mut brain, options) = load_brain(&args.brain)?;
    let mut messages = vec![Message::system(args.system)];
    let response = run_turn(&mut brain, &mut messages, heard.text, &options)?;

    eprintln!("Speaking with gpt-sovits-rs voice '{}'...", args.voice);
    let mut voice = GptSovitsProcess::new(GptSovitsProcessConfig {
        binary: args.tts_bin,
        voice: args.voice,
        voices_dir: args.voices_dir,
        models_dir: args.models_dir,
        device: args.tts_device,
    });
    let spoken = voice.synthesize_to_file(&response, &args.output)?;
    eprintln!(
        "Voice response written to {} ({} bytes).",
        spoken.path.display(),
        spoken.bytes
    );
    Ok(())
}

fn load_brain(brain: &BrainArgs) -> Result<(CandleQwen3, GenerationOptions)> {
    eprintln!("Loading Qwen3 {}...", brain.model.label());
    let model = CandleQwen3::load(&Qwen3Config {
        size: brain.model,
        device: brain.device,
        model_path: brain.model_file.clone(),
        tokenizer_path: brain.tokenizer_file.clone(),
    })?;
    eprintln!(
        "RuSoul brain ready: Qwen3 {} on {}.",
        model.size().label(),
        model.device_name()
    );
    let options = GenerationOptions {
        max_new_tokens: brain.max_tokens,
        temperature: brain.temperature,
        top_p: Some(brain.top_p),
        top_k: Some(brain.top_k),
        thinking: brain.thinking,
        ..GenerationOptions::default()
    };
    Ok((model, options))
}

fn run_turn(
    model: &mut dyn DialogueModel,
    messages: &mut Vec<Message>,
    input: String,
    options: &GenerationOptions,
) -> Result<String> {
    messages.push(Message::user(input));
    print!("rusoul> ");
    io::stdout().flush()?;

    let mut response = String::new();
    let stats = model
        .generate(messages, options, &mut |text| {
            response.push_str(text);
            print!("{text}");
            let _ = io::stdout().flush();
        })
        .context("local dialogue generation failed")?;
    println!();
    eprintln!(
        "[{} prompt tokens @ {:.1} tok/s; {} generated @ {:.1} tok/s]",
        stats.prompt_tokens,
        stats.prompt_tokens_per_second(),
        stats.generated_tokens,
        stats.generated_tokens_per_second()
    );
    messages.push(Message::assistant(response.clone()));
    Ok(response)
}
