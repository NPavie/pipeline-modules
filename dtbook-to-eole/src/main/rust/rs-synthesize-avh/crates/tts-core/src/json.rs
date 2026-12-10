//! JSON output — port of `toJson()` from acapela.cpp, rebuilt with serde.
//!
//! The JSON shape is identical to the legacy output (field names, field
//! order, `id` serialized as a string, `ms` extrapolated proportionally from
//! the byte position). Only the whitespace differs: the legacy output used
//! hand-rolled 4-space indentation, serde_json produces 2-space pretty
//! printing. Any JSON parser accepts both.

use serde::Serialize;

use crate::types::AudioFile;

#[derive(Serialize)]
struct JsonSentenceMark {
    id: String,
    bytes: usize,
    ms: i64,
}

#[derive(Serialize)]
struct JsonAudioFile {
    result_file: String,
    duration: i64,
    bytesize: usize,
    endings: Vec<JsonSentenceMark>,
}

/// Port of `toJson(std::vector<AudioFile>)`.
pub fn audio_files_to_json(results: &[AudioFile]) -> String {
    audio_files_to_json_with_ids(results, &[])
}

/// Like [`audio_files_to_json`], but reuses the original sentence ids from a
/// JSON input file (see [`crate::input`]) instead of the numeric sentence
/// numbers.
///
/// `sentence_ids` is indexed by sentence number (`SentenceMark.id - 1`, i.e.
/// the position of the sentence in the input). Marks without a known id —
/// plain-text input, or more sentences than ids — keep the legacy numeric id.
pub fn audio_files_to_json_with_ids(results: &[AudioFile], sentence_ids: &[String]) -> String {
    let files: Vec<JsonAudioFile> = results
        .iter()
        .map(|res| JsonAudioFile {
            result_file: res.result_file.clone(),
            duration: res.duration,
            bytesize: res.bytesize,
            endings: res
                .sentences
                .iter()
                .map(|mark| JsonSentenceMark {
                    id: sentence_ids
                        .get(mark.id.saturating_sub(1))
                        .cloned()
                        .unwrap_or_else(|| mark.id.to_string()),
                    bytes: mark.pos,
                    // C++: (long)(duration * ((double)pos / bytesize)) — the
                    // double division by a zero bytesize was UB; here it
                    // yields 0.
                    ms: if res.bytesize > 0 {
                        (res.duration as f64 * (mark.pos as f64 / res.bytesize as f64)) as i64
                    } else {
                        0
                    },
                })
                .collect(),
        })
        .collect();
    serde_json::to_string_pretty(&files).unwrap_or_else(|_| "[]".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::SentenceMark;

    #[test]
    fn json_shape_matches_legacy() {
        let file = AudioFile {
            result_file: "/tmp/out.mp3".to_string(),
            duration: 10_000,
            bytesize: 100_000,
            audio_data: vec![],
            sentences: vec![
                SentenceMark { id: 1, pos: 25_000 },
                SentenceMark { id: 2, pos: 100_000 },
            ],
        };
        let json = audio_files_to_json(&[file]);
        let value: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert!(value.is_array());
        let entry = &value[0];
        assert_eq!(entry["result_file"], "/tmp/out.mp3");
        assert_eq!(entry["duration"], 10_000);
        assert_eq!(entry["bytesize"], 100_000);
        let endings = entry["endings"].as_array().unwrap();
        assert_eq!(endings.len(), 2);
        // id serialized as string, like the legacy output.
        assert_eq!(endings[0]["id"], "1");
        assert_eq!(endings[0]["bytes"], 25_000);
        // 10000 * 25000/100000 = 2500
        assert_eq!(endings[0]["ms"], 2_500);
        assert_eq!(endings[1]["ms"], 10_000);
    }

    #[test]
    fn empty_results_produce_empty_array() {
        assert_eq!(audio_files_to_json(&[]), "[]");
    }

    #[test]
    fn sentence_ids_replace_numeric_ids() {
        let file = AudioFile {
            result_file: "/tmp/out.mp3".to_string(),
            duration: 10_000,
            bytesize: 100_000,
            audio_data: vec![],
            sentences: vec![
                SentenceMark { id: 1, pos: 25_000 },
                SentenceMark { id: 2, pos: 100_000 },
            ],
        };
        let json = audio_files_to_json_with_ids(
            &[file],
            &["id_legals_avh_1".to_string(), "id_legals_audio_1".to_string()],
        );
        let value: serde_json::Value = serde_json::from_str(&json).unwrap();
        let endings = value[0]["endings"].as_array().unwrap();
        assert_eq!(endings[0]["id"], "id_legals_avh_1");
        assert_eq!(endings[1]["id"], "id_legals_audio_1");
        // positions unchanged
        assert_eq!(endings[0]["bytes"], 25_000);
        assert_eq!(endings[1]["ms"], 10_000);
    }

    #[test]
    fn unknown_sentence_ids_fall_back_to_numeric() {
        let file = AudioFile {
            result_file: "/tmp/out.mp3".to_string(),
            duration: 10_000,
            bytesize: 100_000,
            audio_data: vec![],
            sentences: vec![
                SentenceMark { id: 1, pos: 50_000 },
                SentenceMark { id: 2, pos: 100_000 },
            ],
        };
        // Only one id for two sentences: the second falls back to "2".
        let json = audio_files_to_json_with_ids(&[file], &["only_id".to_string()]);
        let value: serde_json::Value = serde_json::from_str(&json).unwrap();
        let endings = value[0]["endings"].as_array().unwrap();
        assert_eq!(endings[0]["id"], "only_id");
        assert_eq!(endings[1]["id"], "2");
    }
}
