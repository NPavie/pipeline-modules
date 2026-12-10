//! Shared domain types — `SentenceMark`, `AudioFile`, and 22050 Hz 16-bit mono
//! PCM timing helpers.

/// A sentence-end bookmark found in the PCM audio stream.
///
/// `id` is the 1-based sentence index in the synthesized lot; `pos` is the byte
/// offset inside the 16-bit mono 22050 Hz PCM stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SentenceMark {
    pub id: usize,
    pub pos: usize,
}

/// Synthesis result for one audio output file (MP3 + sentence end marks).
#[derive(Debug, Clone)]
pub struct AudioFile {
    pub result_file: String,
    /// Duration in milliseconds.
    pub duration: i64,
    /// Size of the raw PCM data in bytes.
    pub bytesize: usize,
    /// Raw 16-bit mono PCM audio (not serialized to JSON/SMIL).
    pub audio_data: Vec<u8>,
    /// End-of-sentence marks (1-based sentence IDs, PCM byte offsets).
    pub sentences: Vec<SentenceMark>,
}

/// Standard internal PCM format used across all TTS engines in this workspace:
/// 16-bit signed little-endian PCM, mono, 22050 Hz.
pub const SAMPLE_RATE: f64 = 22050.0;

/// Compute the duration in milliseconds of a 16-bit mono 22050 Hz PCM buffer:
/// `(bytes / 2) * 1000.0 / 22050.0`.
pub fn pcm_duration_ms(byte_count: usize) -> i64 {
    ((byte_count / 2) as f64 * 1000.0 / SAMPLE_RATE) as i64
}

/// Convert a timestamp in seconds to a 2-byte-aligned PCM byte offset for
/// 16-bit mono 22050 Hz audio, clamped to `[0, max_bytes]` (aligned down to an
/// even byte count).
pub fn pcm_bytes_from_seconds(seconds: f64, max_bytes: usize) -> usize {
    if !seconds.is_finite() || seconds <= 0.0 || max_bytes < 2 {
        return 0;
    }
    let samples = (seconds * SAMPLE_RATE).round() as usize;
    let aligned_max = max_bytes - (max_bytes % 2);
    samples.saturating_mul(2).min(aligned_max)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duration_matches_cpp_formula() {
        // 22050 samples = 44100 bytes = 1000 ms
        assert_eq!(pcm_duration_ms(44_100), 1000);
        assert_eq!(pcm_duration_ms(0), 0);
        assert_eq!(pcm_duration_ms(2), 0); // 1 sample < 1 ms truncates to 0
        // Odd byte count: integer division by 2 first (C++ semantics).
        assert_eq!(pcm_duration_ms(44_101), 1000);
    }

    #[test]
    fn seconds_convert_to_even_clamped_pcm_bytes() {
        assert_eq!(pcm_bytes_from_seconds(1.0, 88_200), 44_100);
        assert_eq!(pcm_bytes_from_seconds(0.5, 88_200), 22_050);
        assert_eq!(pcm_bytes_from_seconds(0.0, 88_200), 0);
        assert_eq!(pcm_bytes_from_seconds(-1.5, 88_200), 0);
        assert_eq!(pcm_bytes_from_seconds(f64::NAN, 88_200), 0);
        // Clamped to aligned max when timestamp slightly exceeds PCM length
        assert_eq!(pcm_bytes_from_seconds(3.0, 44_101), 44_100);
        assert_eq!(pcm_bytes_from_seconds(1.0, 0), 0);
        assert_eq!(pcm_bytes_from_seconds(1.0, 1), 0);
    }
}
