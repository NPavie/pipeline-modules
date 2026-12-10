//! Common metadata types shared across TTS engine implementations.

/// Engine-agnostic voice summary returned by voice-listing commands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VoiceSummary {
    /// Engine-specific voice identifier (e.g. ElevenLabs `voice_id` or Acapela voice name).
    pub id: String,
    /// Human-readable voice name.
    pub name: String,
    /// Language code (e.g. `"fr"`, `"en"`, or `"unknown"` when unavailable).
    pub language: String,
}
