use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{bail, Context, Result};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpokenAudio {
    pub path: PathBuf,
    pub bytes: u64,
}

pub trait Voice {
    fn synthesize_to_file(&mut self, text: &str, output: &Path) -> Result<SpokenAudio>;
}

#[derive(Debug, Clone)]
pub struct GptSovitsProcessConfig {
    pub binary: PathBuf,
    pub voice: String,
    pub voices_dir: PathBuf,
    pub models_dir: PathBuf,
    pub device: String,
}

impl Default for GptSovitsProcessConfig {
    fn default() -> Self {
        Self {
            binary: PathBuf::from("gpt-sovits"),
            voice: "demo".into(),
            voices_dir: PathBuf::from("voices"),
            models_dir: PathBuf::from("models"),
            device: "auto".into(),
        }
    }
}

pub struct GptSovitsProcess {
    config: GptSovitsProcessConfig,
}

impl GptSovitsProcess {
    pub fn new(config: GptSovitsProcessConfig) -> Self {
        Self { config }
    }

    fn command(&self, text: &str, output: &Path) -> Command {
        let mut command = Command::new(&self.config.binary);
        command
            .arg("--text")
            .arg(text)
            .arg("--voice")
            .arg(&self.config.voice)
            .arg("--voices-dir")
            .arg(&self.config.voices_dir)
            .arg("--models-dir")
            .arg(&self.config.models_dir)
            .arg("--device")
            .arg(&self.config.device)
            .arg("--output")
            .arg(output);
        command
    }
}

impl Voice for GptSovitsProcess {
    fn synthesize_to_file(&mut self, text: &str, output: &Path) -> Result<SpokenAudio> {
        if text.trim().is_empty() {
            bail!("cannot synthesize an empty response");
        }
        if let Some(parent) = output
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
        {
            fs::create_dir_all(parent).with_context(|| {
                format!("failed to create output directory {}", parent.display())
            })?;
        }
        let process = self
            .command(text, output)
            .output()
            .with_context(|| format!("failed to start {}", self.config.binary.display()))?;
        if !process.status.success() {
            bail!(
                "gpt-sovits-rs failed with {}: {}",
                process.status,
                String::from_utf8_lossy(&process.stderr).trim()
            );
        }
        let metadata = fs::metadata(output).with_context(|| {
            format!(
                "gpt-sovits-rs succeeded but did not create {}",
                output.display()
            )
        })?;
        if metadata.len() <= 44 {
            bail!("synthesized WAV is empty: {}", output.display());
        }
        Ok(SpokenAudio {
            path: output.to_path_buf(),
            bytes: metadata.len(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{GptSovitsProcess, GptSovitsProcessConfig};
    use std::path::Path;

    #[test]
    fn command_passes_profile_and_output_paths() {
        let adapter = GptSovitsProcess::new(GptSovitsProcessConfig {
            voice: "diana".into(),
            ..GptSovitsProcessConfig::default()
        });
        let command = adapter.command("你好", Path::new("reply.wav"));
        let args: Vec<_> = command
            .get_args()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect();
        assert!(args.windows(2).any(|pair| pair == ["--voice", "diana"]));
        assert!(args
            .windows(2)
            .any(|pair| pair == ["--output", "reply.wav"]));
    }
}
