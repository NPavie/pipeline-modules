//! Configuration loading from `.env` and environment variables.

use std::env;
use std::path::Path;

use crate::error::ElevenLabsError;
use crate::models::model_max_chars;

pub const ENV_KEY: &str = "ELEVENLABS_KEY";
pub const ENV_MODEL: &str = "ELEVENLABS_MODEL";
pub const ENV_VOICE: &str = "ELEVENLABS_VOICE";

/// Configuration required only for listing available voices (`--elevenlabs voice`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ElevenLabsVoiceConfig {
    pub api_key: String,
}

/// Full configuration required for synthesis (`--elevenlabs ...`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ElevenLabsConfig {
    pub api_key: String,
    pub model: String,
    pub voice_id: String,
    pub max_chars_per_batch: usize,
}

/// Load a `.env` file without overriding already-set process environment
/// variables.
///
/// Looks in the current working directory first (standard `dotenvy::dotenv()`),
/// then falls back to `<executable_dir>/.env` if no `.env` was found in CWD.
pub fn load_dotenv() {
    if dotenvy::dotenv().is_ok() {
        return;
    }
    if let Some(exe_dir) = env::current_exe()
        .ok()
        .and_then(|p| p.canonicalize().ok())
        .and_then(|p| p.parent().map(Path::to_path_buf))
    {
        let fallback = exe_dir.join(".env");
        if fallback.is_file() {
            let _ = dotenvy::from_path(fallback);
        }
    }
}

fn require_non_empty(
    lookup: &impl Fn(&str) -> Option<String>,
    key: &'static str,
) -> Result<String, ElevenLabsError> {
    match lookup(key) {
        Some(v) => {
            let trimmed = v.trim();
            if trimmed.is_empty() {
                Err(ElevenLabsError::MissingEnvVar(key))
            } else {
                Ok(trimmed.to_string())
            }
        }
        None => Err(ElevenLabsError::MissingEnvVar(key)),
    }
}

impl ElevenLabsVoiceConfig {
    /// Load voice-listing config (`ELEVENLABS_KEY` only) from the process environment.
    pub fn from_env() -> Result<Self, ElevenLabsError> {
        Self::from_lookup(|k| env::var(k).ok())
    }

    /// Testable constructor using an injected lookup closure.
    pub fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Result<Self, ElevenLabsError> {
        Ok(Self {
            api_key: require_non_empty(&lookup, ENV_KEY)?,
        })
    }
}

impl ElevenLabsConfig {
    /// Load full synthesis config (`ELEVENLABS_KEY`, `ELEVENLABS_MODEL`,
    /// `ELEVENLABS_VOICE`) from the process environment and validate the model.
    pub fn from_env() -> Result<Self, ElevenLabsError> {
        Self::from_lookup(|k| env::var(k).ok())
    }

    /// Testable constructor using an injected lookup closure.
    pub fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Result<Self, ElevenLabsError> {
        let api_key = require_non_empty(&lookup, ENV_KEY)?;
        let model = require_non_empty(&lookup, ENV_MODEL)?;
        let voice_id = require_non_empty(&lookup, ENV_VOICE)?;
        let max_chars_per_batch = model_max_chars(&model)?;

        Ok(Self {
            api_key,
            model,
            voice_id,
            max_chars_per_batch,
        })
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    fn map_lookup(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let map: HashMap<String, String> = pairs
            .iter()
            .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
            .collect();
        move |key: &str| map.get(key).cloned()
    }

    #[test]
    fn voice_config_only_requires_key() {
        let cfg = ElevenLabsVoiceConfig::from_lookup(map_lookup(&[("ELEVENLABS_KEY", "sk-123")]))
            .unwrap();
        assert_eq!(cfg.api_key, "sk-123");
    }

    #[test]
    fn voice_config_rejects_missing_or_blank_key() {
        let err = ElevenLabsVoiceConfig::from_lookup(map_lookup(&[])).unwrap_err();
        assert!(err.to_string().contains("ELEVENLABS_KEY"));

        let err = ElevenLabsVoiceConfig::from_lookup(map_lookup(&[("ELEVENLABS_KEY", "   ")]))
            .unwrap_err();
        assert!(err.to_string().contains("ELEVENLABS_KEY"));
    }

    #[test]
    fn full_config_loads_and_resolves_model_quota() {
        let cfg = ElevenLabsConfig::from_lookup(map_lookup(&[
            ("ELEVENLABS_KEY", " sk-abc "),
            ("ELEVENLABS_MODEL", "eleven_flash_v2_5"),
            ("ELEVENLABS_VOICE", "voice_42"),
        ]))
        .unwrap();
        assert_eq!(cfg.api_key, "sk-abc");
        assert_eq!(cfg.model, "eleven_flash_v2_5");
        assert_eq!(cfg.voice_id, "voice_42");
        assert_eq!(cfg.max_chars_per_batch, 40_000);
    }

    #[test]
    fn full_config_rejects_missing_fields_and_unknown_model() {
        let err = ElevenLabsConfig::from_lookup(map_lookup(&[
            ("ELEVENLABS_KEY", "sk-abc"),
            ("ELEVENLABS_VOICE", "voice_42"),
        ]))
        .unwrap_err();
        assert!(err.to_string().contains("ELEVENLABS_MODEL"));

        let err = ElevenLabsConfig::from_lookup(map_lookup(&[
            ("ELEVENLABS_KEY", "sk-abc"),
            ("ELEVENLABS_MODEL", "eleven_flash_v2_5"),
        ]))
        .unwrap_err();
        assert!(err.to_string().contains("ELEVENLABS_VOICE"));

        let err = ElevenLabsConfig::from_lookup(map_lookup(&[
            ("ELEVENLABS_KEY", "sk-abc"),
            ("ELEVENLABS_MODEL", "bad_model"),
            ("ELEVENLABS_VOICE", "voice_42"),
        ]))
        .unwrap_err();
        assert!(err.to_string().contains("bad_model"));
    }
}
