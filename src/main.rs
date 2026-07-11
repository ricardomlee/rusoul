use std::io::{self, Write};
use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::{Args, Parser, Subcommand};
use rusoul::dialogue::{DialogueModel, GenerationOptions, Message};
use rusoul::qwen3::{CandleQwen3, ComputeDevice, Qwen3Config, Qwen3Size};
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
}

#[derive(Debug, Args)]
struct ChatArgs {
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

    /// Run one prompt and exit. Without this flag, an interactive chat starts.
    #[arg(long)]
    prompt: Option<String>,

    /// System instruction for the local companion.
    #[arg(long, default_value = DEFAULT_SYSTEM_PROMPT)]
    system: String,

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

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Some(Command::Chat(args)) => chat(args),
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
    eprintln!("Loading Qwen3 {}...", args.model.label());
    let mut model = CandleQwen3::load(&Qwen3Config {
        size: args.model,
        device: args.device,
        model_path: args.model_file,
        tokenizer_path: args.tokenizer_file,
    })?;
    eprintln!(
        "RuSoul brain ready: Qwen3 {} on {}.",
        model.size().label(),
        model.device_name()
    );

    let options = GenerationOptions {
        max_new_tokens: args.max_tokens,
        temperature: args.temperature,
        top_p: Some(args.top_p),
        top_k: Some(args.top_k),
        thinking: args.thinking,
        ..GenerationOptions::default()
    };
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
            _ => run_turn(&mut model, &mut messages, input.to_string(), &options)?,
        }
    }
    Ok(())
}

fn run_turn(
    model: &mut dyn DialogueModel,
    messages: &mut Vec<Message>,
    input: String,
    options: &GenerationOptions,
) -> Result<()> {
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
    messages.push(Message::assistant(response));
    Ok(())
}
