//! Cross-platform MP3 encoding via LAME (`mp3lame-encoder`).
//!
//! Produces constant-bitrate (CBR) 22050 Hz mono MP3 from 16-bit signed
//! little-endian mono PCM at 22050 Hz, matching the original Acapela C++
//! `encodeMP3Raw()` format on both Linux and Windows without requiring a
//! system `libmp3lame` installation.

use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use mp3lame_encoder::{Builder, FlushNoGap, MonoPcm, VbrMode};

use crate::types::SAMPLE_RATE;

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Scratch directory for temporary MP3 encoding output.
///
/// Uses `/dev/shm` when available (matching the original Linux behavior) and
/// falls back to the platform temporary directory otherwise.
pub fn temp_folder() -> PathBuf {
    let shm = Path::new("/dev/shm");
    if shm.is_dir() {
        shm.to_path_buf()
    } else {
        std::env::temp_dir()
    }
}

/// Encode raw 16-bit signed little-endian mono PCM bytes (22050 Hz) into an MP3 file.
///
/// Returns the number of MP3 bytes written, or a negative error code on failure
/// (preserving the legacy `encode_mp3_raw` return contract).
pub fn encode_mp3_raw(pcm_data: &[u8], output_path: &Path) -> Result<i64, i32> {
    let mut output = match File::create(output_path) {
        Ok(f) => f,
        Err(err) => {
            eprintln!("Error opening output file for writing: {}", err);
            return Err(-2);
        }
    };

    let sample_count = pcm_data.len() / 2;
    if sample_count == 0 {
        output
            .flush()
            .unwrap_or_else(|err| eprintln!("Error flushing output file: {}", err));
        return Ok(0);
    }

    let samples: Vec<i16> = pcm_data
        .chunks_exact(2)
        .map(|chunk| i16::from_le_bytes([chunk[0], chunk[1]]))
        .collect();

    let mut builder = Builder::new().ok_or(-1)?;
    if builder.set_num_channels(1).is_err()
        || builder.set_sample_rate(SAMPLE_RATE as u32).is_err()
        || builder.set_vbr_mode(VbrMode::Off).is_err()
    {
        eprintln!("Error configuring LAME encoder.");
        return Err(-1);
    }

    let mut encoder = match builder.build() {
        Ok(enc) => enc,
        Err(err) => {
            eprintln!("Error initializing LAME encoder: {:?}", err);
            return Err(-1);
        }
    };

    let mut mp3_out = Vec::new();
    mp3_out.reserve(mp3lame_encoder::max_required_buffer_size(samples.len()));

    let encoded_size = match encoder.encode(MonoPcm(&samples), mp3_out.spare_capacity_mut()) {
        Ok(n) => n,
        Err(err) => {
            eprintln!("Error encoding PCM to MP3: {:?}", err);
            return Err(-4);
        }
    };
    unsafe {
        mp3_out.set_len(mp3_out.len() + encoded_size);
    }

    mp3_out.reserve(7200);
    let flushed_size = match encoder.flush::<FlushNoGap>(mp3_out.spare_capacity_mut()) {
        Ok(n) => n,
        Err(err) => {
            eprintln!("Error flushing LAME encoder: {:?}", err);
            return Err(-5);
        }
    };
    unsafe {
        mp3_out.set_len(mp3_out.len() + flushed_size);
    }

    if let Err(err) = output.write_all(&mp3_out) {
        eprintln!("Error writing MP3 data: {}", err);
        return Err(-3);
    }
    output
        .flush()
        .unwrap_or_else(|err| eprintln!("Error flushing output file: {}", err));

    Ok(mp3_out.len() as i64)
}

/// Encode `pcm_data` to a scratch MP3 file in [`temp_folder`], then copy it to
/// `resulting_mp3` and remove the temporary file.
pub fn encode_pcm_to_mp3_file(
    pcm_data: &[u8],
    base_name: &str,
    resulting_mp3: &Path,
) -> Result<i64, String> {
    let unique = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let pid = std::process::id();
    let temp_mp3 = temp_folder().join(format!("{}_{}_{}_concat.mp3", base_name, pid, unique));
    if temp_mp3.exists() {
        fs::remove_file(&temp_mp3)
            .map_err(|err| format!("Impossible de supprimer le fichier temporaire {} : {}", temp_mp3.display(), err))?;
    }

    let mp3_bytes = encode_mp3_raw(pcm_data, &temp_mp3).map_err(|code| {
        let _ = fs::remove_file(&temp_mp3);
        format!("Erreur lors de l'encodage MP3 avec LAME (code {})", code)
    })?;

    if resulting_mp3.exists() {
        fs::remove_file(resulting_mp3).map_err(|err| {
            let _ = fs::remove_file(&temp_mp3);
            format!("Impossible de remplacer {} : {}", resulting_mp3.display(), err)
        })?;
    }

    if let Err(err) = fs::copy(&temp_mp3, resulting_mp3) {
        let _ = fs::remove_file(&temp_mp3);
        return Err(format!(
            "Impossible de copier le MP3 vers {} : {}",
            resulting_mp3.display(),
            err
        ));
    }
    let _ = fs::remove_file(&temp_mp3);
    Ok(mp3_bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_sine_wave_pcm_to_non_empty_mp3() {
        // 0.25 s of 440 Hz sine wave at 22050 Hz, 16-bit mono LE PCM.
        let num_samples = (SAMPLE_RATE as usize) / 4;
        let mut pcm = Vec::with_capacity(num_samples * 2);
        for i in 0..num_samples {
            let t = i as f64 / SAMPLE_RATE;
            let sample = ((2.0 * std::f64::consts::PI * 440.0 * t).sin() * 12000.0) as i16;
            pcm.extend_from_slice(&sample.to_le_bytes());
        }

        let out = std::env::temp_dir().join(format!(
            "tts_core_mp3_test_{}.mp3",
            std::process::id()
        ));
        let written = encode_pcm_to_mp3_file(&pcm, "tts_core_test", &out).unwrap();
        assert!(written > 0, "expected non-empty MP3 output");
        let meta = fs::metadata(&out).unwrap();
        assert_eq!(meta.len() as i64, written);
        let _ = fs::remove_file(&out);
    }

    #[test]
    fn encodes_empty_pcm_to_empty_file_without_error() {
        let out = std::env::temp_dir().join(format!(
            "tts_core_mp3_empty_test_{}.mp3",
            std::process::id()
        ));
        let written = encode_mp3_raw(&[], &out).unwrap();
        assert_eq!(written, 0);
        assert!(out.exists());
        let _ = fs::remove_file(&out);
    }
}
