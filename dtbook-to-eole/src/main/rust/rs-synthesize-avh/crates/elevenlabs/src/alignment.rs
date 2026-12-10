//! Character-alignment timestamp extraction and multi-batch PCM/mark merging.

use std::collections::HashMap;

use tts_core::{pcm_bytes_from_seconds, SentenceMark};

use crate::batching::IndexedSentence;

/// SDK-agnostic representation of ElevenLabs' `alignment` object.
#[derive(Debug, Clone, PartialEq)]
pub struct CharacterAlignment {
    pub characters: Vec<String>,
    pub character_start_times_seconds: Vec<f64>,
    pub character_end_times_seconds: Vec<f64>,
}

/// Output of one synthesized batch ready for concatenation and mark merging.
#[derive(Debug, Clone, Default)]
pub struct BatchAudio {
    /// Raw 16-bit signed LE mono PCM bytes at 22050 Hz.
    pub pcm: Vec<u8>,
    /// End-of-sentence marks with byte positions relative to `pcm`.
    pub marks: Vec<SentenceMark>,
}

/// Extract per-sentence end marks (byte positions relative to `batch_pcm_len`)
/// from ElevenLabs `alignment` metadata by locating `\n` sentence delimiters.
///
/// Returns `(marks, warnings)` — always produces one [`SentenceMark`] per
/// sentence in `batch`, preserving exact 1-based IDs even if the API omits
/// trailing or intermediate `\n` characters.
pub fn extract_batch_marks(
    batch: &[IndexedSentence],
    alignment: Option<&CharacterAlignment>,
    batch_pcm_len: usize,
) -> (Vec<SentenceMark>, Vec<String>) {
    let mut warnings = Vec::new();
    if batch.is_empty() {
        return (Vec::new(), warnings);
    }

    let aligned_end = batch_pcm_len - (batch_pcm_len % 2);

    let Some(align) = alignment else {
        warnings.push(format!(
            "Alignement absent pour un batch de {} phrases : position de fin fixée à la fin du batch PCM.",
            batch.len()
        ));
        let marks = batch
            .iter()
            .map(|s| SentenceMark {
                id: s.id,
                pos: aligned_end,
            })
            .collect();
        return (marks, warnings);
    };

    let len = align
        .characters
        .len()
        .min(align.character_end_times_seconds.len());
    if len == 0 {
        warnings.push(format!(
            "Alignement vide pour un batch de {} phrases : position de fin fixée à la fin du batch PCM.",
            batch.len()
        ));
        let marks = batch
            .iter()
            .map(|s| SentenceMark {
                id: s.id,
                pos: aligned_end,
            })
            .collect();
        return (marks, warnings);
    }

    let mut end_times_sec: Vec<f64> = Vec::with_capacity(batch.len());
    for i in 0..len {
        if align.characters[i] == "\n" {
            end_times_sec.push(align.character_end_times_seconds[i]);
        }
    }

    // ElevenLabs sometimes omits the final trailing '\n' from `alignment.characters`.
    // When we have exactly `batch.len() - 1` newlines, the last sentence ends at
    // the last character timestamp.
    if end_times_sec.len() + 1 == batch.len() {
        if let Some(&last_end) = align.character_end_times_seconds[..len].last() {
            end_times_sec.push(last_end);
        }
    }

    if end_times_sec.len() != batch.len() {
        warnings.push(format!(
            "Nombre de marqueurs '\\n' détectés ({}) différent du nombre de phrases du batch ({}).",
            end_times_sec.len(),
            batch.len()
        ));
    }

    let mut marks = Vec::with_capacity(batch.len());
    let mut prev_pos = 0usize;

    for (i, sent) in batch.iter().enumerate() {
        let raw_pos = match end_times_sec.get(i) {
            Some(&sec) => pcm_bytes_from_seconds(sec, batch_pcm_len),
            None => aligned_end,
        };
        let pos = raw_pos.max(prev_pos);
        marks.push(SentenceMark { id: sent.id, pos });
        prev_pos = pos;
    }

    (marks, warnings)
}

/// Concatenate all batch PCM buffers, offset each batch's marks by the actual
/// accumulated PCM byte size of all preceding batches (preventing drift), and
/// reinsert empty sentences (`1..=total_sentences`) as zero-duration marks at
/// the preceding sentence's end position (or `0` before the first non-empty
/// sentence).
pub fn merge_batch_results(
    total_sentences: usize,
    batches: &[BatchAudio],
) -> (Vec<u8>, Vec<SentenceMark>) {
    let total_pcm_bytes: usize = batches.iter().map(|b| b.pcm.len()).sum();
    let mut pcm_data = Vec::with_capacity(total_pcm_bytes);
    let mut pos_by_id: HashMap<usize, usize> = HashMap::with_capacity(total_sentences);

    let mut accumulated_bytes = 0usize;
    for batch in batches {
        for mark in &batch.marks {
            pos_by_id.insert(mark.id, accumulated_bytes + mark.pos);
        }
        pcm_data.extend_from_slice(&batch.pcm);
        accumulated_bytes += batch.pcm.len();
    }

    let mut sentences = Vec::with_capacity(total_sentences);
    let mut last_pos = 0usize;
    for id in 1..=total_sentences {
        let pos = pos_by_id
            .get(&id)
            .copied()
            .map(|p| p.max(last_pos))
            .unwrap_or(last_pos);
        sentences.push(SentenceMark { id, pos });
        last_pos = pos;
    }

    (pcm_data, sentences)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_alignment(chars: &str, end_times: &[f64]) -> CharacterAlignment {
        let characters: Vec<String> = chars.chars().map(|c| c.to_string()).collect();
        assert_eq!(characters.len(), end_times.len());
        CharacterAlignment {
            characters,
            character_start_times_seconds: vec![0.0; end_times.len()],
            character_end_times_seconds: end_times.to_vec(),
        }
    }

    #[test]
    fn extracts_marks_from_newline_delimiters() {
        let batch = vec![
            IndexedSentence {
                id: 1,
                text: "ab".to_string(),
            },
            IndexedSentence {
                id: 2,
                text: "cd".to_string(),
            },
        ];
        // "ab\ncd\n" -> newlines at index 2 (1.0s) and index 5 (2.0s)
        let align = make_alignment("ab\ncd\n", &[0.3, 0.8, 1.0, 1.3, 1.8, 2.0]);
        // 2.5s of PCM = 110250 bytes (includes 0.5s trailing silence)
        let (marks, warnings) = extract_batch_marks(&batch, Some(&align), 110_250);
        assert!(warnings.is_empty(), "{:?}", warnings);
        assert_eq!(
            marks,
            vec![
                SentenceMark { id: 1, pos: 44_100 },
                SentenceMark { id: 2, pos: 88_200 },
            ]
        );
    }

    #[test]
    fn handles_missing_trailing_newline_without_warning() {
        let batch = vec![
            IndexedSentence {
                id: 1,
                text: "ab".to_string(),
            },
            IndexedSentence {
                id: 2,
                text: "cd".to_string(),
            },
        ];
        // Trailing '\n' omitted by API
        let align = make_alignment("ab\ncd", &[0.3, 0.8, 1.0, 1.3, 2.0]);
        let (marks, warnings) = extract_batch_marks(&batch, Some(&align), 88_200);
        assert!(warnings.is_empty(), "{:?}", warnings);
        assert_eq!(
            marks,
            vec![
                SentenceMark { id: 1, pos: 44_100 },
                SentenceMark { id: 2, pos: 88_200 },
            ]
        );
    }

    #[test]
    fn merges_multiple_batches_using_actual_pcm_size_and_reinserts_empty_sentences() {
        // Original 5 sentences:
        // 1: empty -> pos 0
        // 2: batch 1, ends at 40_000 (batch 1 PCM is 44_100 with trailing silence!)
        // 3: empty -> pos 40_000 (immediately after sentence 2)
        // 4: batch 2, ends at 22_050 relative to batch 2 -> 44_100 + 22_050 = 66_150
        // 5: empty -> pos 66_150
        let batch1 = BatchAudio {
            pcm: vec![0u8; 44_100],
            marks: vec![SentenceMark { id: 2, pos: 40_000 }],
        };
        let batch2 = BatchAudio {
            pcm: vec![1u8; 44_100],
            marks: vec![SentenceMark { id: 4, pos: 22_050 }],
        };

        let (pcm, marks) = merge_batch_results(5, &[batch1, batch2]);
        assert_eq!(pcm.len(), 88_200);
        assert_eq!(
            marks,
            vec![
                SentenceMark { id: 1, pos: 0 },
                SentenceMark { id: 2, pos: 40_000 },
                SentenceMark { id: 3, pos: 40_000 },
                SentenceMark { id: 4, pos: 66_150 },
                SentenceMark { id: 5, pos: 66_150 },
            ]
        );
    }

    #[test]
    fn warns_and_falls_back_when_alignment_is_missing() {
        let batch = vec![IndexedSentence {
            id: 1,
            text: "bonjour".to_string(),
        }];
        let (marks, warnings) = extract_batch_marks(&batch, None, 44_101);
        assert_eq!(warnings.len(), 1);
        assert_eq!(marks, vec![SentenceMark { id: 1, pos: 44_100 }]);
    }
}
