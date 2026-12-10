//! ElevenLabs model catalog and per-request character limits.
//!
//! Reference:
//! <https://elevenlabs.io/docs/help-center/product/core-capabilities/text-to-speech/whats-the-maximum-amount-of-characters-and-text-i-can-generate>

use crate::error::ElevenLabsError;

/// Known ElevenLabs model identifiers and their per-request character limits.
pub const MODEL_CHAR_LIMITS: &[(&str, usize)] = &[
    ("eleven_v4", 100_000),
    ("eleven_v3", 5_000),
    ("eleven_flash_v2_5", 40_000),
    ("eleven_turbo_v2_5", 40_000),
    ("eleven_flash_v2", 30_000),
    ("eleven_turbo_v2", 30_000),
    ("eleven_multilingual_v2", 10_000),
];

/// Supported model identifiers (for error diagnostics and help text).
pub const SUPPORTED_MODELS: &[&str] = &[
    "eleven_v4",
    "eleven_v3",
    "eleven_flash_v2_5",
    "eleven_turbo_v2_5",
    "eleven_flash_v2",
    "eleven_turbo_v2",
    "eleven_multilingual_v2",
];

/// Return the maximum number of Unicode characters allowed per synthesis
/// request for `model_id`.
pub fn model_max_chars(model_id: &str) -> Result<usize, ElevenLabsError> {
    let normalized = model_id.trim();
    for &(name, limit) in MODEL_CHAR_LIMITS {
        if name.eq_ignore_ascii_case(normalized) {
            return Ok(limit);
        }
    }
    Err(ElevenLabsError::UnknownModel {
        model: model_id.to_string(),
        supported: SUPPORTED_MODELS,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_all_documented_model_limits() {
        assert_eq!(model_max_chars("eleven_v4").unwrap(), 100_000);
        assert_eq!(model_max_chars("eleven_v3").unwrap(), 5_000);
        assert_eq!(model_max_chars("eleven_flash_v2_5").unwrap(), 40_000);
        assert_eq!(model_max_chars("eleven_turbo_v2_5").unwrap(), 40_000);
        assert_eq!(model_max_chars("eleven_flash_v2").unwrap(), 30_000);
        assert_eq!(model_max_chars("eleven_turbo_v2").unwrap(), 30_000);
        assert_eq!(model_max_chars("eleven_multilingual_v2").unwrap(), 10_000);
    }

    #[test]
    fn rejects_unknown_model_with_supported_list() {
        let err = model_max_chars("unknown_model").unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("unknown_model"), "{}", msg);
        assert!(msg.contains("eleven_flash_v2_5"), "{}", msg);
    }
}
