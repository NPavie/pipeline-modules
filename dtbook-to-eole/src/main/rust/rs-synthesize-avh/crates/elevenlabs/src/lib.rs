//! ElevenLabs online TTS engine producing synchronized MP3 + JSON/SMIL
//! outputs compatible with [`tts_core`] and `acapela`.

pub mod alignment;
pub mod batching;
pub mod client;
pub mod config;
pub mod error;
pub mod models;
pub mod sanitize;
pub mod synthesize;

pub use alignment::{extract_batch_marks, merge_batch_results, BatchAudio, CharacterAlignment};
pub use batching::{build_batch_text, prepare_batches, IndexedSentence, PreparedInput};
pub use config::{
    load_dotenv, ElevenLabsConfig, ElevenLabsVoiceConfig, ENV_KEY, ENV_MODEL, ENV_VOICE,
};
pub use error::ElevenLabsError;
pub use models::{model_max_chars, MODEL_CHAR_LIMITS, SUPPORTED_MODELS};
pub use sanitize::{sanitize_sentence, STRIPPED_CHARS};
pub use synthesize::{
    get_voice_name, get_voice_name_with_transport, list_voices, narrator_label, synthesize,
    synthesize_with_transport,
};
pub use tts_core::{AudioFile, SentenceMark, VoiceSummary};
