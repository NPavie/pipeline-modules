//! Pure sentence preparation and character-quota batching for ElevenLabs.

use crate::error::ElevenLabsError;
use crate::sanitize::sanitize_sentence;

/// A non-empty cleaned sentence retaining its 1-based original sentence index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexedSentence {
    /// 1-based index in the original input (matches `SentenceMark.id`).
    pub id: usize,
    /// Cleaned, non-empty text (guaranteed not to contain `\n`).
    pub text: String,
}

/// Result of preparing and batching a lot of sentences for ElevenLabs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreparedInput {
    /// Total number of sentences in the original input (including empty ones).
    pub total_sentences: usize,
    /// Non-empty sentences grouped into API batches respecting `max_chars`.
    pub batches: Vec<Vec<IndexedSentence>>,
}

/// Split `utf8_text` on `separator`, clean each sentence, track original 1-based
/// sentence indices, and group non-empty sentences into batches whose total
/// Unicode character count (including each sentence's trailing `'\n'`) never
/// exceeds `max_chars`.
///
/// * If `utf8_text` is empty (e.g. an empty DTBook preamble lot before `<h1>`),
///   returns `total_sentences = 0` and no batches (0 API calls).
/// * Sentences that become empty after [`sanitize_sentence`] are omitted from
///   `batches` so we never send consecutive `\n\n` to the API; their original
///   indices remain accounted for in `total_sentences` so merging reinserts
///   zero-duration marks in exact order.
/// * Returns [`ElevenLabsError::SentenceTooLong`] if a single sentence plus its
///   trailing `'\n'` exceeds `max_chars`.
pub fn prepare_batches(
    utf8_text: &str,
    separator: &str,
    max_chars: usize,
) -> Result<PreparedInput, ElevenLabsError> {
    if utf8_text.is_empty() {
        return Ok(PreparedInput {
            total_sentences: 0,
            batches: Vec::new(),
        });
    }

    let raw_sentences: Vec<&str> = if separator.is_empty() {
        vec![utf8_text]
    } else {
        utf8_text.split(separator).collect()
    };

    let total_sentences = raw_sentences.len();
    let mut batches: Vec<Vec<IndexedSentence>> = Vec::new();
    let mut current_batch: Vec<IndexedSentence> = Vec::new();
    let mut current_chars = 0usize;

    for (idx, raw) in raw_sentences.into_iter().enumerate() {
        let sentence_id = idx + 1;
        let cleaned = sanitize_sentence(raw);
        if cleaned.is_empty() {
            continue;
        }

        // +1 accounts for the trailing '\n' marker appended to every sentence.
        let sent_chars = cleaned.chars().count() + 1;
        if sent_chars > max_chars {
            return Err(ElevenLabsError::SentenceTooLong {
                sentence_id,
                char_len: sent_chars,
                max_chars,
            });
        }

        if !current_batch.is_empty() && current_chars + sent_chars > max_chars {
            batches.push(current_batch);
            current_batch = Vec::new();
            current_chars = 0;
        }

        current_batch.push(IndexedSentence {
            id: sentence_id,
            text: cleaned,
        });
        current_chars += sent_chars;
    }

    if !current_batch.is_empty() {
        batches.push(current_batch);
    }

    Ok(PreparedInput {
        total_sentences,
        batches,
    })
}

/// Build the exact text payload sent to ElevenLabs for one batch: every
/// sentence terminated by `'\n'`.
pub fn build_batch_text(batch: &[IndexedSentence]) -> String {
    let total_bytes: usize = batch.iter().map(|s| s.text.len() + 1).sum();
    let mut out = String::with_capacity(total_bytes);
    for sent in batch {
        out.push_str(&sent.text);
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_input_produces_zero_batches() {
        let prep = prepare_batches("", "\n", 5_000).unwrap();
        assert_eq!(prep.total_sentences, 0);
        assert!(prep.batches.is_empty());
    }

    #[test]
    fn preserves_total_count_while_skipping_empty_after_sanitization() {
        let prep = prepare_batches("Première.\n***\n\nDeuxième.", "\n", 100).unwrap();
        assert_eq!(prep.total_sentences, 4);
        assert_eq!(prep.batches.len(), 1);
        assert_eq!(
            prep.batches[0],
            vec![
                IndexedSentence {
                    id: 1,
                    text: "Première.".to_string()
                },
                IndexedSentence {
                    id: 4,
                    text: "Deuxième.".to_string()
                },
            ]
        );
        assert_eq!(build_batch_text(&prep.batches[0]), "Première.\nDeuxième.\n");
    }

    #[test]
    fn counts_unicode_chars_not_utf8_bytes_and_includes_newline() {
        // "ééé" = 3 Unicode chars (6 UTF-8 bytes), +1 for '\n' = 4 chars.
        // With max_chars = 8, two sentences fit (4 + 4 = 8), third splits.
        let prep = prepare_batches("ééé\nééé\nééé", "\n", 8).unwrap();
        assert_eq!(prep.total_sentences, 3);
        assert_eq!(prep.batches.len(), 2);
        assert_eq!(prep.batches[0].len(), 2);
        assert_eq!(prep.batches[1].len(), 1);
        assert_eq!(prep.batches[1][0].id, 3);
    }

    #[test]
    fn sentence_exceeding_model_quota_is_an_error() {
        // "abcdef" + '\n' = 7 > 6
        let err = prepare_batches("ok\nabcdef", "\n", 6).unwrap_err();
        match err {
            ElevenLabsError::SentenceTooLong {
                sentence_id,
                char_len,
                max_chars,
            } => {
                assert_eq!(sentence_id, 2);
                assert_eq!(char_len, 7);
                assert_eq!(max_chars, 6);
            }
            other => panic!("unexpected error: {:?}", other),
        }
    }

    #[test]
    fn all_empty_sentences_produces_zero_batches_but_keeps_count() {
        let prep = prepare_batches("***\n   \n*", "\n", 100).unwrap();
        assert_eq!(prep.total_sentences, 3);
        assert!(prep.batches.is_empty());
    }
}
