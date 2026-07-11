//! Core types for RuSoul, a local-first personal AI companion.

pub mod dialogue;
pub mod hearing;
pub mod qwen3;
pub mod voice;

mod token_output_stream;

/// The project's current identity and purpose.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProjectIdentity {
    pub name: &'static str,
    pub mission: &'static str,
}

impl ProjectIdentity {
    pub const RUSOUL: Self = Self {
        name: "RuSoul",
        mission: "A local-first personal AI companion built in Rust.",
    };
}

#[cfg(test)]
mod tests {
    use super::ProjectIdentity;

    #[test]
    fn identity_is_stable() {
        assert_eq!(ProjectIdentity::RUSOUL.name, "RuSoul");
        assert!(ProjectIdentity::RUSOUL.mission.contains("Rust"));
    }
}
