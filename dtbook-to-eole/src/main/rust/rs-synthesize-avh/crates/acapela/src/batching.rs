//! Batched-sentence synthesis logic — pure, OS-independent port of the
//! splitting / mark-injection / mark-merging parts of `synthesize()` in
//! acapela.cpp.
//!
//! Why batching exists (comments preserved from the C++): the Acapela server
//! buffer is limited — with more than ~8000 sentences the synthesis fails with
//! error -13 (NSC_ERR_CHANNEL_NOTREADY), and past ~100 000 UTF-8 characters the
//! synthesis crashes in ~80% of cases. Content is therefore split into batches
//! of at most 4096 sentences / 64 000 characters, additionally force-split on
//! voice changes (`\vce=speaker`).

use crate::types::SentenceMark;

/// Max sentences per batch (C++: `batchMaxSize = 4096`).
///
/// Quirk preserved from the C++: the split condition is
/// `(counter + 1) == batchMaxSize` checked before pushing, so batches
/// effectively hold at most `BATCH_MAX_SENTENCES - 1` = 4095 sentences.
pub const BATCH_MAX_SENTENCES: usize = 4096;
/// Max accumulated characters per batch (C++: `batchMaxCharSize = 64000`).
pub const BATCH_MAX_CHAR_SIZE: usize = 64000;

/// Acapela tag announcing a voice change; forces a new batch.
pub const VOICE_CHANGE_PREFIX: &str = "\\vce=speaker";

/// C `isspace()` equivalent: ' ', '\t', '\n', '\v', '\f', '\r'.
fn is_c_space(c: u8) -> bool {
    c == b' ' || (b'\x09'..=b'\x0d').contains(&c)
}

/// Port of `trim_copy()` (ltrim/rtrim with C `isspace` semantics).
pub fn trim_copy(s: &str) -> String {
    let bytes = s.as_bytes();
    let start = bytes
        .iter()
        .position(|c| !is_c_space(*c))
        .unwrap_or(bytes.len());
    let end = bytes
        .iter()
        .rposition(|c| !is_c_space(*c))
        .map(|i| i + 1)
        .unwrap_or(start);
    s[start..end].to_string()
}

/// Split `text` on `separator` and group the sentences into batches,
/// honoring the sentence/character caps and voice-change splits.
///
/// Faithful port of the two-phase loop in `synthesize()` (acapela.cpp),
/// including its edge cases:
/// * the trailing chunk after the last separator is always appended as a
///   sentence (even when empty, e.g. text ending with the separator);
/// * the first sentence of a batch never triggers a voice-change split
///   (`isFirstSentence` check);
/// * the check happens *before* pushing the sentence, so a batch can never
///   exceed the caps.
///
/// One deliberate difference: the C++ prints a "Niveau de titre" debug line on
/// stdout when the trailing chunk starts a voice-change batch; that noise is
/// dropped here.
pub fn split_into_batches(
    text: &str,
    separator: &str,
    max_sentences: usize,
    max_chars: usize,
) -> Vec<Vec<String>> {
    let mut batches: Vec<Vec<String>> = vec![Vec::new()];
    let mut batch_sentences_counter = 0usize;
    let mut char_count = 0usize;

    let mut start = 0usize;
    let mut end = text[start..].find(separator).map(|i| start + i);

    while let Some(e) = end {
        let sent = text[start..e].to_string();
        let sent_len = sent.len();
        let is_first_sentence = batches.last().map(Vec::is_empty).unwrap_or(true);
        if (batch_sentences_counter + 1) == max_sentences
            || (!is_first_sentence && sent.starts_with(VOICE_CHANGE_PREFIX))
            || (char_count + sent_len) > max_chars
        {
            batch_sentences_counter = 0;
            char_count = 0;
            batches.push(Vec::new());
        }
        batches.last_mut().unwrap().push(sent);
        batch_sentences_counter += 1;
        char_count += sent_len;

        start = e + separator.len();
        end = text[start..].find(separator).map(|i| start + i);
    }

    // Trailing chunk (after the last separator, or the whole text when the
    // separator never occurs) — always appended, like the C++.
    let sent = text[start..].to_string();
    let is_first_sentence = batches.last().map(Vec::is_empty).unwrap_or(true);
    if (batch_sentences_counter + 1) == max_sentences
        || (!is_first_sentence && sent.starts_with(VOICE_CHANGE_PREFIX))
        || (char_count + sent.len()) > max_chars
    {
        batches.push(Vec::new());
    }
    batches.last_mut().unwrap().push(sent);

    batches
}

/// Build the marked-up text for one batch — port of the `toSynth` stringstream
/// loop in `synthesize()`.
///
/// Each sentence is wrapped as:
///
/// ```text
/// \mrk=<offset+1>\ <sentence>[.] \mrk=<offset+2>\ \n
/// ```
///
/// * mark IDs are **odd = sentence start, even = sentence end**;
/// * `mark_offset` is a *global* counter shared across all batches of one
///   synthesis (the C++ `testSansOffset` is only ever incremented);
/// * a trailing `.` is added unless the sentence already ends with `.`, `!`
///   or `?`;
/// * whitespace is trimmed (C `isspace` semantics) and an empty sentence
///   produces no added point;
/// * double quotes are removed (they cause synthesis errors).
pub fn build_marked_text(batch: &[String], mark_offset: &mut usize) -> String {
    let mut out = String::new();
    for sent in batch {
        let mut to_speak = trim_copy(sent);
        let add_point = match to_speak.as_bytes().last() {
            Some(&last) => last != b'.' && last != b'!' && last != b'?',
            None => false,
        };
        //Nettoyage selon observations en test :
        // - La presence de " provoque beaucoup d'erreurs lors de la synthèse, donc on les supprime.
        to_speak = to_speak.replace('"', ""); // Remove all double quotes to avoid issues
        out.push_str(&format!(
            "\\mrk={}\\ {}{} \\mrk={}\\ \n",
            *mark_offset + 1,
            to_speak,
            if add_point { "." } else { "" },
            *mark_offset + 2
        ));
        *mark_offset += 2;
    }
    out
}

/// One batch's synthesis outcome: raw PCM audio and the marks received.
#[derive(Debug, Clone, Default)]
pub struct BatchResult {
    pub audio: Vec<u8>,
    pub marks: Vec<SentenceMark>,
}

/// Merge the per-batch results into the final sentence list — port of the
/// mark-remapping loop in `synthesize()`.
///
/// * only **even** (end-of-sentence) marks are kept, remapped to `id / 2`;
/// * byte positions are offset by the total audio size of all previous
///   batches, so they index into the concatenated PCM;
/// * gaps in the mark ID sequence produce warnings (the C++ printed
///   "!!! Phrases manquantes" on stderr) — the caller decides what to do
///   with them.
///
/// `txt_path` is only used inside the warning message, for parity with the
/// C++ output (it referred to a debug `.txt` file it never wrote).
pub fn merge_batch_results(
    batch_results: &[BatchResult],
    txt_path: &str,
) -> (Vec<SentenceMark>, Vec<String>) {
    let total_sentences: usize = batch_results.iter().map(|b| b.marks.len()).sum();
    let mut sentences = Vec::with_capacity(total_sentences);
    let mut warnings = Vec::new();
    let mut current_bytesize = 0usize;
    // Like the C++ `previousSentenceId`, this is NOT reset between batches:
    // mark IDs are global across the whole synthesis.
    let mut previous_sentence_id = 0usize;

    for (bi, result) in batch_results.iter().enumerate() {
        for (s, mark) in result.marks.iter().enumerate() {
            if mark.id % 2 == 0 {
                // End-of-sentence mark: remap to the sentence number.
                let sentence_id = mark.id / 2;
                let end_pos = current_bytesize + mark.pos;
                sentences.push(SentenceMark {
                    id: sentence_id,
                    pos: end_pos,
                });
            }
            previous_sentence_id += 1;
            if previous_sentence_id != mark.id {
                warnings.push(format!(
                    "{}|{}/{} !!! Phrases manquantes {}:{}",
                    bi + 1,
                    s + 1,
                    result.marks.len(),
                    txt_path,
                    previous_sentence_id
                ));
                previous_sentence_id = mark.id;
            }
        }
        current_bytesize += result.audio.len();
    }

    (sentences, warnings)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trim_matches_c_isspace() {
        assert_eq!(trim_copy("  hello \r\n"), "hello");
        assert_eq!(trim_copy("\t\x0b\x0c\r\n mixed "), "mixed");
        assert_eq!(trim_copy("   "), "");
        // NB: \x0b (vertical tab) is space for C isspace, unlike Rust's
        // is_ascii_whitespace.
        assert_eq!(trim_copy("\x0ba\x0b"), "a");
        // Inner spaces are preserved.
        assert_eq!(trim_copy(" a b "), "a b");
    }

    #[test]
    fn single_batch_under_caps() {
        let batches = split_into_batches("a\nb\nc", "\n", BATCH_MAX_SENTENCES, BATCH_MAX_CHAR_SIZE);
        assert_eq!(batches, vec![vec!["a".to_string(), "b".to_string(), "c".to_string()]]);
    }

    #[test]
    fn trailing_separator_produces_empty_tail_sentence() {
        let batches = split_into_batches("a\nb\n", "\n", BATCH_MAX_SENTENCES, BATCH_MAX_CHAR_SIZE);
        assert_eq!(batches, vec![vec!["a".to_string(), "b".to_string(), String::new()]]);
    }

    #[test]
    fn empty_text_yields_one_empty_sentence() {
        let batches = split_into_batches("", "\n", BATCH_MAX_SENTENCES, BATCH_MAX_CHAR_SIZE);
        assert_eq!(batches, vec![vec![String::new()]]);
    }

    #[test]
    fn sentence_cap_splits_batches() {
        let text = "1\n2\n3\n4\n5";
        // C++ quirk faithfully ported: the split condition is
        // `(counter + 1) == max_sentences`, checked BEFORE pushing, so the
        // effective batch size is max_sentences - 1 (with the production
        // constant 4096, batches hold at most 4095 sentences).
        let batches = split_into_batches(text, "\n", 3, BATCH_MAX_CHAR_SIZE);
        assert_eq!(
            batches,
            vec![
                vec!["1".to_string(), "2".to_string()],
                vec!["3".to_string(), "4".to_string()],
                vec!["5".to_string()],
            ]
        );
    }

    #[test]
    fn char_cap_splits_batches() {
        let text = "aaaa\nbb\ncc";
        let batches = split_into_batches(text, "\n", BATCH_MAX_SENTENCES, 5);
        // "aaaa" (4) then "bb" would reach 6 > 5 → new batch before pushing "bb".
        assert_eq!(
            batches,
            vec![
                vec!["aaaa".to_string()],
                vec!["bb".to_string(), "cc".to_string()],
            ]
        );
    }

    #[test]
    fn voice_change_forces_new_batch() {
        let text = "normal sentence\n\\vce=speaker=Manon\\ another";
        let batches = split_into_batches(text, "\n", BATCH_MAX_SENTENCES, BATCH_MAX_CHAR_SIZE);
        assert_eq!(
            batches,
            vec![
                vec!["normal sentence".to_string()],
                vec!["\\vce=speaker=Manon\\ another".to_string()],
            ]
        );
    }

    #[test]
    fn first_sentence_of_batch_never_triggers_voice_split() {
        // The very first sentence starting with \vce=speaker stays in the
        // initial batch (isFirstSentence check).
        let text = "\\vce=speaker=Manon\\ first";
        let batches = split_into_batches(text, "\n", BATCH_MAX_SENTENCES, BATCH_MAX_CHAR_SIZE);
        assert_eq!(batches, vec![vec!["\\vce=speaker=Manon\\ first".to_string()]]);
    }

    #[test]
    fn marked_text_uses_odd_start_even_end() {
        let mut offset = 0usize;
        let text = build_marked_text(&["Bonjour".to_string(), "le monde !".to_string()], &mut offset);
        assert_eq!(offset, 4);
        assert_eq!(
            text,
            concat!(
                "\\mrk=1\\ Bonjour. \\mrk=2\\ \n",
                "\\mrk=3\\ le monde ! \\mrk=4\\ \n",
            )
        );
    }

    #[test]
    fn marked_text_offset_is_global_across_batches() {
        let mut offset = 0usize;
        let _ = build_marked_text(&["a".to_string()], &mut offset);
        let second = build_marked_text(&["b".to_string()], &mut offset);
        assert!(second.starts_with("\\mrk=3\\ b. \\mrk=4\\"));
    }

    #[test]
    fn marked_text_adds_point_only_when_missing() {
        let mut offset = 0usize;
        let text = build_marked_text(
            &["ends.".to_string(), "ends!".to_string(), "ends?".to_string(), "  ".to_string()],
            &mut offset,
        );
        assert!(text.contains("\\mrk=1\\ ends. \\mrk=2\\"));
        assert!(text.contains("\\mrk=3\\ ends! \\mrk=4\\"));
        assert!(text.contains("\\mrk=5\\ ends? \\mrk=6\\"));
        // Empty sentence: no added point.
        assert!(text.contains("\\mrk=7\\  \\mrk=8\\"));
    }

    #[test]
    fn merge_keeps_even_marks_with_global_positions() {
        let batch1 = BatchResult {
            audio: vec![0u8; 100],
            marks: vec![
                SentenceMark { id: 1, pos: 10 },
                SentenceMark { id: 2, pos: 50 }, // sentence 1 ends at 50
                SentenceMark { id: 3, pos: 60 },
                SentenceMark { id: 4, pos: 90 }, // sentence 2 ends at 90
            ],
        };
        let batch2 = BatchResult {
            audio: vec![0u8; 100],
            marks: vec![
                SentenceMark { id: 5, pos: 10 },
                SentenceMark { id: 6, pos: 70 }, // sentence 3 ends at 100+70
            ],
        };
        let (sentences, warnings) = merge_batch_results(&[batch1, batch2], "out.txt");
        assert_eq!(warnings.len(), 0);
        assert_eq!(
            sentences,
            vec![
                SentenceMark { id: 1, pos: 50 },
                SentenceMark { id: 2, pos: 90 },
                SentenceMark { id: 3, pos: 170 },
            ]
        );
    }

    #[test]
    fn merge_reports_missing_marks() {
        let batch = BatchResult {
            audio: vec![0u8; 10],
            marks: vec![
                SentenceMark { id: 1, pos: 1 },
                // ids 2,3 missing → warning, then realign
                SentenceMark { id: 4, pos: 8 },
            ],
        };
        let (sentences, warnings) = merge_batch_results(&[batch], "out.txt");
        assert_eq!(sentences, vec![SentenceMark { id: 2, pos: 8 }]);
        assert_eq!(warnings.len(), 1);
        assert!(warnings[0].contains("Phrases manquantes out.txt:2"));
    }
}
