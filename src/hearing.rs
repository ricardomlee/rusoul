use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{bail, Context, Result};
use serde::Deserialize;

#[derive(Debug, Clone, PartialEq)]
pub struct HeardUtterance {
    pub text: String,
    pub language: Option<String>,
    pub audio_seconds: f64,
    pub processing_seconds: f64,
}

pub trait Hearing {
    fn transcribe_file(&mut self, input: &Path) -> Result<HeardUtterance>;
}

#[derive(Debug, Clone)]
pub struct AudireProcessConfig {
    pub binary: PathBuf,
    pub backend: String,
    pub device: String,
    pub language: Option<String>,
}

impl Default for AudireProcessConfig {
    fn default() -> Self {
        Self {
            binary: PathBuf::from("audire"),
            backend: "whisper".into(),
            device: "auto".into(),
            language: None,
        }
    }
}

pub struct AudireProcess {
    config: AudireProcessConfig,
}

impl AudireProcess {
    pub fn new(config: AudireProcessConfig) -> Self {
        Self { config }
    }

    fn command(&self, input: &Path) -> Command {
        let mut command = Command::new(&self.config.binary);
        command
            .arg("transcribe")
            .arg(input)
            .arg("--backend")
            .arg(&self.config.backend)
            .arg("--device")
            .arg(&self.config.device)
            .arg("--json");
        if let Some(language) = &self.config.language {
            command.arg("--language").arg(language);
        }
        command
    }
}

#[derive(Debug, Deserialize)]
struct AudireTranscript {
    text: String,
    language: Option<String>,
    duration_seconds: f64,
    processing_seconds: f64,
}

impl Hearing for AudireProcess {
    fn transcribe_file(&mut self, input: &Path) -> Result<HeardUtterance> {
        if !input.is_file() {
            bail!("audio input does not exist: {}", input.display());
        }
        let output = self
            .command(input)
            .output()
            .with_context(|| format!("failed to start {}", self.config.binary.display()))?;
        if !output.status.success() {
            bail!(
                "Audire failed with {}: {}",
                output.status,
                String::from_utf8_lossy(&output.stderr).trim()
            );
        }
        let transcript: AudireTranscript = serde_json::from_slice(&output.stdout)
            .context("Audire returned invalid transcript JSON")?;
        Ok(HeardUtterance {
            text: transcript.text,
            language: transcript.language,
            audio_seconds: transcript.duration_seconds,
            processing_seconds: transcript.processing_seconds,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{AudireProcess, AudireProcessConfig};
    use std::path::Path;

    #[test]
    fn command_contains_machine_readable_output_flag() {
        let adapter = AudireProcess::new(AudireProcessConfig::default());
        let command = adapter.command(Path::new("speech.wav"));
        let args: Vec<_> = command
            .get_args()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect();
        assert_eq!(args[0], "transcribe");
        assert!(args.iter().any(|arg| arg == "--json"));
    }
}
