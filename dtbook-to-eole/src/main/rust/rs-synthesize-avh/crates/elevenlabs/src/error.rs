//! Error types for the ElevenLabs TTS engine.

use std::fmt;
use std::io;

/// Errors returned by configuration loading, batching, API calls, alignment
/// decoding, or MP3 encoding in the ElevenLabs crate.
#[derive(Debug)]
pub enum ElevenLabsError {
    /// Required environment variable is missing or empty.
    MissingEnvVar(&'static str),
    /// Unknown ElevenLabs model ID (no known character quota).
    UnknownModel {
        model: String,
        supported: &'static [&'static str],
    },
    /// A single sentence (plus its `\n` delimiter) exceeds the model quota.
    SentenceTooLong {
        sentence_id: usize,
        char_len: usize,
        max_chars: usize,
    },
    /// HTTP 401 — invalid or rejected API key.
    Unauthorized(String),
    /// HTTP 403 — typically returned when the account plan does not allow `pcm_22050`.
    ForbiddenPcmFormat(String),
    /// HTTP 429 — rate-limited even after retries.
    RateLimited(String),
    /// Any other HTTP or SDK API error.
    ApiError {
        status: Option<u16>,
        message: String,
    },
    /// Base64 decoding of `audio_base64` failed.
    InvalidBase64(String),
    /// LAME MP3 encoding or file copy error.
    Mp3Encoding(String),
    /// Local filesystem I/O error.
    Io(io::Error),
}

impl fmt::Display for ElevenLabsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ElevenLabsError::MissingEnvVar(var) => write!(
                f,
                "Variable d'environnement {} manquante ou vide (vérifiez votre fichier .env)",
                var
            ),
            ElevenLabsError::UnknownModel { model, supported } => write!(
                f,
                "Modèle ElevenLabs inconnu : \"{}\". Modèles supportés : {}",
                model,
                supported.join(", ")
            ),
            ElevenLabsError::SentenceTooLong {
                sentence_id,
                char_len,
                max_chars,
            } => write!(
                f,
                "La phrase #{} contient {} caractères (avec '\\n'), ce qui dépasse la limite de {} caractères pour le modèle sélectionné",
                sentence_id, char_len, max_chars
            ),
            ElevenLabsError::Unauthorized(msg) => write!(
                f,
                "Authentification ElevenLabs refusée (HTTP 401) : vérifiez ELEVENLABS_KEY ({})",
                msg
            ),
            ElevenLabsError::ForbiddenPcmFormat(msg) => write!(
                f,
                "Accès refusé par ElevenLabs (HTTP 403) : le format audio pcm_22050 peut nécessiter un forfait ElevenLabs supérieur ({})",
                msg
            ),
            ElevenLabsError::RateLimited(msg) => write!(
                f,
                "Limite de requêtes ElevenLabs atteinte (HTTP 429) après plusieurs tentatives : {}",
                msg
            ),
            ElevenLabsError::ApiError {
                status: Some(code),
                message,
            } => write!(f, "Erreur API ElevenLabs (HTTP {}) : {}", code, message),
            ElevenLabsError::ApiError {
                status: None,
                message,
            } => write!(f, "Erreur API ElevenLabs : {}", message),
            ElevenLabsError::InvalidBase64(msg) => {
                write!(f, "Impossible de décoder l'audio base64 retourné par ElevenLabs : {}", msg)
            }
            ElevenLabsError::Mp3Encoding(msg) => write!(f, "{}", msg),
            ElevenLabsError::Io(err) => write!(f, "Erreur d'entrée/sortie : {}", err),
        }
    }
}

impl std::error::Error for ElevenLabsError {}

impl From<io::Error> for ElevenLabsError {
    fn from(err: io::Error) -> Self {
        ElevenLabsError::Io(err)
    }
}
