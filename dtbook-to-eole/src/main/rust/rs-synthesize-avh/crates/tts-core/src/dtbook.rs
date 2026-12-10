//! DTBook XML input — splitting the sentences into synthesis lots.
//!
//! A DTBook (DAISY) XML file is accepted as a third sentence input format,
//! alongside plain text and the JSON object of [`crate::input`]. The
//! sentences to synthesize are the `<sent>` elements carrying an `id`
//! attribute; those ids are reused in the `endings` array of each output
//! JSON (see [`crate::json::audio_files_to_json_with_ids`]).
//!
//! Before synthesis, the sentences are split into lots, in document order:
//!
//! * lot 1 contains every `<sent>` located *before* the first heading — a
//!   heading being an `h1`, `h2`, `h3`, `h4`, `h5` or `h6` element;
//! * each following lot contains the `<sent>` elements of one heading
//!   section: from an `h1`…`h6` element (any level) up to the next `h1`…`h6`
//!   element.
//!
//! Lot 1 always exists, even when the document starts with a heading (it is
//! then empty). Each lot is synthesized independently and produces
//! `<nom>_<XXX>.mp3` and `<nom>_<XXX>.json`, where `<nom>` is the input file
//! stem and `<XXX>` the 1-based lot number zero-padded to 3 digits — see
//! [`lot_output_stem`].
//!
//! Tag and attribute matching uses local names, so namespace prefixes
//! (`<dtbook:sent>`) are accepted. The text of a `<sent>` is the
//! concatenation of all its descendant text nodes, with whitespace runs
//! collapsed to a single space — the synthesizer splits sentences on `'\n'`,
//! so newlines from the XML formatting must not survive extraction.

use std::collections::HashSet;

use crate::input::SentenceInput;

/// Heading elements (any level) that each start a new lot.
pub const DTBOOK_HEADING_TAGS: [&str; 6] = ["h1", "h2", "h3", "h4", "h5", "h6"];

/// Tag of the sentence elements.
pub const DTBOOK_SENT_TAG: &str = "sent";

/// Tag of the document title element (lot 1 heading target).
pub const DTBOOK_DOCTITLE_TAG: &str = "doctitle";

/// Default heading target id used for lot 1 when `<doctitle>` has no `id`.
pub const DTBOOK_DEFAULT_DOCTITLE_ID: &str = "doctitle";

/// Tag of page-number anchor elements.
pub const DTBOOK_PAGENUM_TAG: &str = "pagenum";

/// Local name of the attribute carrying element ids.
pub const DTBOOK_ID_ATTR: &str = "id";

/// Descendant element tags whose entire subtrees are ignored when extracting
/// heading / doctitle text for SMIL titles and filenames.
pub const DTBOOK_TITLE_IGNORED_TAGS: [&str; 4] = ["pagenum", "noteref", "annoref", "prodnote"];

/// Maximum length (in Unicode scalar values) of the cleaned title slug in
/// `{XXX}-{title_text_cleaned}` SMIL / MP3 filenames.
pub const MAX_TITLE_SLUG_CHARS: usize = 52;

/// Page-number kind from the DTBook `<pagenum page="…">` attribute.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageKind {
    Front,
    Normal,
    Special,
}

impl PageKind {
    /// CSS class used on `<span class="…">` in DAISY 2.02 `ncc.html`.
    pub fn ncc_class(self) -> &'static str {
        match self {
            PageKind::Front => "page-front",
            PageKind::Normal => "page-normal",
            PageKind::Special => "page-special",
        }
    }
}

/// Kind of heading opening a DTBook lot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LotHeadingKind {
    /// Lot 1 document title (`<doctitle>`), emitted as `<h1 class="title">` in `ncc.html`.
    DocTitle,
    /// Lot 2+ section heading (`h1`…`h6`, stored as `1..=6`).
    Heading(u8),
}

/// An element occurring in document order inside a DTBook lot, used to build
/// SMIL synchronization entries and `ncc.html` navigation items alongside the
/// synthesized audio.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DtbookLotItem {
    /// A `<sent id="…">` element; `sentence_index` is its 0-based index in
    /// the lot's [`SentenceInput`].
    Sentence { id: String, sentence_index: usize },
    /// A `<pagenum id="…">` element occurring at this point in the lot.
    PageNum {
        id: String,
        text: String,
        kind: PageKind,
    },
}

/// A DTBook synthesis lot with the structural metadata needed for SMIL and
/// `ncc.html` output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DtbookLot {
    /// Sentences to synthesize (joined by `'\n'`) and their `<sent>` ids.
    pub input: SentenceInput,
    /// Target id for the lot's heading `<par id="par_{id}">`.
    ///
    /// * Lot 1: the `id` attribute of `<doctitle>` if present and non-empty,
    ///   otherwise `"doctitle"` ([`DTBOOK_DEFAULT_DOCTITLE_ID`]).
    /// * Lot 2+: the `id` attribute of the `h1`…`h6` element that opened the
    ///   lot, or `None` if that heading has no `id` attribute.
    pub heading_id: Option<String>,
    /// Whether this lot is opened by `<doctitle>` (lot 1) or `h1`…`h6` (lot 2+).
    pub heading_kind: LotHeadingKind,
    /// Normalized display title of the lot's heading/doctitle element (with
    /// `pagenum`, `noteref`, `annoref`, and `prodnote` subtrees ignored).
    pub title_text: String,
    /// Sentences and `<pagenum>` anchors of this lot in document order.
    pub items: Vec<DtbookLotItem>,
}

/// Document-level DTBook metadata used for `master.smil` and `ncc.html`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DtbookMetadata {
    /// Complete language tag including any subtag (e.g. `"fr-FR"`), taken from
    /// `<dtbook xml:lang="…">` or falling back to the first `dc:Language` meta.
    pub lang: Option<String>,
    /// All `<meta name="dc:*" content="…" />` tags from `<head>` in document
    /// order, with `name` converted to ASCII lowercase.
    pub dc_metas: Vec<(String, String)>,
    /// Maximum heading depth (`1..=6`) present in the document (minimum `1`).
    pub max_heading_depth: u8,
    /// Number of `<prodnote>` elements in the document.
    pub prodnotes_count: usize,
    /// Number of `<sidebar>` elements in the document.
    pub sidebars_count: usize,
    /// Number of `<note>` elements with a `class` attribute containing `"Footnote"`.
    pub footnotes_count: usize,
    /// Number of `<note>` elements with a `class` attribute containing `"Endnote"`.
    pub endnotes_count: usize,
}

/// Parsed DTBook document containing document-level metadata and synthesis lots.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DtbookDocument {
    pub metadata: DtbookMetadata,
    pub lots: Vec<DtbookLot>,
}

/// Detect XML content: the first non-whitespace character is `<` — the same
/// sniffing style as the JSON `{` detection in [`crate::input`].
pub fn looks_like_xml(content: &str) -> bool {
    content.trim_start().starts_with('<')
}

/// Base name of the output files of lot `lot_number` (1-based) for an input
/// file stem `base`: `<base>_<XXX>` with `<XXX>` zero-padded to 3 digits
/// (lot 1 of `livre` → `livre_001`, lot 12 → `livre_012`).
pub fn lot_output_stem(base: &str, lot_number: usize) -> String {
    format!("{}_{:03}", base, lot_number)
}

/// Clean a lot's `title_text` into a filename-safe slug (`title_text_cleaned`):
///
/// 1. Keep Unicode alphanumeric characters (including accented letters such as
///    `é`, `è`, `É`), `'-'`, and `'_'`; convert every other character to `'_'`.
/// 2. Collapse consecutive `'_'` runs into a single `'_'`.
/// 3. Trim leading and trailing `'_'`.
/// 4. Truncate to at most [`MAX_TITLE_SLUG_CHARS`] (52) Unicode characters and
///    trim any trailing `'_'` left by truncation.
pub fn clean_title_for_filename(title: &str) -> String {
    let mut collapsed = String::with_capacity(title.len());
    let mut prev_underscore = false;
    for ch in title.chars() {
        if ch.is_alphanumeric() || ch == '-' {
            collapsed.push(ch);
            prev_underscore = false;
        } else if !prev_underscore {
            collapsed.push('_');
            prev_underscore = true;
        }
    }
    let trimmed = collapsed.trim_matches('_');
    let truncated: String = trimmed.chars().take(MAX_TITLE_SLUG_CHARS).collect();
    truncated.trim_end_matches('_').to_string()
}

/// Base name of the SMIL/MP3 output files for lot `lot_number` (1-based) in
/// `--smil` mode: `{XXX}-{title_text_cleaned}`, or `{XXX}` if the cleaned title
/// is empty.
pub fn smil_lot_output_stem(lot_number: usize, title_text: &str) -> String {
    let cleaned = clean_title_for_filename(title_text);
    if cleaned.is_empty() {
        format!("{:03}", lot_number)
    } else {
        format!("{:03}-{}", lot_number, cleaned)
    }
}

/// Collapse every whitespace run (spaces, tabs, newlines, …) to a single
/// space and trim the result.
fn normalize_text(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Full text of an element: all its descendant text nodes concatenated, then
/// whitespace-normalized. (`Node::text()` also reports an element's first
/// text child, so only `is_text()` nodes are collected, exactly once each.)
fn element_text(node: roxmltree::Node) -> String {
    let mut text = String::new();
    for descendant in node.descendants() {
        if descendant.is_text() {
            text.push_str(descendant.text().unwrap_or(""));
        }
    }
    normalize_text(&text)
}

/// Extract display title text from a `<doctitle>` or `<h1>`…`<h6>` element:
///
/// * ignore entire subtrees of `<pagenum>`, `<noteref>`, `<annoref>`, and
///   `<prodnote>`;
/// * unwrap all other descendant elements, concatenating their text nodes;
/// * collapse whitespace runs to a single space and trim.
fn extract_heading_title_text(node: roxmltree::Node) -> String {
    fn collect(node: roxmltree::Node, out: &mut String) {
        for child in node.children() {
            if child.is_text() {
                out.push_str(child.text().unwrap_or(""));
            } else if child.is_element()
                && !DTBOOK_TITLE_IGNORED_TAGS.contains(&child.tag_name().name())
            {
                collect(child, out);
            }
        }
    }
    let mut raw = String::new();
    collect(node, &mut raw);
    normalize_text(&raw)
}

/// Map a heading tag name (`"h1"`…`"h6"`) to its 1-based depth (`1..=6`).
fn heading_level(tag: &str) -> Option<u8> {
    match tag {
        "h1" => Some(1),
        "h2" => Some(2),
        "h3" => Some(3),
        "h4" => Some(4),
        "h5" => Some(5),
        "h6" => Some(6),
        _ => None,
    }
}

/// Determine the [`PageKind`] of a `<pagenum>` element from its `page`
/// attribute (case-insensitive, defaulting to [`PageKind::Normal`]).
fn pagenum_kind(node: roxmltree::Node) -> PageKind {
    let page_attr = node
        .attributes()
        .find(|attr| attr.name() == "page")
        .map(|attr| attr.value().trim().to_ascii_lowercase());
    match page_attr.as_deref() {
        Some("front") => PageKind::Front,
        Some("special") => PageKind::Special,
        _ => PageKind::Normal,
    }
}

/// Non-empty `id` attribute of an element (matched by local name).
fn non_empty_id(node: roxmltree::Node) -> Option<String> {
    node.attributes()
        .find(|attr| attr.name() == DTBOOK_ID_ATTR)
        .map(|attr| attr.value())
        .filter(|v| !v.is_empty())
        .map(str::to_string)
}

/// Collect any `<pagenum id="…">` descendants inside a `<sent>` in document
/// order so they can be emitted immediately before that sentence's `<par>`.
fn collect_descendant_pagenums(node: roxmltree::Node, items: &mut Vec<DtbookLotItem>) {
    for descendant in node.descendants().skip(1) {
        if descendant.is_element() && descendant.tag_name().name() == DTBOOK_PAGENUM_TAG {
            if let Some(id) = non_empty_id(descendant) {
                items.push(DtbookLotItem::PageNum {
                    id,
                    text: element_text(descendant),
                    kind: pagenum_kind(descendant),
                });
            }
        }
    }
}

/// Extract document-level metadata (language, `dc:*` head metas, maximum
/// heading depth, and note/sidebar/prodnote counts) across the whole DTBook.
fn extract_document_metadata(doc: &roxmltree::Document) -> DtbookMetadata {
    let root_elem = doc.root_element();
    let root_lang = root_elem
        .attributes()
        .find(|attr| attr.name() == "lang")
        .map(|attr| attr.value().trim())
        .filter(|v| !v.is_empty())
        .map(str::to_string);

    let mut dc_metas: Vec<(String, String)> = Vec::new();
    for head in root_elem
        .children()
        .filter(|n| n.is_element() && n.tag_name().name() == "head")
    {
        for meta in head
            .children()
            .filter(|n| n.is_element() && n.tag_name().name() == "meta")
        {
            let name = meta
                .attributes()
                .find(|attr| attr.name() == "name")
                .map(|attr| attr.value());
            let content = meta
                .attributes()
                .find(|attr| attr.name() == "content")
                .map(|attr| attr.value());
            if let (Some(name), Some(content)) = (name, content) {
                let lower = name.to_ascii_lowercase();
                if lower.starts_with("dc:") {
                    dc_metas.push((lower, content.to_string()));
                }
            }
        }
    }

    let lang = root_lang.or_else(|| {
        dc_metas
            .iter()
            .find(|(k, v)| k == "dc:language" && !v.trim().is_empty())
            .map(|(_, v)| v.trim().to_string())
    });

    let mut max_heading_depth: u8 = 1;
    let mut prodnotes_count = 0usize;
    let mut sidebars_count = 0usize;
    let mut footnotes_count = 0usize;
    let mut endnotes_count = 0usize;

    for node in doc.descendants() {
        if !node.is_element() {
            continue;
        }
        let tag = node.tag_name().name();
        if let Some(level) = heading_level(tag) {
            max_heading_depth = max_heading_depth.max(level);
        } else if tag == "prodnote" {
            prodnotes_count += 1;
        } else if tag == "sidebar" {
            sidebars_count += 1;
        } else if tag == "note" {
            if let Some(class) = node
                .attributes()
                .find(|attr| attr.name() == "class")
                .map(|attr| attr.value())
            {
                if class.contains("Footnote") {
                    footnotes_count += 1;
                }
                if class.contains("Endnote") {
                    endnotes_count += 1;
                }
            }
        }
    }

    DtbookMetadata {
        lang,
        dc_metas,
        max_heading_depth,
        prodnotes_count,
        sidebars_count,
        footnotes_count,
        endnotes_count,
    }
}

/// One lot under construction.
struct LotBuilder {
    heading_id: Option<String>,
    heading_kind: LotHeadingKind,
    title_text: String,
    sentences: Vec<(String, String)>,
    items: Vec<DtbookLotItem>,
}

/// Recursive document-order walk: headings open a new lot, `<sent id="…">`
/// elements append a sentence to the current lot (their subtree is consumed
/// as sentence text, not walked again, after extracting any nested
/// `<pagenum id="…">`), `<pagenum id="…">` elements record page anchors,
/// `<doctitle>` in lot 1 overrides the default `"doctitle"` heading target
/// when it carries an `id` and supplies lot 1's title text, and everything
/// else is transparent.
fn walk_element(
    node: roxmltree::Node,
    lots: &mut Vec<LotBuilder>,
    seen_ids: &mut HashSet<String>,
    total_sentences: &mut usize,
    doctitle_seen: &mut bool,
) -> Result<(), String> {
    for child in node.children() {
        if !child.is_element() {
            continue;
        }
        let tag = child.tag_name().name();
        if let Some(level) = heading_level(tag) {
            lots.push(LotBuilder {
                heading_id: non_empty_id(child),
                heading_kind: LotHeadingKind::Heading(level),
                title_text: extract_heading_title_text(child),
                sentences: Vec::new(),
                items: Vec::new(),
            });
            walk_element(child, lots, seen_ids, total_sentences, doctitle_seen)?;
        } else if tag == DTBOOK_SENT_TAG {
            match child.attributes().find(|attr| attr.name() == DTBOOK_ID_ATTR) {
                Some(attr) => {
                    let id = attr.value().to_string();
                    if !seen_ids.insert(id.clone()) {
                        return Err(format!("identifiant de phrase dupliqué : \"{}\"", id));
                    }
                    *total_sentences += 1;
                    let text = element_text(child);
                    let lot = lots.last_mut().unwrap();
                    collect_descendant_pagenums(child, &mut lot.items);
                    let sentence_index = lot.sentences.len();
                    lot.sentences.push((id.clone(), text));
                    lot.items.push(DtbookLotItem::Sentence { id, sentence_index });
                }
                // A <sent> without id is not a sentence to synthesize; its
                // children are still walked (transparent container).
                None => walk_element(child, lots, seen_ids, total_sentences, doctitle_seen)?,
            }
        } else if tag == DTBOOK_PAGENUM_TAG {
            if let Some(id) = non_empty_id(child) {
                lots.last_mut()
                    .unwrap()
                    .items
                    .push(DtbookLotItem::PageNum {
                        id,
                        text: element_text(child),
                        kind: pagenum_kind(child),
                    });
            }
            walk_element(child, lots, seen_ids, total_sentences, doctitle_seen)?;
        } else {
            if tag == DTBOOK_DOCTITLE_TAG && lots.len() == 1 && !*doctitle_seen {
                *doctitle_seen = true;
                if let Some(id) = non_empty_id(child) {
                    lots[0].heading_id = Some(id);
                }
                lots[0].title_text = extract_heading_title_text(child);
            }
            walk_element(child, lots, seen_ids, total_sentences, doctitle_seen)?;
        }
    }
    Ok(())
}

/// Parse DTBook XML content into document-level metadata plus synthesis lots.
///
/// The DOCTYPE declaration typical of DTBook files is accepted (`allow_dtd`);
/// it is never fetched from the network.
///
/// Errors (human-readable French messages, like the CLI) when the content
/// is not valid XML, contains no `<sent id="…">` at all, or has duplicate
/// sentence ids.
pub fn parse_dtbook_document(content: &str) -> Result<DtbookDocument, String> {
    // Real DTBook files start with `<!DOCTYPE dtbook PUBLIC …>`; roxmltree
    // rejects DTDs unless explicitly allowed (external DTDs are not fetched).
    let options = roxmltree::ParsingOptions {
        allow_dtd: true,
        ..Default::default()
    };
    let doc = roxmltree::Document::parse_with_options(content, options)
        .map_err(|err| format!("fichier DTBook XML invalide : {}", err))?;

    let metadata = extract_document_metadata(&doc);

    let mut lots: Vec<LotBuilder> = vec![LotBuilder {
        heading_id: Some(DTBOOK_DEFAULT_DOCTITLE_ID.to_string()),
        heading_kind: LotHeadingKind::DocTitle,
        title_text: String::new(),
        sentences: Vec::new(),
        items: Vec::new(),
    }];
    let mut seen_ids: HashSet<String> = HashSet::new();
    let mut total_sentences = 0usize;
    let mut doctitle_seen = false;
    walk_element(
        doc.root(),
        &mut lots,
        &mut seen_ids,
        &mut total_sentences,
        &mut doctitle_seen,
    )?;

    if total_sentences == 0 {
        return Err(
            "aucun élément <sent> avec un attribut \"id\" trouvé dans le fichier DTBook"
                .to_string(),
        );
    }

    // Fallback for lot 1 title when <doctitle> was absent or empty.
    if lots[0].title_text.is_empty() {
        if let Some((_, dc_title)) = metadata
            .dc_metas
            .iter()
            .find(|(k, v)| k == "dc:title" && !v.trim().is_empty())
        {
            lots[0].title_text = normalize_text(dc_title);
        }
    }

    let lots = lots
        .into_iter()
        .map(|lot| DtbookLot {
            input: SentenceInput {
                content: lot
                    .sentences
                    .iter()
                    .map(|(_, text)| text.as_str())
                    .collect::<Vec<_>>()
                    .join("\n"),
                ids: lot.sentences.iter().map(|(id, _)| id.clone()).collect(),
            },
            heading_id: lot.heading_id,
            heading_kind: lot.heading_kind,
            title_text: lot.title_text,
            items: lot.items,
        })
        .collect();

    Ok(DtbookDocument { metadata, lots })
}

/// Parse DTBook XML content into synthesis lots along with the structural
/// metadata (heading/doctitle id, title text, and `<pagenum>` positions) needed
/// to generate SMIL 1.0 synchronization files.
pub fn parse_dtbook_lots_detailed(content: &str) -> Result<Vec<DtbookLot>, String> {
    Ok(parse_dtbook_document(content)?.lots)
}

/// Parse DTBook XML content into synthesis lots.
///
/// Returns one [`SentenceInput`] per lot, in document order (lot 1 first):
/// `content` holds the lot's sentences joined by `'\n'` — ready for
/// [`crate::synthesize`] — and `ids` the matching `<sent id="…">` values.
///
/// Errors (human-readable French messages, like the CLI) when the content
/// is not valid XML, contains no `<sent id="…">` at all, or has duplicate
/// sentence ids.
pub fn parse_dtbook_lots(content: &str) -> Result<Vec<SentenceInput>, String> {
    Ok(parse_dtbook_lots_detailed(content)?
        .into_iter()
        .map(|lot| lot.input)
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(lot: &SentenceInput) -> Vec<&str> {
        lot.ids.iter().map(|s| s.as_str()).collect()
    }

    #[test]
    fn xml_detection_uses_first_non_whitespace_char() {
        assert!(looks_like_xml("<?xml version=\"1.0\"?><dtbook/>"));
        assert!(looks_like_xml("  \n<dtbook/>"));
        assert!(looks_like_xml("<dtbook/>"));
        assert!(!looks_like_xml("{\"id\": \"phrase\"}"));
        assert!(!looks_like_xml("phrase une\nphrase deux"));
        assert!(!looks_like_xml(""));
    }

    #[test]
    fn lot_numbers_are_padded_to_three_digits() {
        assert_eq!(lot_output_stem("livre", 1), "livre_001");
        assert_eq!(lot_output_stem("livre", 9), "livre_009");
        assert_eq!(lot_output_stem("livre", 10), "livre_010");
        assert_eq!(lot_output_stem("livre", 123), "livre_123");
        // More than 3 digits: no truncation, {:03} is a minimum width.
        assert_eq!(lot_output_stem("livre", 1000), "livre_1000");
        assert_eq!(lot_output_stem("mon dtbook", 2), "mon dtbook_002");
    }

    const DTBOOK_SAMPLE: &str = r##"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE dtbook PUBLIC "-//NISO//DTD dtbook 2005-3//EN" "http://www.daisy.org/z3986/2005/dtbook-2005-3.dtd">
<dtbook xmlns="http://www.daisy.org/z3986/2005/dtbook/">
  <book>
    <p><sent id="pre_1">Introduction.</sent> <sent id="pre_2">Avant-propos.</sent></p>
    <level1>
      <h1>Chapitre un</h1>
      <p><sent id="c1_1">Première phrase.</sent></p>
      <p><sent id="c1_2">Deuxième phrase.</sent></p>
      <level2>
        <h2>Sous-section</h2>
        <p><sent id="c1_2_1">Phrase de la sous-section.</sent></p>
      </level2>
    </level1>
    <level1>
      <h1>Chapitre deux</h1>
      <p><sent id="c2_1">Autre phrase.</sent></p>
    </level1>
  </book>
</dtbook>
"##;

    #[test]
    fn sentences_are_split_on_every_heading_level() {
        let lots = parse_dtbook_lots(DTBOOK_SAMPLE).unwrap();
        assert_eq!(lots.len(), 4);
        // Lot 1: everything before the first heading.
        assert_eq!(ids(&lots[0]), vec!["pre_1", "pre_2"]);
        assert_eq!(lots[0].content, "Introduction.\nAvant-propos.");
        // Lot 2: from <h1>Chapitre un</h1> up to the next heading (<h2>).
        assert_eq!(ids(&lots[1]), vec!["c1_1", "c1_2"]);
        // Lot 3: the <h2> section.
        assert_eq!(ids(&lots[2]), vec!["c1_2_1"]);
        // Lot 4: the second <h1>.
        assert_eq!(ids(&lots[3]), vec!["c2_1"]);
    }

    #[test]
    fn document_starting_with_a_heading_has_an_empty_first_lot() {
        let xml = r#"<dtbook><h1>Titre</h1><p><sent id="a">Phrase.</sent></p></dtbook>"#;
        let lots = parse_dtbook_lots(xml).unwrap();
        assert_eq!(lots.len(), 2);
        assert!(lots[0].ids.is_empty());
        assert_eq!(lots[0].content, "");
        assert_eq!(ids(&lots[1]), vec!["a"]);
    }

    #[test]
    fn without_any_heading_everything_is_one_lot() {
        let xml = r#"<dtbook><p><sent id="a">Un.</sent><sent id="b">Deux.</sent></p></dtbook>"#;
        let lots = parse_dtbook_lots(xml).unwrap();
        assert_eq!(lots.len(), 1);
        assert_eq!(ids(&lots[0]), vec!["a", "b"]);
        assert_eq!(lots[0].content, "Un.\nDeux.");
    }

    #[test]
    fn all_six_heading_levels_start_a_new_lot() {
        let xml = concat!(
            "<dtbook>",
            r#"<h1/><sent id="s1">a</sent>"#,
            r#"<h2/><sent id="s2">b</sent>"#,
            r#"<h3/><sent id="s3">c</sent>"#,
            r#"<h4/><sent id="s4">d</sent>"#,
            r#"<h5/><sent id="s5">e</sent>"#,
            r#"<h6/><sent id="s6">f</sent>"#,
            "</dtbook>"
        );
        let lots = parse_dtbook_lots(xml).unwrap();
        // Preamble lot (empty) + one lot per heading.
        assert_eq!(lots.len(), 7);
        assert!(lots[0].ids.is_empty());
        for (i, expected) in ["s1", "s2", "s3", "s4", "s5", "s6"].iter().enumerate() {
            assert_eq!(ids(&lots[i + 1]), vec![*expected]);
        }
    }

    #[test]
    fn sent_text_includes_nested_markup_entities_and_collapses_whitespace() {
        let xml = r#"<dtbook><p><sent id="s">L&apos;été &amp; l&apos;<emphasis>hiver</emphasis>
        sont <strong>ici</strong>.  Fin.</sent></p></dtbook>"#;
        let lots = parse_dtbook_lots(xml).unwrap();
        assert_eq!(lots[0].content, "L'été & l'hiver sont ici. Fin.");
        assert_eq!(ids(&lots[0]), vec!["s"]);
    }

    #[test]
    fn numeric_character_references_are_decoded() {
        let xml = r#"<dtbook><sent id="s">caf&#233; &#xE9;</sent></dtbook>"#;
        let lots = parse_dtbook_lots(xml).unwrap();
        assert_eq!(lots[0].content, "café é");
    }

    #[test]
    fn sent_without_id_is_not_a_sentence() {
        let xml = r#"<dtbook><p><sent>sans id</sent><sent id="a">avec id</sent></p></dtbook>"#;
        let lots = parse_dtbook_lots(xml).unwrap();
        assert_eq!(ids(&lots[0]), vec!["a"]);
        assert_eq!(lots[0].content, "avec id");
    }

    #[test]
    fn sent_nested_inside_a_heading_belongs_to_the_heading_lot() {
        let xml = r#"<dtbook><h1>Titre <sent id="in_h">dans le titre</sent></h1><sent id="after">après</sent></dtbook>"#;
        let lots = parse_dtbook_lots(xml).unwrap();
        assert_eq!(lots.len(), 2);
        assert!(lots[0].ids.is_empty());
        assert_eq!(ids(&lots[1]), vec!["in_h", "after"]);
    }

    #[test]
    fn nested_sent_inside_a_sent_is_not_counted_twice() {
        let xml = r#"<dtbook><sent id="outer">texte <sent id="inner">imbriqué</sent> fin</sent></dtbook>"#;
        let lots = parse_dtbook_lots(xml).unwrap();
        assert_eq!(ids(&lots[0]), vec!["outer"]);
        assert_eq!(lots[0].content, "texte imbriqué fin");
    }

    #[test]
    fn namespace_prefixes_are_matched_by_local_name() {
        let xml = concat!(
            r#"<d:dtbook xmlns:d="http://www.daisy.org/z3986/2005/dtbook/">"#,
            r#"<d:h1>T</d:h1>"#,
            r#"<d:p><d:sent d:id="x">Phrase.</d:sent></d:p>"#,
            r#"</d:dtbook>"#
        );
        let lots = parse_dtbook_lots(xml).unwrap();
        assert_eq!(lots.len(), 2);
        assert_eq!(ids(&lots[1]), vec!["x"]);
        assert_eq!(lots[1].content, "Phrase.");
    }

    #[test]
    fn invalid_xml_is_an_error() {
        let err = parse_dtbook_lots("<dtbook><sent id=\"a\">pas fermé").unwrap_err();
        assert!(err.contains("XML invalide"), "{}", err);
    }

    #[test]
    fn document_without_any_sent_id_is_an_error() {
        let err = parse_dtbook_lots("<dtbook><h1>Titre</h1><p>pas de sent</p></dtbook>").unwrap_err();
        assert!(err.contains("aucun élément <sent>"), "{}", err);
    }

    #[test]
    fn duplicate_sent_ids_are_an_error() {
        let xml = r#"<dtbook><sent id="a">un</sent><h1/><sent id="a">deux</sent></dtbook>"#;
        let err = parse_dtbook_lots(xml).unwrap_err();
        assert!(err.contains("dupliqué"), "{}", err);
        assert!(err.contains("\"a\""), "{}", err);
    }

    #[test]
    fn lot_content_and_ids_stay_aligned() {
        let lots = parse_dtbook_lots(DTBOOK_SAMPLE).unwrap();
        for lot in &lots {
            let sentences: Vec<&str> = lot.content.split('\n').collect();
            assert_eq!(sentences.len(), lot.ids.len());
        }
    }

    #[test]
    fn well_formed_dtbook_first_lot_is_the_doctitle_section() {
        // In a well-formed DTBook (`book` starts with `frontmatter`, whose
        // first element is `doctitle`), every `<sent>` before the first
        // h1..h6 lies at or after `<doctitle>`. So the implemented rule —
        // "lot 1 = every `<sent>` before the first heading, in document
        // order" — and the more precise "lot 1 = sentences from
        // /dtbook/book/frontmatter/doctitle (inclusive) up to the first
        // heading" select exactly the same sentences: no impact on the code.
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<dtbook xmlns="http://www.daisy.org/z3986/2005/dtbook/">
  <book>
    <frontmatter>
      <doctitle><sent id="title_1">Titre du livre.</sent> <sent id="title_2">Sous-titre.</sent></doctitle>
      <docauthor><sent id="author_1">Par un auteur.</sent></docauthor>
    </frontmatter>
    <bodymatter>
      <level1>
        <h1>Chapitre 1</h1>
        <p><sent id="c1_1">Première phrase.</sent></p>
      </level1>
    </bodymatter>
  </book>
</dtbook>"#;
        let lots = parse_dtbook_lots(xml).unwrap();
        assert_eq!(lots.len(), 2);
        // Lot 1 = doctitle (inclusive) + rest of frontmatter = all <sent>
        // before the first <h1>.
        assert_eq!(ids(&lots[0]), vec!["title_1", "title_2", "author_1"]);
        assert_eq!(lots[0].content, "Titre du livre.\nSous-titre.\nPar un auteur.");
        assert_eq!(ids(&lots[1]), vec!["c1_1"]);
    }

    #[test]
    fn lot1_rule_is_positional_and_ignores_doctitle_position() {
        // The implemented rule never looks at the doctitle path: any `<sent>`
        // before the first heading belongs to lot 1, wherever it sits — even
        // (non-conformant) before <doctitle>. The initially requested behavior
        // ("lot 1 = all sentences before the first heading of the dtbook") is
        // therefore what the code does, unchanged by the doctitle refinement.
        let xml = concat!(
            "<dtbook><book>",
            r#"<p><sent id="early">avant doctitle</sent></p>"#,
            r#"<frontmatter><doctitle><sent id="t">titre</sent></doctitle></frontmatter>"#,
            "<bodymatter><level1><h1>c</h1>",
            r#"<sent id="c1">un</sent>"#,
            "</level1></bodymatter></book></dtbook>"
        );
        let lots = parse_dtbook_lots(xml).unwrap();
        assert_eq!(lots.len(), 2);
        assert_eq!(ids(&lots[0]), vec!["early", "t"]);
        assert_eq!(ids(&lots[1]), vec!["c1"]);
    }

    #[test]
    fn detailed_lots_collect_doctitle_and_heading_ids() {
        let xml = r#"<dtbook><book>
            <frontmatter>
                <doctitle id="dt_custom"><sent id="t1">Titre</sent></doctitle>
            </frontmatter>
            <bodymatter>
                <level1>
                    <h1 id="h_ch1"><sent id="c1_h">Chapitre 1</sent></h1>
                    <p><sent id="c1_1">Phrase.</sent></p>
                    <level2>
                        <h2>Sans id</h2>
                        <p><sent id="c1_2_1">Sous-section.</sent></p>
                    </level2>
                </level1>
            </bodymatter>
        </book></dtbook>"#;

        let lots = parse_dtbook_lots_detailed(xml).unwrap();
        assert_eq!(lots.len(), 3);
        assert_eq!(lots[0].heading_id.as_deref(), Some("dt_custom"));
        assert_eq!(lots[1].heading_id.as_deref(), Some("h_ch1"));
        assert_eq!(lots[2].heading_id, None);
    }

    #[test]
    fn detailed_lot1_defaults_heading_id_to_doctitle() {
        let xml = r#"<dtbook><book>
            <frontmatter><doctitle><sent id="t1">Titre</sent></doctitle></frontmatter>
            <bodymatter><h1 id=""><sent id="s1">Chapitre</sent></h1></bodymatter>
        </book></dtbook>"#;

        let lots = parse_dtbook_lots_detailed(xml).unwrap();
        assert_eq!(lots[0].heading_id.as_deref(), Some("doctitle"));
        // Empty id attribute on h1 is treated as absent.
        assert_eq!(lots[1].heading_id, None);
    }

    #[test]
    fn detailed_lots_collect_pagenums_in_document_order_including_inside_sent() {
        let xml = r#"<dtbook><book>
            <frontmatter>
                <pagenum id="p_front">i</pagenum>
                <doctitle><sent id="s0">Titre</sent></doctitle>
            </frontmatter>
            <bodymatter>
                <h1 id="h1_1"><sent id="s1">Chapitre</sent></h1>
                <pagenum>sans id ignoré</pagenum>
                <pagenum id="">id vide ignoré</pagenum>
                <p>
                    <sent id="s2">Phrase avant page.</sent>
                    <pagenum id="p_2">2</pagenum>
                    <sent id="s3">Début <pagenum id="p_3">3</pagenum> fin.</sent>
                </p>
                <pagenum id="p_end">4</pagenum>
            </bodymatter>
        </book></dtbook>"#;

        let lots = parse_dtbook_lots_detailed(xml).unwrap();
        assert_eq!(lots.len(), 2);

        assert_eq!(
            lots[0].items,
            vec![
                DtbookLotItem::PageNum {
                    id: "p_front".to_string(),
                    text: "i".to_string(),
                    kind: PageKind::Normal,
                },
                DtbookLotItem::Sentence {
                    id: "s0".to_string(),
                    sentence_index: 0,
                },
            ]
        );

        assert_eq!(
            lots[1].items,
            vec![
                DtbookLotItem::Sentence {
                    id: "s1".to_string(),
                    sentence_index: 0,
                },
                DtbookLotItem::Sentence {
                    id: "s2".to_string(),
                    sentence_index: 1,
                },
                DtbookLotItem::PageNum {
                    id: "p_2".to_string(),
                    text: "2".to_string(),
                    kind: PageKind::Normal,
                },
                // <pagenum id="p_3"> nested inside <sent id="s3"> is emitted just before s3.
                DtbookLotItem::PageNum {
                    id: "p_3".to_string(),
                    text: "3".to_string(),
                    kind: PageKind::Normal,
                },
                DtbookLotItem::Sentence {
                    id: "s3".to_string(),
                    sentence_index: 2,
                },
                DtbookLotItem::PageNum {
                    id: "p_end".to_string(),
                    text: "4".to_string(),
                    kind: PageKind::Normal,
                },
            ]
        );
    }

    #[test]
    fn clean_title_and_smil_stem_rules() {
        assert_eq!(
            smil_lot_output_stem(1, "Louis Braille, mai-juin 2026"),
            "001-Louis_Braille_mai-juin_2026"
        );
        assert_eq!(
            smil_lot_output_stem(2, "Tarifs annuels:"),
            "002-Tarifs_annuels"
        );
        assert_eq!(
            smil_lot_output_stem(3, "Pour contacter la rédaction"),
            "003-Pour_contacter_la_rédaction"
        );
        assert_eq!(smil_lot_output_stem(4, "Éditorial"), "004-Éditorial");

        // Leading/trailing punctuation and repeated non-alnum chars
        assert_eq!(
            clean_title_for_filename("  « Héllo — world!!! »  "),
            "Héllo_world"
        );
        // Only punctuation -> empty slug -> stem without trailing hyphen
        assert_eq!(clean_title_for_filename("... : !"), "");
        assert_eq!(smil_lot_output_stem(7, "..."), "007");

        // 52 Unicode characters truncation (including multi-byte accents at boundary)
        let long_title = "É".repeat(60);
        let cleaned = clean_title_for_filename(&long_title);
        assert_eq!(cleaned.chars().count(), 52);
        assert_eq!(cleaned, "É".repeat(52));

        // Trailing underscore created by 52-char cut is trimmed
        let cut_on_space = format!("{} suite", "a".repeat(51));
        assert_eq!(clean_title_for_filename(&cut_on_space), "a".repeat(51));
    }

    #[test]
    fn heading_title_ignores_pagenum_noteref_annoref_prodnote_and_unwraps_others() {
        let xml = r##"<dtbook><book>
            <frontmatter>
                <doctitle id="dt">
                    <pagenum id="p1" page="front">i</pagenum>
                    <sent id="s1">Titre <emphasis>principal</emphasis><noteref idref="#n1">1</noteref><annoref idref="#a1">a</annoref><prodnote>note prod</prodnote></sent>
                </doctitle>
            </frontmatter>
            <bodymatter>
                <h1 id="h1_1">
                    <pagenum id="p2" page="normal">2</pagenum>
                    <sent id="s2">144<sup>ème</sup> année<prodnote>à ignorer</prodnote></sent>
                </h1>
                <h3 id="h3_1">
                    <pagenum id="p3" page="special">A-1</pagenum>
                    <sent id="s3">Annexe</sent>
                </h3>
            </bodymatter>
        </book></dtbook>"##;

        let doc = parse_dtbook_document(xml).unwrap();
        assert_eq!(doc.lots.len(), 3);
        assert_eq!(doc.lots[0].heading_kind, LotHeadingKind::DocTitle);
        assert_eq!(doc.lots[0].title_text, "Titre principal");
        assert_eq!(doc.lots[1].heading_kind, LotHeadingKind::Heading(1));
        assert_eq!(doc.lots[1].title_text, "144ème année");
        assert_eq!(doc.lots[2].heading_kind, LotHeadingKind::Heading(3));
        assert_eq!(doc.lots[2].title_text, "Annexe");

        assert_eq!(doc.metadata.max_heading_depth, 3);
        assert_eq!(doc.metadata.prodnotes_count, 2);

        // Verify page kinds
        assert_eq!(
            doc.lots[0].items[0],
            DtbookLotItem::PageNum {
                id: "p1".to_string(),
                text: "i".to_string(),
                kind: PageKind::Front,
            }
        );
        assert_eq!(
            doc.lots[1].items[0],
            DtbookLotItem::PageNum {
                id: "p2".to_string(),
                text: "2".to_string(),
                kind: PageKind::Normal,
            }
        );
        assert_eq!(
            doc.lots[2].items[0],
            DtbookLotItem::PageNum {
                id: "p3".to_string(),
                text: "A-1".to_string(),
                kind: PageKind::Special,
            }
        );
    }

    #[test]
    fn document_metadata_extracts_dc_metas_lang_and_counters() {
        let xml = r#"<dtbook xmlns="http://www.daisy.org/z3986/2005/dtbook/" xml:lang="fr-FR">
            <head>
                <meta name="dtb:uid" content="123"/>
                <meta name="dc:Identifier" content="urn:uuid:123"/>
                <meta name="dc:Title" content="Mon Livre"/>
                <meta name="dc:Language" content="fr-FR"/>
                <meta name="dc:Language" content="pt-BR"/>
                <meta name="schema:accessMode" content="textual"/>
            </head>
            <book>
                <frontmatter><p><sent id="s0">Intro.</sent></p></frontmatter>
                <bodymatter>
                    <h1 id="c1"><sent id="s1">Ch 1</sent></h1>
                    <sidebar><p><sent id="s2">Encadré <prodnote>PN</prodnote>.</sent></p></sidebar>
                    <note id="fn1" class="Footnote"><p><sent id="s3">Note bas de page.</sent></p></note>
                    <note id="fn2" class="custom Footnote extra"><p><sent id="s4">Autre note.</sent></p></note>
                    <note id="en1" class="Endnote"><p><sent id="s5">Note de fin.</sent></p></note>
                    <note id="other" class="Other"><p><sent id="s6">Ignorée.</sent></p></note>
                    <h6 id="c6"><sent id="s7">Profond</sent></h6>
                </bodymatter>
            </book>
        </dtbook>"#;

        let doc = parse_dtbook_document(xml).unwrap();
        assert_eq!(doc.metadata.lang.as_deref(), Some("fr-FR"));
        assert_eq!(
            doc.metadata.dc_metas,
            vec![
                ("dc:identifier".to_string(), "urn:uuid:123".to_string()),
                ("dc:title".to_string(), "Mon Livre".to_string()),
                ("dc:language".to_string(), "fr-FR".to_string()),
                ("dc:language".to_string(), "pt-BR".to_string()),
            ]
        );
        // Lot 1 had no <doctitle> -> fell back to dc:title
        assert_eq!(doc.lots[0].title_text, "Mon Livre");
        assert_eq!(doc.metadata.max_heading_depth, 6);
        assert_eq!(doc.metadata.prodnotes_count, 1);
        assert_eq!(doc.metadata.sidebars_count, 1);
        assert_eq!(doc.metadata.footnotes_count, 2);
        assert_eq!(doc.metadata.endnotes_count, 1);
    }

    #[test]
    fn parses_real_dtbook_sample_fixture() {
        let sample = include_str!("../../../dtbook-sample.xml");
        let doc = parse_dtbook_document(sample).unwrap();

        assert_eq!(doc.metadata.lang.as_deref(), Some("fr-FR"));
        assert_eq!(doc.metadata.max_heading_depth, 1);
        assert_eq!(doc.metadata.prodnotes_count, 0);
        assert_eq!(doc.metadata.sidebars_count, 0);
        assert_eq!(doc.metadata.footnotes_count, 0);
        assert_eq!(doc.metadata.endnotes_count, 0);
        assert_eq!(doc.lots.len(), 4);

        let stems: Vec<String> = doc
            .lots
            .iter()
            .enumerate()
            .map(|(i, lot)| smil_lot_output_stem(i + 1, &lot.title_text))
            .collect();
        assert_eq!(
            stems,
            vec![
                "001-Louis_Braille_mai-juin_2026",
                "002-Tarifs_annuels",
                "003-Pour_contacter_la_rédaction",
                "004-Éditorial",
            ]
        );
    }
}
