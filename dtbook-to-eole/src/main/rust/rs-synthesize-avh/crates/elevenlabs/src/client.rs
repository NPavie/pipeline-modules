//! Thin adapter around `elevenlabs-rust-sdk = "1.0.0"` with retry/backoff and
//! an internal transport trait for offline unit testing.

use std::future::Future;
use std::time::Duration;

use base64::Engine as _;
use elevenlabs_rust_sdk::prelude::{
    ApiClient, ApiError, BodyTextToSpeechFullWithTimestamps, ClientConfig,
    ConvertOutputFormatQueryParameter1, ConvertWithTimestampsRequest, SearchQueryRequest, Voice,
};
use tts_core::VoiceSummary;

use crate::alignment::CharacterAlignment;
use crate::error::ElevenLabsError;

/// Default per-request HTTP timeout (large batches up to 40k chars can take >1 min).
const REQUEST_TIMEOUT: Duration = Duration::from_secs(300);
/// Maximum retries on transient HTTP errors (`429`, `5xx`, network timeout).
const MAX_TRANSIENT_RETRIES: u32 = 3;

/// Decoded output of one ElevenLabs `/with-timestamps` batch call.
#[derive(Debug, Clone)]
pub struct TtsBatchResponse {
    /// Raw 16-bit signed LE mono PCM bytes at 22050 Hz.
    pub pcm_audio: Vec<u8>,
    /// Character-level alignment mapped to the original input text.
    pub alignment: Option<CharacterAlignment>,
}

/// Abstract transport interface so synthesis & alignment logic can be tested
/// offline with deterministic mocks.
pub trait ElevenLabsTransport {
    fn list_voices(&self)
        -> impl Future<Output = Result<Vec<VoiceSummary>, ElevenLabsError>> + Send;

    fn get_voice_name(
        &self,
        voice_id: &str,
    ) -> impl Future<Output = Result<String, ElevenLabsError>> + Send;

    fn convert_with_timestamps(
        &self,
        voice_id: &str,
        model_id: &str,
        text: &str,
    ) -> impl Future<Output = Result<TtsBatchResponse, ElevenLabsError>> + Send;
}

/// Concrete ElevenLabs client backed by `elevenlabs-rust-sdk`.
pub struct SdkClient {
    api: ApiClient,
}

impl SdkClient {
    /// Construct a new SDK client explicitly configured with `api_key`
    /// (loaded from `ELEVENLABS_KEY`, never relying implicitly on
    /// `ELEVENLABS_API_KEY`).
    pub fn new(api_key: &str) -> Result<Self, ElevenLabsError> {
        let mut config = ClientConfig::default();
        config.api_key = Some(api_key.to_string());
        config.timeout = REQUEST_TIMEOUT;
        // Handle retries explicitly so we control backoff, logging, and error classification.
        config.max_retries = 0;

        let api = ApiClient::new(config).map_err(map_api_error)?;
        Ok(Self { api })
    }
}

impl ElevenLabsTransport for SdkClient {
    async fn list_voices(&self) -> Result<Vec<VoiceSummary>, ElevenLabsError> {
        let mut voices = Vec::new();
        let mut next_page_token: Option<String> = None;

        loop {
            let mut query = SearchQueryRequest::default();
            query.page_size = Some(100);
            query.next_page_token = next_page_token.clone();

            let resp = with_transient_retry("list_voices", || {
                let q = query.clone();
                async move { self.api.voices.search(&q, None).await }
            })
            .await?;

            for voice in resp.voices {
                voices.push(voice_to_summary(&voice));
            }

            if !resp.has_more {
                break;
            }
            match resp.next_page_token {
                Some(token) if !token.is_empty() => next_page_token = Some(token),
                _ => break,
            }
        }

        Ok(voices)
    }

    async fn get_voice_name(&self, voice_id: &str) -> Result<String, ElevenLabsError> {
        let resp = with_transient_retry("get_voice", || async move {
            self.api.voices.get(voice_id, &Default::default(), None).await
        })
        .await?;

        Ok(voice_to_summary(&resp).name)
    }

    async fn convert_with_timestamps(
        &self,
        voice_id: &str,
        model_id: &str,
        text: &str,
    ) -> Result<TtsBatchResponse, ElevenLabsError> {
        let body = BodyTextToSpeechFullWithTimestamps::builder()
            .text(text.to_string())
            .model_id(model_id.to_string())
            .build()
            .map_err(|err| ElevenLabsError::ApiError {
                status: None,
                message: err.to_string(),
            })?;
        let request = ConvertWithTimestampsRequest::builder()
            .output_format(ConvertOutputFormatQueryParameter1::Pcm22050)
            .body(body)
            .build()
            .map_err(|err| ElevenLabsError::ApiError {
                status: None,
                message: err.to_string(),
            })?;

        let resp = with_transient_retry("convert_with_timestamps", || {
            let req = request.clone();
            async move {
                self.api
                    .text_to_speech
                    .convert_with_timestamps(voice_id, &req, None)
                    .await
            }
        })
        .await?;

        let pcm_audio = base64::engine::general_purpose::STANDARD
            .decode(resp.audio_base_64.as_bytes())
            .map_err(|err| ElevenLabsError::InvalidBase64(err.to_string()))?;

        let alignment = resp.alignment.map(|a| CharacterAlignment {
            characters: a.characters,
            character_start_times_seconds: a.character_start_times_seconds,
            character_end_times_seconds: a.character_end_times_seconds,
        });

        Ok(TtsBatchResponse {
            pcm_audio,
            alignment,
        })
    }
}

/// Extract a human-readable [`VoiceSummary`] from an SDK [`Voice`] record.
fn voice_to_summary(voice: &Voice) -> VoiceSummary {
    let name = voice
        .name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&voice.voice_id)
        .to_string();

    let language = extract_voice_language(voice);

    VoiceSummary {
        id: voice.voice_id.clone(),
        name,
        language,
    }
}

fn extract_voice_language(voice: &Voice) -> String {
    if let Some(verified) = &voice.verified_languages {
        if let Some(first) = verified.first() {
            if let Some(locale) = first.locale.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
                return locale.to_string();
            }
            let lang = first.language.trim();
            if !lang.is_empty() {
                return lang.to_string();
            }
        }
    }
    if let Some(labels) = &voice.labels {
        for key in ["language", "lang", "locale", "accent"] {
            if let Some(val) = labels.get(key).map(|s| s.trim()).filter(|s| !s.is_empty()) {
                return val.to_string();
            }
        }
    }
    "unknown".to_string()
}

fn is_transient_error(err: &ApiError) -> bool {
    match err {
        ApiError::Http { status, .. } => *status == 429 || (500..=599).contains(status),
        ApiError::Network(_) | ApiError::StreamTimeout => true,
        _ => false,
    }
}

fn map_api_error(err: ApiError) -> ElevenLabsError {
    match err {
        ApiError::Http { status: 401, message } => ElevenLabsError::Unauthorized(message),
        ApiError::Http { status: 403, message } => ElevenLabsError::ForbiddenPcmFormat(message),
        ApiError::Http { status: 429, message } => ElevenLabsError::RateLimited(message),
        ApiError::Http { status, message } => ElevenLabsError::ApiError {
            status: Some(status),
            message,
        },
        other => ElevenLabsError::ApiError {
            status: None,
            message: other.to_string(),
        },
    }
}

async fn with_transient_retry<T, F, Fut>(
    op_name: &str,
    mut make_call: F,
) -> Result<T, ElevenLabsError>
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<T, ApiError>>,
{
    let mut attempt = 0u32;
    loop {
        match make_call().await {
            Ok(val) => return Ok(val),
            Err(err) if is_transient_error(&err) && attempt < MAX_TRANSIENT_RETRIES => {
                attempt += 1;
                let backoff = Duration::from_secs(1u64 << (attempt - 1));
                eprintln!(
                    "ElevenLabs {} : erreur transitoire ({}), nouvelle tentative {}/{} dans {}s...",
                    op_name,
                    err,
                    attempt,
                    MAX_TRANSIENT_RETRIES,
                    backoff.as_secs()
                );
                tokio::time::sleep(backoff).await;
            }
            Err(err) => return Err(map_api_error(err)),
        }
    }
}
