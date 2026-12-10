//! Sentence cleaning before sending text to ElevenLabs.
//!
//! Characters known to trigger TTS hallucinations (such as `*`) are stripped,
//! and internal newlines/whitespace runs are collapsed to single spaces so
//! `\n` remains an unambiguous sentence delimiter.

/// Characters stripped from sentence text before synthesis because they can
/// trigger hallucinations in ElevenLabs models.
pub const STRIPPED_CHARS: &[char] = &['*'];

/// Clean a single sentence for ElevenLabs synthesis.
///
/// * Strips every character in [`STRIPPED_CHARS`] (e.g. `*`);
/// * Collapses all whitespace runs (including `\r`, `\n`, `\t`) into single
///   spaces and trims leading/trailing whitespace.
///
/// May return an empty string if the input contained only stripped characters
/// or whitespace; callers preserve the sentence slot with a zero-duration mark.
pub fn sanitize_sentence(input: &str) -> String {
    let filtered: String = input
        .chars()
        .filter(|ch| !STRIPPED_CHARS.contains(ch))
        .collect();
    filtered.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_asterisks_and_collapses_whitespace() {
        assert_eq!(sanitize_sentence("  *Bonjour*   le\tmonde ! "), "Bonjour le monde !");
        assert_eq!(sanitize_sentence("ligne 1\nligne 2\r\nligne 3"), "ligne 1 ligne 2 ligne 3");
    }

    #[test]
    fn returns_empty_when_only_stripped_chars_or_whitespace() {
        assert_eq!(sanitize_sentence("***"), "");
        assert_eq!(sanitize_sentence("  *  *  "), "");
        assert_eq!(sanitize_sentence(""), "");
    }

    #[test]
    fn preserves_french_accents_and_punctuation() {
        assert_eq!(
            sanitize_sentence("L’été « arrive » — déjà ?"),
            "L’été « arrive » — déjà ?"
        );
    }
}
