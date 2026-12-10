//! Domain types — `Synthesis` (specific to Acapela `speak()`) plus re-exports
//! of the engine-agnostic types from [`tts_core::types`].

pub use tts_core::types::{pcm_duration_ms, AudioFile, SentenceMark, SAMPLE_RATE};

/// Port of `Synthesis`: result of [`crate::speak`] — raw audio plus bookmarks.
#[derive(Debug, Clone, Default)]
pub struct Synthesis {
    pub audio_data: Vec<u8>,
    pub bookmark_positions: Vec<usize>,
    pub bookmark_names: Vec<String>,
}
