//! Batched ElevenLabs file synthesis producing an [`AudioFile`] identical in
//! shape to `acapela::synthesize`.

use std::path::Path;

use tts_core::{encode_pcm_to_mp3_file, pcm_duration_ms, AudioFile, VoiceSummary};

use crate::alignment::{extract_batch_marks, merge_batch_results, BatchAudio};
use crate::batching::{build_batch_text, prepare_batches};
use crate::client::{ElevenLabsTransport, SdkClient};
use crate::config::ElevenLabsConfig;
use crate::error::ElevenLabsError;

/// List all voices available on the ElevenLabs account associated with `api_key`.
pub async fn list_voices(api_key: &str) -> Result<Vec<VoiceSummary>, ElevenLabsError> {
    let client = SdkClient::new(api_key)?;
    client.list_voices().await
}

/// Resolve the human-readable voice name reported by ElevenLabs for `voice_id`.
pub async fn get_voice_name(api_key: &str, voice_id: &str) -> Result<String, ElevenLabsError> {
    let client = SdkClient::new(api_key)?;
    get_voice_name_with_transport(&client, voice_id).await
}

/// Transport-generic voice-name lookup for offline testing.
pub async fn get_voice_name_with_transport<T: ElevenLabsTransport>(
    transport: &T,
    voice_id: &str,
) -> Result<String, ElevenLabsError> {
    transport.get_voice_name(voice_id).await
}

/// Narrator string for DAISY 2.02 `ncc:narrator`:
/// `"{voice_name}, Elevenlabs"`.
pub fn narrator_label(voice_name: &str) -> String {
    format!("{}, Elevenlabs", voice_name)
}

/// Synthesize UTF-8 text (one sentence per separator occurrence) into an MP3
/// file using the configured ElevenLabs model and voice.
///
/// Returns an [`AudioFile`] matching the exact contract expected by
/// `tts_core::audio_files_to_json_with_ids` and `tts_core::lot_to_smil`.
pub async fn synthesize(
    config: &ElevenLabsConfig,
    utf8_text: &str,
    sentences_separator: &str,
    resulting_mp3: &Path,
) -> Result<AudioFile, ElevenLabsError> {
    let client = SdkClient::new(&config.api_key)?;
    synthesize_with_transport(
        &client,
        &config.voice_id,
        &config.model,
        config.max_chars_per_batch,
        utf8_text,
        sentences_separator,
        resulting_mp3,
    )
    .await
}

/// Transport-generic implementation of [`synthesize`], enabling deterministic
/// offline end-to-end testing.
pub async fn synthesize_with_transport<T: ElevenLabsTransport>(
    transport: &T,
    voice_id: &str,
    model_id: &str,
    max_chars_per_batch: usize,
    utf8_text: &str,
    sentences_separator: &str,
    resulting_mp3: &Path,
) -> Result<AudioFile, ElevenLabsError> {
    let prepared = prepare_batches(utf8_text, sentences_separator, max_chars_per_batch)?;
    let base_name = resulting_mp3
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "output".to_string());

    println!(
        "{} : {} phrases ({} batch(es) ElevenLabs)",
        base_name,
        prepared.total_sentences,
        prepared.batches.len()
    );

    let mut batch_audios: Vec<BatchAudio> = Vec::with_capacity(prepared.batches.len());

    for (bi, batch) in prepared.batches.iter().enumerate() {
        println!(
            "{} - batch {}/{} : {} phrases",
            base_name,
            bi + 1,
            prepared.batches.len(),
            batch.len()
        );
        let payload = build_batch_text(batch);
        let response = transport
            .convert_with_timestamps(voice_id, model_id, &payload)
            .await?;

        let (marks, warnings) = extract_batch_marks(
            batch,
            response.alignment.as_ref(),
            response.pcm_audio.len(),
        );
        for warning in &warnings {
            eprintln!("{} - batch {} : {}", base_name, bi + 1, warning);
        }

        println!(
            "{} - batch {}/{} : terminé, {} bytes PCM, {} marks",
            base_name,
            bi + 1,
            prepared.batches.len(),
            response.pcm_audio.len(),
            marks.len()
        );
        batch_audios.push(BatchAudio {
            pcm: response.pcm_audio,
            marks,
        });
    }

    let (pcm_data, sentences) = merge_batch_results(prepared.total_sentences, &batch_audios);

    println!(
        "{} - Encodage en MP3 de {} phrases",
        base_name, prepared.total_sentences
    );
    encode_pcm_to_mp3_file(&pcm_data, &base_name, resulting_mp3)
        .map_err(ElevenLabsError::Mp3Encoding)?;

    let bytesize = pcm_data.len();
    let duration = pcm_duration_ms(bytesize);
    println!(
        "{}: {} phrases, {} bytes, {} ms",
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

#[cfg(test)]
mod tests {
    use std::fs;
    use std::sync::{Arc, Mutex};

    use tts_core::{
        audio_files_to_json_with_ids, build_master_smil, build_ncc_html, lot_output_stem,
        lot_to_smil, lot_to_smil_with_elapsed, parse_dtbook_document, parse_dtbook_lots_detailed,
        smil_lot_output_stem, MasterSmilEntry, NccLotEntry, SAMPLE_RATE,
    };

    use super::*;
    use crate::alignment::CharacterAlignment;
    use crate::client::TtsBatchResponse;

    /// Deterministic mock transport: allocates 0.5 s of 22050 Hz PCM per
    /// sentence line (with an extra 0.1 s trailing silence per batch to exercise
    /// multi-batch drift-free offsetting).
    struct MockTransport {
        sent_texts: Arc<Mutex<Vec<String>>>,
    }

    impl MockTransport {
        fn new() -> Self {
            Self {
                sent_texts: Arc::new(Mutex::new(Vec::new())),
            }
        }
    }

    impl ElevenLabsTransport for MockTransport {
        async fn list_voices(&self) -> Result<Vec<VoiceSummary>, ElevenLabsError> {
            Ok(vec![VoiceSummary {
                id: "v_1".to_string(),
                name: "Claire".to_string(),
                language: "fr".to_string(),
            }])
        }

        async fn get_voice_name(&self, voice_id: &str) -> Result<String, ElevenLabsError> {
            Ok(match voice_id {
                "v_1" => "Claire".to_string(),
                other => other.to_string(),
            })
        }

        async fn convert_with_timestamps(
            &self,
            _voice_id: &str,
            _model_id: &str,
            text: &str,
        ) -> Result<TtsBatchResponse, ElevenLabsError> {
            self.sent_texts.lock().unwrap().push(text.to_string());

            let chars: Vec<String> = text.chars().map(|c| c.to_string()).collect();
            let mut starts = Vec::with_capacity(chars.len());
            let mut ends = Vec::with_capacity(chars.len());

            // Spread each sentence evenly across 0.5 s.
            let lines: Vec<&str> = text.strip_suffix('\n').unwrap_or(text).split('\n').collect();
            let mut cursor = 0.0f64;
            for line in &lines {
                let count = (line.chars().count() + 1) as f64; // chars + '\n'
                let step = 0.5 / count;
                for _ in line.chars() {
                    starts.push(cursor);
                    cursor += step;
                    ends.push(cursor);
                }
                // '\n'
                starts.push(cursor);
                cursor += step;
                ends.push(cursor);
            }

            // Total PCM = cursor + 0.1 s trailing silence
            let total_samples = ((cursor + 0.1) * SAMPLE_RATE).round() as usize;
            let mut pcm = Vec::with_capacity(total_samples * 2);
            for i in 0..total_samples {
                let t = i as f64 / SAMPLE_RATE;
                let sample = ((2.0 * std::f64::consts::PI * 330.0 * t).sin() * 6000.0) as i16;
                pcm.extend_from_slice(&sample.to_le_bytes());
            }

            Ok(TtsBatchResponse {
                pcm_audio: pcm,
                alignment: Some(CharacterAlignment {
                    characters: chars,
                    character_start_times_seconds: starts,
                    character_end_times_seconds: ends,
                }),
            })
        }
    }

    #[tokio::test]
    async fn end_to_end_dtbook_to_mp3_smil_and_json_with_empty_sentence_and_multi_batch() {
        let xml = r#"<?xml version="1.0" encoding="utf-8"?>
<dtbook><book>
    <frontmatter>
        <doctitle id="dt_1"><sent id="s_title">Titre *principal*.</sent></doctitle>
    </frontmatter>
    <bodymatter>
        <h1 id="h_ch1"><sent id="s_h1">Chapitre un.</sent></h1>
        <p>
            <sent id="s_empty">***</sent>
            <pagenum id="p_2">2</pagenum>
            <sent id="s_body1">Première phrase du chapitre.</sent>
            <sent id="s_body2">Deuxième phrase qui force un second batch.</sent>
        </p>
    </bodymatter>
</book></dtbook>"#;

        let lots = parse_dtbook_lots_detailed(xml).unwrap();
        assert_eq!(lots.len(), 2);

        let transport = MockTransport::new();
        let out_dir = std::env::temp_dir().join(format!(
            "elevenlabs_e2e_test_{}",
            std::process::id()
        ));
        let _ = fs::create_dir_all(&out_dir);

        // Lot 2 has 4 sentences (s_h1, s_empty, s_body1, s_body2).
        // With max_chars_per_batch = 45, s_h1 + s_body1 fit in batch 1 (13 + 29 = 42 <= 45),
        // s_empty is skipped from API, and s_body2 (42 chars) goes to batch 2.
        let lot2_stem = lot_output_stem("livre", 2);
        assert_eq!(lot2_stem, "livre_002");
        let mp3_path = out_dir.join(format!("{}.mp3", lot2_stem));

        let audio = synthesize_with_transport(
            &transport,
            "voice_test",
            "eleven_flash_v2_5",
            45,
            &lots[1].input.content,
            "\n",
            &mp3_path,
        )
        .await
        .unwrap();

        // Two API batches were sent, and "***" was neither sent nor leaked.
        let sent = transport.sent_texts.lock().unwrap().clone();
        assert_eq!(sent.len(), 2);
        assert_eq!(sent[0], "Chapitre un.\nPremière phrase du chapitre.\n");
        assert_eq!(sent[1], "Deuxième phrase qui force un second batch.\n");

        // MP3 file was genuinely encoded with LAME and is non-empty.
        assert!(mp3_path.is_file());
        assert!(fs::metadata(&mp3_path).unwrap().len() > 0);

        // All 4 sentences (including empty s_empty at id=2) have marks in order.
        assert_eq!(audio.sentences.len(), 4);
        assert_eq!(audio.sentences[0].id, 1);
        assert_eq!(audio.sentences[1].id, 2);
        assert_eq!(audio.sentences[2].id, 3);
        assert_eq!(audio.sentences[3].id, 4);
        // Empty sentence #2 stays pinned to end of sentence #1 (0s clip).
        assert_eq!(audio.sentences[1].pos, audio.sentences[0].pos);
        // Sentence #4 is offset past batch 1's actual PCM length (1.1s = 48510 bytes) + 0.5s = 1.6s.
        assert!(audio.sentences[3].pos > audio.sentences[2].pos);

        // Validate SMIL 1.0 output via tts_core::lot_to_smil
        let smil = lot_to_smil(&audio, &lots[1], "livre.xml", "livre_002.mp3");
        let doc = roxmltree::Document::parse_with_options(
            &smil,
            roxmltree::ParsingOptions {
                allow_dtd: true,
                ..Default::default()
            },
        )
        .expect("valid SMIL XML");
        assert!(smil.contains("livre.xml#h_ch1"));
        assert!(smil.contains("livre.xml#s_empty"));
        assert!(smil.contains("livre.xml#p_2"));
        assert!(smil.contains("livre.xml#s_body2"));
        assert!(doc.descendants().any(|n| n.attribute("id") == Some("par_p_2")));

        // Validate JSON output via tts_core::audio_files_to_json_with_ids
        let json = audio_files_to_json_with_ids(&[audio], &lots[1].input.ids);
        let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
        let endings = parsed[0]["endings"].as_array().unwrap();
        assert_eq!(endings.len(), 4);
        assert_eq!(endings[0]["id"], "s_h1");
        assert_eq!(endings[1]["id"], "s_empty");
        assert_eq!(endings[2]["id"], "s_body1");
        assert_eq!(endings[3]["id"], "s_body2");

        let _ = fs::remove_dir_all(&out_dir);
    }

    #[tokio::test]
    async fn end_to_end_daisy202_package_with_master_smil_ncc_and_for_html() {
        let xml = r#"<?xml version="1.0" encoding="utf-8"?>
<dtbook xml:lang="fr-FR">
    <head>
        <meta name="dc:Identifier" content="urn:uuid:test-1" />
        <meta name="dc:Title" content="Revue, été 2026" />
        <meta name="dc:Language" content="fr-FR" />
    </head>
    <book>
        <frontmatter>
            <doctitle id="doctitle"><pagenum id="p_i" page="front">i</pagenum><sent id="s_t">Revue, été 2026</sent></doctitle>
        </frontmatter>
        <bodymatter>
            <h1 id="part_1"><pagenum id="p_1" page="normal">1</pagenum><sent id="s_1">Éditorial:</sent></h1>
            <p><sent id="s_2">Première phrase.</sent></p>
            <sidebar><p><sent id="s_3">Encadré.</sent></p></sidebar>
            <note id="fn_1" class="Footnote"><p><sent id="s_4">Note bas de page.</sent></p></note>
            <h2 id="part_2"><pagenum id="p_s1" page="special">A-1</pagenum><sent id="s_5">Annexe</sent></h2>
            <note id="en_1" class="Endnote"><p><sent id="s_6">Note de fin.</sent></p></note>
        </bodymatter>
    </book>
</dtbook>"#;

        let parsed = parse_dtbook_document(xml).unwrap();
        let transport = MockTransport::new();
        let voice_name = get_voice_name_with_transport(&transport, "v_1")
            .await
            .unwrap();
        let narrator = narrator_label(&voice_name);
        assert_eq!(narrator, "Claire, Elevenlabs");

        let out_dir = std::env::temp_dir().join(format!(
            "elevenlabs_daisy202_test_{}",
            std::process::id()
        ));
        let _ = fs::create_dir_all(&out_dir);

        let mut elapsed_ms: i64 = 0;
        let mut master_entries = Vec::new();
        let mut ncc_entries = Vec::new();

        for (idx, lot) in parsed.lots.iter().enumerate() {
            let lot_num = idx + 1;
            let stem = smil_lot_output_stem(lot_num, &lot.title_text);
            let mp3_name = format!("{stem}.mp3");
            let smil_name = format!("{stem}.smil");
            let mp3_path = out_dir.join(&mp3_name);

            let audio = synthesize_with_transport(
                &transport,
                "v_1",
                "eleven_flash_v2_5",
                40_000,
                &lot.input.content,
                "\n",
                &mp3_path,
            )
            .await
            .unwrap();

            // Simulate --for-html: text references point to revue.html
            let smil_out =
                lot_to_smil_with_elapsed(&audio, lot, "revue.html", &mp3_name, elapsed_ms);
            assert!(smil_out.xml.contains("revue.html#"));
            assert!(smil_out.xml.contains(&mp3_name));
            fs::write(out_dir.join(&smil_name), &smil_out.xml).unwrap();

            elapsed_ms += smil_out.duration_ms;
            master_entries.push(MasterSmilEntry {
                lot_number: lot_num,
                title_text: lot.title_text.clone(),
                smil_filename: smil_name.clone(),
                entry_par_id: smil_out.entry_par_id.clone(),
            });
            ncc_entries.push(NccLotEntry {
                lot_number: lot_num,
                lot,
                smil_filename: smil_name,
                entry_par_id: smil_out.entry_par_id,
            });
        }

        let doc_title = &parsed.lots[0].title_text;
        let master = build_master_smil(doc_title, elapsed_ms, &master_entries);
        let ncc = build_ncc_html(&parsed.metadata, doc_title, &narrator, elapsed_ms, &ncc_entries);

        let master_doc = roxmltree::Document::parse_with_options(
            &master,
            roxmltree::ParsingOptions {
                allow_dtd: true,
                ..Default::default()
            },
        )
        .expect("valid master.smil");
        let ncc_doc = roxmltree::Document::parse_with_options(
            &ncc,
            roxmltree::ParsingOptions {
                allow_dtd: true,
                ..Default::default()
            },
        )
        .expect("valid ncc.html");

        let master_total = master_doc
            .descendants()
            .find(|n| n.attribute("name") == Some("ncc:timeInThisSmil"))
            .and_then(|n| n.attribute("content"));
        let ncc_total = ncc_doc
            .descendants()
            .find(|n| n.attribute("name") == Some("ncc:totalTime"))
            .and_then(|n| n.attribute("content"));
        assert_eq!(master_total, ncc_total);
        assert!(elapsed_ms > 0);

        assert!(master.contains("001-Revue_été_2026.smil#par_doctitle"));
        assert!(master.contains("002-Éditorial.smil#par_part_1"));
        assert!(master.contains("003-Annexe.smil#par_part_2"));
        assert!(ncc.contains("class=\"page-front\""));
        assert!(ncc.contains("class=\"page-normal\""));
        assert!(ncc.contains("class=\"page-special\""));
        assert!(ncc.contains("name=\"ncc:files\" content=\"9\""));
        assert!(ncc.contains("name=\"ncc:depth\" content=\"2\""));
        assert!(ncc.contains("name=\"ncc:sidebars\" content=\"1\""));
        assert!(ncc.contains("name=\"ncc:footnotes\" content=\"1\""));
        assert!(ncc.contains("name=\"ncc:endnotes\" content=\"1\""));

        let _ = fs::remove_dir_all(&out_dir);
    }

    #[tokio::test]
    async fn empty_lot_makes_zero_api_calls_and_writes_empty_mp3() {
        let transport = MockTransport::new();
        let mp3_path = std::env::temp_dir().join(format!(
            "elevenlabs_empty_lot_{}.mp3",
            std::process::id()
        ));

        let audio = synthesize_with_transport(
            &transport,
            "voice_test",
            "eleven_flash_v2_5",
            40_000,
            "",
            "\n",
            &mp3_path,
        )
        .await
        .unwrap();

        assert!(transport.sent_texts.lock().unwrap().is_empty());
        assert_eq!(audio.duration, 0);
        assert_eq!(audio.bytesize, 0);
        assert!(audio.sentences.is_empty());
        assert!(mp3_path.is_file());
        let _ = fs::remove_file(&mp3_path);
    }
}
