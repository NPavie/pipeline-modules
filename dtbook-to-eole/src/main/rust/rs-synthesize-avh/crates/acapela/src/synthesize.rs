//! File synthesis — port of `synthesize()` from acapela.cpp.
//!
//! Splits the content into batches (see [`crate::batching`]), synthesizes each
//! batch through a dedicated channel while collecting the PCM audio and the
//! end-of-sentence marks, concatenates the audio and encodes a single MP3.

use std::ffi::c_void;
use std::fs;
use std::path::Path;

use nscube_sys as nsc;

use crate::batching::{self, BatchResult};
use crate::callbacks::{self, BatchCollector};
use crate::connection::AcapelaConnection;
use crate::error::AcapelaError;
use crate::mp3::{encode_mp3_raw, temp_folder};
use crate::speak::{open_channel /*, load_lexicon, unload_lexicon */};
use crate::types::{pcm_duration_ms, AudioFile};
use crate::voice::Voice;

/// Synthesize UTF-8 text (one sentence per separator occurrence) into an MP3
/// file — port of `synthesize()`.
///
/// Returns the [`AudioFile`] describing the result: output path, duration,
/// byte size, raw PCM and the end-of-sentence marks (remapped to sentence
/// numbers, positions valid in the concatenated PCM stream).
pub fn synthesize(
    conn: &AcapelaConnection,
    utf8_text: &str,
    voice: &Voice,
    sentences_separator: &str,
    resulting_mp3: &Path,
) -> Result<AudioFile, AcapelaError> {
    let batches = batching::split_into_batches(
        utf8_text,
        sentences_separator,
        batching::BATCH_MAX_SENTENCES,
        batching::BATCH_MAX_CHAR_SIZE,
    );
    let sentences_counter: usize = batches.iter().map(|b| b.len()).sum();
    let base_name = resulting_mp3
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "output".to_string());
    println!("{} : {} phrases", base_name, sentences_counter);

    // Mark counter is global across batches (C++ `testSansOffset`).
    let mut mark_offset = 0usize;
    let mut batch_results: Vec<BatchResult> = Vec::with_capacity(batches.len());

    for (bi, batch) in batches.iter().enumerate() {
        println!("{} - batch {} : {} phrases", base_name, bi, batch.len());
        let tagged_text = batching::build_marked_text(batch, &mut mark_offset);

        let mut guard = open_channel(conn, voice)?;

        // Port of the nscInfoVoice call: result checked, data unused.
        let mut voice_info = voice.raw;
        let code = unsafe { nsc::nscInfoVoice(guard.tts, 0, &mut voice_info) };
        if code != nsc::NSC_OK {
            return Err(AcapelaError::with_name(code, "Could get voice info"));
        }

        //load_lexicon(conn, guard.tts);

        let text = std::ffi::CString::new(tagged_text).map_err(|_| {
            AcapelaError::new(nsc::NSC_ERR_INVALID_PARAM, "Text contains a NUL byte")
        })?;
        let code = unsafe { nsc::nscAddTextUTF8(guard.tts, text.as_ptr(), std::ptr::null_mut()) };
        if code != nsc::NSC_OK {
            return Err(AcapelaError::with_name(code, "Could not add utf8 text"));
        }

        let mut collector = BatchCollector::default();
        let mut exec_data = nsc::NSC_EXEC_DATA::zeroed();
        exec_data.ulEventFilter = nsc::NSC_EVTBIT_BOOKMARK;
        exec_data.bEventSynchroReq = 1;
        // Same scratch sound buffer as the C++ ("essai avec un sounbuffer"):
        // sizeof(short) * 16384 zeroed bytes.
        let mut sound_buffer = vec![0u8; std::mem::size_of::<i16>() * 16384];
        exec_data.vsSoundData.uiSize = sound_buffer.len() as u32;
        exec_data.vsSoundData.pSoundBuffer = sound_buffer.as_mut_ptr();
        exec_data.pAppInstanceData = &mut collector as *mut BatchCollector as *mut c_void;
        exec_data.pfnSpeechData = Some(callbacks::batch_data);
        exec_data.pfnSpeechEvent = Some(callbacks::batch_event);

        let code = unsafe { nsc::nscExecChannel(guard.tts, &mut exec_data) };
        if code != nsc::NSC_OK {
            // Guard Drop unlocks + closes the channel — the C++ leaked it here.
            return Err(AcapelaError::with_name(
                code,
                "A problem happened during synthesis with nscExecChannel",
            ));
        }

        //unload_lexicon(conn, guard.tts);
        guard.unlock_and_close()?;
        println!("{} - batch {} : completed,  {} bytes, {} marks", base_name, bi, collector.audio.len(), collector.marks.len());
        batch_results.push(BatchResult {
            audio: collector.audio,
            marks: collector.marks,
        });
    }

    // Merge marks across batches, warning about gaps like the C++ stderr
    // messages. The C++ built a "<stem>.txt" path for the message text only.
    let txt_path = format!("{}.txt", base_name);
    let (sentences, warnings) = batching::merge_batch_results(&batch_results, &txt_path);
    for warning in &warnings {
        eprintln!("{}", warning);
    }

    let mut pcm_data: Vec<u8> = Vec::new();
    for result in &batch_results {
        pcm_data.extend_from_slice(&result.audio);
    }

    println!(
        "{} - Encodage en MP3 de {} phrases ",
        base_name, sentences_counter
    );
    // Encode the concatenated PCM to a temp file, then move it to the target —
    // preserving the C++ two-step flow.
    let temp_mp3 = temp_folder().join(format!("{}_concat.mp3", base_name));
    if temp_mp3.exists() {
        fs::remove_file(&temp_mp3)?;
    }
    if let Err(error) = encode_mp3_raw(&pcm_data, &temp_mp3) {
        return Err(AcapelaError::new(
            nsc::NSC_ERR_INVALID_AUDIO_FILE,
            format!("A problem happened during mp3 encoding with lame - internal error : {}", error),
        ));
    }

    println!("{} - copying {} to {}", base_name, temp_mp3.display(), resulting_mp3.display());

    if resulting_mp3.exists() {
        fs::remove_file(&resulting_mp3)?;
    }
    
    if let Err(error) = fs::copy(&temp_mp3, &resulting_mp3) {
        eprintln!("Error copying MP3 file: {}", error);
        return Err(AcapelaError::with_name(
            nsc::NSC_ERR_INVALID_AUDIO_FILE,
            "A problem happened during file copy",
        ));
    }
    fs::remove_file(&temp_mp3)?;

    let bytesize = pcm_data.len();
    let duration = pcm_duration_ms(bytesize);
    println!(
        "{}: {} phrases, {} bytes,  {} ms",
        base_name,
        sentences.len(),
        bytesize,
        duration
    );

    Ok(AudioFile {
        result_file: resulting_mp3.to_string_lossy().into_owned(),
        duration,
        bytesize,
        audio_data: pcm_data,
        sentences,
    })
}
