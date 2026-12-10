//! Sentence input parsing.
//!
//! Two input formats are accepted for the sentence file:
//!
//! * plain UTF-8 text, one sentence per line (the historical format);
//! * a JSON object mapping sentence ids to the text to synthesize:
//!
//!   ```json
//!   { "id_legals_avh_1": "Phrase une.", "id_legals_avh_2": "Phrase deux." }
//!   ```
//!
//!   The ids are carried through to the `endings` array of the output JSON
//!   (see [`crate::json::audio_files_to_json_with_ids`]) so the synthesized
//!   audio can be resynchronized with the source content. The key order of
//!   the object is the synthesis order; ids must be unique.
//!
//! A file is treated as JSON when its first non-whitespace character is `{`.
//! Anything that then fails to parse as an object of string values is an
//! error rather than a silent fallback (the file clearly intended to be
//! JSON).

use serde_json::Value;

/// Parsed sentence input.
///
/// `content` holds the sentences joined by `'\n'` — ready for
/// [`crate::synthesize`] with the usual separator. `ids` holds, in synthesis
/// order, the sentence id of each line — empty when the input was plain text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SentenceInput {
    pub content: String,
    pub ids: Vec<String>,
}

/// Parse the sentence file content.
///
/// * plain text → returned as-is with no ids;
/// * JSON object → `(ids, sentences)` in file key order, sentences joined by
///   `'\n'`.
///
/// Errors (as human-readable messages, French like the CLI) when the content
/// looks like JSON but is not a valid object of unique ids mapped to
/// single-line string values.
pub fn parse_sentence_input(content: &str) -> Result<SentenceInput, String> {
    if !content.trim_start().starts_with('{') {
        return Ok(SentenceInput {
            content: content.to_string(),
            ids: Vec::new(),
        });
    }

    let value: Value =
        serde_json::from_str(content).map_err(|err| format!("fichier JSON invalide : {}", err))?;
    let map = value
        .as_object()
        .ok_or_else(|| "le JSON doit être un objet { \"id\": \"phrase\", ... }".to_string())?;

    let mut ids: Vec<String> = Vec::with_capacity(map.len());
    let mut sentences: Vec<String> = Vec::with_capacity(map.len());
    for (id, sentence) in map {
        let text = sentence
            .as_str()
            .ok_or_else(|| format!("la valeur de \"{}\" doit être une chaîne de caractères", id))?;
        // Note : possibilité sinon ici de remplacé les sauts de ligne par des espaces
        if text.contains('\n') {
            return Err(format!(
                "la phrase \"{}\" ne doit pas contenir de saut de ligne",
                id
            ));
        }
        ids.push(id.clone());
        sentences.push(text.to_string());
    }

    let mut seen = std::collections::HashSet::new();
    for id in &ids {
        if !seen.insert(id) {
            return Err(format!("identifiant de phrase dupliqué : \"{}\"", id));
        }
    }

    Ok(SentenceInput {
        content: sentences.join("\n"),
        ids,
    })
}

/// Build the synthesis jobs of an input file: one `(output base name,
/// sentences)` pair per MP3+JSON output.
///
/// * content starting with `<` → DTBook XML (see [`crate::dtbook`]): one job
///   per lot, lot `XXX` (1-based) named `<base>_XXX`;
/// * otherwise → plain text (one sentence per line) or JSON object
///   `{ "id": "sentence", ... }`: a single job named `<base>`.
///
/// Errors are the ones of [`parse_sentence_input`] / [`crate::dtbook::parse_dtbook_lots`].
pub fn build_synthesis_jobs(
    base_name: &str,
    content: &str,
) -> Result<Vec<(String, SentenceInput)>, String> {
    if crate::dtbook::looks_like_xml(content) {
        let lots = crate::dtbook::parse_dtbook_lots(content)?;
        Ok(lots
            .into_iter()
            .enumerate()
            .map(|(index, lot)| (crate::dtbook::lot_output_stem(base_name, index + 1), lot))
            .collect())
    } else {
        Ok(vec![(
            base_name.to_string(),
            parse_sentence_input(content)?,
        )])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_text_passes_through_without_ids() {
        let input = parse_sentence_input("phrase une\nphrase deux\n").unwrap();
        assert_eq!(input.content, "phrase une\nphrase deux\n");
        assert!(input.ids.is_empty());
    }

    #[test]
    fn empty_input_is_plain_text() {
        let input = parse_sentence_input("").unwrap();
        assert_eq!(input.content, "");
        assert!(input.ids.is_empty());
    }

    #[test]
    fn json_object_is_parsed_in_file_order() {
        let content = concat!(
            "{\n",
            "  \"id_b\": \"Deuxième phrase\",\n",
            "  \"id_a\": \"Première phrase\",\n",
            "  \"id_c\": \"Troisième\"\n",
            "}"
        );
        let input = parse_sentence_input(content).unwrap();
        assert_eq!(input.content, "Deuxième phrase\nPremière phrase\nTroisième");
        assert_eq!(input.ids, vec!["id_b", "id_a", "id_c"]);
    }

    #[test]
    fn json_values_keep_their_escapes_resolved() {
        let input = parse_sentence_input("{\"id_1\": \"L\\u2019apostrophe et l\\u2019autre\"}").unwrap();
        assert_eq!(input.content, "L\u{2019}apostrophe et l\u{2019}autre");
        assert_eq!(input.ids, vec!["id_1"]);
    }

    #[test]
    fn empty_json_object_gives_no_sentences() {
        let input = parse_sentence_input("{}").unwrap();
        assert_eq!(input.content, "");
        assert!(input.ids.is_empty());
    }

    #[test]
    fn invalid_json_is_an_error() {
        let err = parse_sentence_input("{ pas du json }").unwrap_err();
        assert!(err.contains("fichier JSON invalide"), "{}", err);
    }

    #[test]
    fn json_array_is_not_detected_as_json() {
        // Starts with '[' → not detected as JSON, treated as plain text.
        let input = parse_sentence_input("[\"phrase\"]").unwrap();
        assert_eq!(input.content, "[\"phrase\"]");
        assert!(input.ids.is_empty());
    }

    #[test]
    fn json_scalar_top_level_is_an_error() {
        let err = parse_sentence_input("{\"id\": 42}").unwrap_err();
        assert!(err.contains("la valeur de \"id\" doit être une chaîne"), "{}", err);
    }

    #[test]
    fn duplicate_json_keys_collapse_to_one_id() {
        // serde_json itself collapses duplicate keys (last value wins, first
        // position kept), so the parsed ids are always unique.
        let input = parse_sentence_input("{\"id_1\": \"a\", \"id_2\": \"b\", \"id_1\": \"c\"}").unwrap();
        assert_eq!(input.ids, vec!["id_1", "id_2"]);
        assert_eq!(input.content, "c\nb");
    }

    #[test]
    fn newline_inside_a_sentence_is_an_error() {
        let err = parse_sentence_input("{\"id_1\": \"ligne une\\nligne deux\"}").unwrap_err();
        assert!(err.contains("saut de ligne"), "{}", err);
    }

    #[test]
    fn text_containing_brace_but_not_json_stays_plain_text() {
        // Not starting with '{' → plain text even though it contains braces.
        let input = parse_sentence_input("phrase avec { des accolades } dedans").unwrap();
        assert_eq!(input.content, "phrase avec { des accolades } dedans");
        assert!(input.ids.is_empty());
    }

    #[test]
    fn plain_text_builds_a_single_job_named_after_the_file() {
        let jobs = build_synthesis_jobs("phrases", "un\ndeux\n").unwrap();
        assert_eq!(jobs.len(), 1);
        assert_eq!(jobs[0].0, "phrases");
        assert_eq!(jobs[0].1.content, "un\ndeux\n");
        assert!(jobs[0].1.ids.is_empty());
    }

    #[test]
    fn json_builds_a_single_job_named_after_the_file() {
        let jobs = build_synthesis_jobs("phrases", "{\"a\": \"un\", \"b\": \"deux\"}").unwrap();
        assert_eq!(jobs.len(), 1);
        assert_eq!(jobs[0].0, "phrases");
        assert_eq!(jobs[0].1.ids, vec!["a", "b"]);
    }

    #[test]
    fn dtbook_builds_one_job_per_lot_with_padded_numbers() {
        let xml = concat!(
            "<dtbook>",
            r#"<sent id="pre">avant</sent>"#,
            "<h1>titre</h1>",
            r#"<sent id="a">un</sent><sent id="b">deux</sent>"#,
            "<h2>sous-titre</h2>",
            r#"<sent id="c">trois</sent>"#,
            "</dtbook>"
        );
        let jobs = build_synthesis_jobs("livre", xml).unwrap();
        let names: Vec<&str> = jobs.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(names, vec!["livre_001", "livre_002", "livre_003"]);
        assert_eq!(jobs[0].1.ids, vec!["pre"]);
        assert_eq!(jobs[1].1.ids, vec!["a", "b"]);
        assert_eq!(jobs[1].1.content, "un\ndeux");
        assert_eq!(jobs[2].1.ids, vec!["c"]);
    }

    #[test]
    fn dtbook_errors_are_propagated() {
        let err = build_synthesis_jobs("livre", "<dtbook><h1/>sans sent</dtbook>").unwrap_err();
        assert!(err.contains("aucun élément <sent>"), "{}", err);
        let err = build_synthesis_jobs("livre", "<dtbook>mal formé").unwrap_err();
        assert!(err.contains("XML invalide"), "{}", err);
    }
}
