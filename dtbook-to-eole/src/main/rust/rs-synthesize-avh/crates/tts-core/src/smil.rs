//! SMIL 1.0 output (`lot` SMIL files and `master.smil`) for DTBook XML
//! synthesis lots.
//!
//! When the CLI is invoked with `--smil` on a DTBook XML file, each lot's
//! `.json` result is replaced by a DAISY 2.02 SMIL 1.0 file synchronizing the
//! DTBook headings, `<sent id="…">` elements and `<pagenum id="…">` anchors
//! with the lot's generated MP3 audio, accompanied by `master.smil` and
//! `ncc.html`.

use std::collections::HashMap;
use std::fmt::Write as _;

use crate::dtbook::{DtbookLot, DtbookLotItem};
use crate::types::{AudioFile, SentenceMark};

/// Format a duration in milliseconds as a DAISY 2.02 clock value
/// (`hh:mm:ss.mmm`, expanding to `hhh:mm:ss.mmm` at ≥ 100 hours,
/// e.g. `0` → `"00:00:00.000"`, `3975` → `"00:00:03.975"`).
pub fn format_ncc_time(ms: i64) -> String {
    let total_ms = ms.max(0) as u64;
    let millis = total_ms % 1000;
    let total_secs = total_ms / 1000;
    let secs = total_secs % 60;
    let total_mins = total_secs / 60;
    let mins = total_mins % 60;
    let hours = total_mins / 60;
    format!("{:02}:{:02}:{:02}.{:03}", hours, mins, secs, millis)
}

/// Format a timestamp or duration in milliseconds as SMIL 1.0 seconds
/// (`0s`, `2s`, `1.975s`, `3.975s`).
pub fn format_smil_seconds(ms: i64) -> String {
    let total_ms = ms.max(0) as u64;
    let secs = total_ms / 1000;
    let millis = total_ms % 1000;
    if millis == 0 {
        format!("{}s", secs)
    } else {
        format!("{}.{:03}s", secs, millis)
    }
}

/// Escape characters that are special inside a double-quoted XML attribute.
pub fn escape_xml_attr(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(ch),
        }
    }
    out
}

/// Escape characters that are special inside an XML text node.
pub fn escape_xml_text(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => out.push(ch),
        }
    }
    out
}

/// Proportional sentence-end timestamp in milliseconds, matching [`crate::json`].
fn mark_end_ms(audio: &AudioFile, mark: &SentenceMark) -> i64 {
    if audio.bytesize > 0 {
        (audio.duration as f64 * (mark.pos as f64 / audio.bytesize as f64)) as i64
    } else {
        0
    }
}

/// Result of generating a per-lot SMIL 1.0 document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SmilLotOutput {
    /// Complete serialized SMIL 1.0 XML document.
    pub xml: String,
    /// Exact SMIL duration in milliseconds (`last_ms`, matching
    /// `ncc:timeInThisSmil` and `<seq dur="…">`).
    pub duration_ms: i64,
    /// Fragment target ID of the first `<par>` emitted in this SMIL
    /// (`Some("par_{heading_id}")` when the lot has a heading id, falling back
    /// to the first item's `par_{id}` if the heading had no id).
    pub entry_par_id: Option<String>,
}

/// Generate a DAISY 2.02 SMIL 1.0 XML document for a synthesized DTBook lot,
/// including `dc:format`, `title`, `ncc:timeInThisSmil`, and
/// `ncc:totalElapsedTime`.
///
/// * `audio` — synthesis result for the lot (duration, bytesize, sentence marks);
/// * `lot` — DTBook lot metadata (heading/doctitle id, title text, and ordered
///   sentences / `<pagenum>` anchors);
/// * `text_filename` — filename of the content document referenced in
///   `<text src="…#id" />` (the source DTBook `.xml` or `.html` with `--for-html`);
/// * `audio_filename` — filename of the lot's MP3 referenced in
///   `<audio src="…" />`;
/// * `elapsed_time_ms` — cumulative SMIL duration of all preceding lots in ms
///   (`0` for lot 1).
pub fn lot_to_smil_with_elapsed(
    audio: &AudioFile,
    lot: &DtbookLot,
    text_filename: &str,
    audio_filename: &str,
    elapsed_time_ms: i64,
) -> SmilLotOutput {
    let mut end_ms_by_index: HashMap<usize, i64> = HashMap::with_capacity(audio.sentences.len());
    for mark in &audio.sentences {
        if mark.id > 0 {
            end_ms_by_index.insert(mark.id - 1, mark_end_ms(audio, mark));
        }
    }

    let text_src = escape_xml_attr(text_filename);
    let audio_src = escape_xml_attr(audio_filename);
    let title_attr = escape_xml_attr(&lot.title_text);

    let mut pars = String::new();
    let mut entry_par_id: Option<String> = None;

    if let Some(heading_id) = &lot.heading_id {
        let escaped_id = escape_xml_attr(heading_id);
        entry_par_id = Some(format!("par_{heading_id}"));
        let _ = writeln!(
            pars,
            "            <par id=\"par_{escaped_id}\" endsync=\"last\">\n\
             \x20               <text id=\"text_{escaped_id}\" src=\"{text_src}#{escaped_id}\" />\n\
             \x20               <audio id=\"audio_{escaped_id}\" src=\"{audio_src}\" clip-begin=\"npt=0s\" clip-end=\"npt=0s\" />\n\
             \x20           </par>"
        );
    }

    let mut last_ms: i64 = 0;

    for item in &lot.items {
        match item {
            DtbookLotItem::Sentence { id, sentence_index } => {
                if entry_par_id.is_none() {
                    entry_par_id = Some(format!("par_{id}"));
                }
                let clip_begin = last_ms;
                let clip_end = end_ms_by_index
                    .get(sentence_index)
                    .copied()
                    .map(|ms| ms.max(clip_begin))
                    .unwrap_or(clip_begin);
                let escaped_id = escape_xml_attr(id);
                let begin_str = format_smil_seconds(clip_begin);
                let end_str = format_smil_seconds(clip_end);
                let _ = writeln!(
                    pars,
                    "            <par id=\"par_{escaped_id}\" endsync=\"last\">\n\
                     \x20               <text id=\"text_{escaped_id}\" src=\"{text_src}#{escaped_id}\" />\n\
                     \x20               <audio id=\"audio_{escaped_id}\" src=\"{audio_src}\" clip-begin=\"npt={begin_str}\" clip-end=\"npt={end_str}\" />\n\
                     \x20           </par>"
                );
                last_ms = clip_end;
            }
            DtbookLotItem::PageNum { id, .. } => {
                if entry_par_id.is_none() {
                    entry_par_id = Some(format!("par_{id}"));
                }
                let escaped_id = escape_xml_attr(id);
                let time_str = format_smil_seconds(last_ms);
                let _ = writeln!(
                    pars,
                    "            <par id=\"par_{escaped_id}\" endsync=\"last\">\n\
                     \x20               <text id=\"text_{escaped_id}\" src=\"{text_src}#{escaped_id}\" />\n\
                     \x20               <audio id=\"audio_{escaped_id}\" src=\"{audio_src}\" clip-begin=\"npt={time_str}\" clip-end=\"npt={time_str}\" />\n\
                     \x20           </par>"
                );
            }
        }
    }

    let ncc_time = format_ncc_time(last_ms);
    let elapsed_time = format_ncc_time(elapsed_time_ms);
    let seq_dur = format_smil_seconds(last_ms);

    let xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <!DOCTYPE smil PUBLIC \"-//W3C//DTD SMIL 1.0//EN\" \"SMIL10.dtd\">\n\
         <smil>\n\
         \x20   <head>\n\
         \x20       <meta name=\"dc:format\" content=\"Daisy 2.02\" />\n\
         \x20       <meta name=\"title\" content=\"{title_attr}\" />\n\
         \x20       <meta name=\"ncc:timeInThisSmil\" content=\"{ncc_time}\" />\n\
         \x20       <meta name=\"ncc:totalElapsedTime\" content=\"{elapsed_time}\" />\n\
         \x20       <layout>\n\
         \x20           <region id=\"txtView\" />\n\
         \x20       </layout>\n\
         \x20   </head>\n\
         \x20   <body>\n\
         \x20       <seq dur=\"{seq_dur}\">\n\
         {pars}\
         \x20       </seq>\n\
         \x20   </body>\n\
         </smil>\n"
    );

    SmilLotOutput {
        xml,
        duration_ms: last_ms,
        entry_par_id,
    }
}

/// Backward-compatible wrapper around [`lot_to_smil_with_elapsed`] with
/// `elapsed_time_ms = 0`.
pub fn lot_to_smil(
    audio: &AudioFile,
    lot: &DtbookLot,
    dtbook_filename: &str,
    audio_filename: &str,
) -> String {
    lot_to_smil_with_elapsed(audio, lot, dtbook_filename, audio_filename, 0).xml
}

/// One lot reference entry in `master.smil`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MasterSmilEntry {
    /// 1-based lot index (used for `id="smil_{:03}"`).
    pub lot_number: usize,
    /// Raw (unescaped) lot title text.
    pub title_text: String,
    /// Lot SMIL filename (e.g. `"001-Louis_Braille_mai-juin_2026.smil"`).
    pub smil_filename: String,
    /// Target `<par>` ID inside `smil_filename` (e.g. `Some("par_doctitle")`).
    pub entry_par_id: Option<String>,
}

/// Generate a DAISY 2.02 `master.smil` referencing all synthesized lot SMIL
/// files in reading order.
pub fn build_master_smil(
    doc_title: &str,
    total_duration_ms: i64,
    entries: &[MasterSmilEntry],
) -> String {
    let escaped_doc_title = escape_xml_attr(doc_title);
    let total_duration = format_ncc_time(total_duration_ms);

    let mut refs = String::new();
    for entry in entries {
        let title_attr = escape_xml_attr(&entry.title_text);
        let src_raw = match &entry.entry_par_id {
            Some(par_id) => format!("{}#{}", entry.smil_filename, par_id),
            None => entry.smil_filename.clone(),
        };
        let src_attr = escape_xml_attr(&src_raw);
        let _ = writeln!(
            refs,
            "        <ref title=\"{title_attr}\" src=\"{src_attr}\" id=\"smil_{:03}\" />",
            entry.lot_number
        );
    }

    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <!DOCTYPE smil PUBLIC \"-//W3C//DTD SMIL 1.0//EN\" \"SMIL10.dtd\">\n\
         <smil>\n\
         \x20   <head>\n\
         \x20       <meta name=\"dc:format\" content=\"Daisy 2.02\" />\n\
         \x20       <meta name=\"dc:title\" content=\"{escaped_doc_title}\" />\n\
         \x20       <meta name=\"ncc:timeInThisSmil\" content=\"{total_duration}\" />\n\
         \x20       <layout>\n\
         \x20           <region id=\"txtView\" />\n\
         \x20       </layout>\n\
         \x20   </head>\n\
         \x20   <body>\n\
         {refs}\
         \x20   </body>\n\
         </smil>\n"
    )
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::dtbook::parse_dtbook_lots_detailed;

    fn parse_smil_xml(smil: &str) -> roxmltree::Document<'_> {
        roxmltree::Document::parse_with_options(
            smil,
            roxmltree::ParsingOptions {
                allow_dtd: true,
                ..Default::default()
            },
        )
        .expect("generated SMIL must be well-formed XML")
    }

    fn assert_unique_ids(doc: &roxmltree::Document<'_>) {
        let mut seen = HashSet::new();
        for node in doc.descendants() {
            if let Some(id) = node.attribute("id") {
                assert!(seen.insert(id.to_string()), "duplicate SMIL id: {}", id);
            }
        }
    }

    fn meta_content<'a>(doc: &'a roxmltree::Document<'a>, name: &str) -> Option<&'a str> {
        doc.descendants()
            .find(|n| n.has_tag_name("meta") && n.attribute("name") == Some(name))
            .and_then(|n| n.attribute("content"))
    }

    #[test]
    fn ncc_time_formatting() {
        assert_eq!(format_ncc_time(0), "00:00:00.000");
        assert_eq!(format_ncc_time(-50), "00:00:00.000");
        assert_eq!(format_ncc_time(3_975), "00:00:03.975");
        assert_eq!(format_ncc_time(65_042), "00:01:05.042");
        assert_eq!(format_ncc_time(3_661_005), "01:01:01.005");
        assert_eq!(format_ncc_time(360_000_000), "100:00:00.000");
    }

    #[test]
    fn smil_seconds_formatting() {
        assert_eq!(format_smil_seconds(0), "0s");
        assert_eq!(format_smil_seconds(-10), "0s");
        assert_eq!(format_smil_seconds(1_975), "1.975s");
        assert_eq!(format_smil_seconds(2_000), "2s");
        assert_eq!(format_smil_seconds(1_050), "1.050s");
    }

    #[test]
    fn generates_expected_smil_matching_reference_structure() {
        let xml = r#"<dtbook><book>
            <frontmatter>
                <doctitle id="heading_lot_id"><sent id="id_phrase_1">Première phrase &amp; "titre".</sent></doctitle>
                <pagenum id="pagenum_X">1</pagenum>
                <p><sent id="id_phrase_2">Deuxième phrase.</sent></p>
            </frontmatter>
        </book></dtbook>"#;

        let lots = parse_dtbook_lots_detailed(xml).unwrap();
        assert_eq!(lots.len(), 1);

        let audio = AudioFile {
            result_file: "/out/001-Première_phrase_titre.mp3".to_string(),
            duration: 3_975,
            bytesize: 3_975,
            audio_data: vec![],
            sentences: vec![
                SentenceMark { id: 1, pos: 1_975 },
                SentenceMark { id: 2, pos: 3_975 },
            ],
        };

        let out = lot_to_smil_with_elapsed(
            &audio,
            &lots[0],
            "input-dtbook.xml",
            "001-Première_phrase_titre.mp3",
            12_500,
        );
        assert_eq!(out.duration_ms, 3_975);
        assert_eq!(out.entry_par_id.as_deref(), Some("par_heading_lot_id"));

        let doc = parse_smil_xml(&out.xml);
        assert_unique_ids(&doc);

        assert!(out.xml.starts_with(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE smil PUBLIC \"-//W3C//DTD SMIL 1.0//EN\" \"SMIL10.dtd\">\n"
        ));

        assert_eq!(meta_content(&doc, "dc:format"), Some("Daisy 2.02"));
        assert_eq!(
            meta_content(&doc, "title"),
            Some("Première phrase & \"titre\".")
        );
        assert_eq!(meta_content(&doc, "ncc:timeInThisSmil"), Some("00:00:03.975"));
        assert_eq!(
            meta_content(&doc, "ncc:totalElapsedTime"),
            Some("00:00:12.500")
        );

        let seq = doc.descendants().find(|n| n.has_tag_name("seq")).unwrap();
        assert_eq!(seq.attribute("dur"), Some("3.975s"));

        let pars: Vec<_> = seq.children().filter(|n| n.has_tag_name("par")).collect();
        assert_eq!(pars.len(), 4);

        // 1) Heading par
        assert_eq!(pars[0].attribute("id"), Some("par_heading_lot_id"));
        assert_eq!(pars[0].attribute("endsync"), Some("last"));
        let text0 = pars[0].children().find(|n| n.has_tag_name("text")).unwrap();
        let audio0 = pars[0].children().find(|n| n.has_tag_name("audio")).unwrap();
        assert_eq!(text0.attribute("id"), Some("text_heading_lot_id"));
        assert_eq!(text0.attribute("src"), Some("input-dtbook.xml#heading_lot_id"));
        assert_eq!(audio0.attribute("id"), Some("audio_heading_lot_id"));
        assert_eq!(audio0.attribute("src"), Some("001-Première_phrase_titre.mp3"));
        assert_eq!(audio0.attribute("clip-begin"), Some("npt=0s"));
        assert_eq!(audio0.attribute("clip-end"), Some("npt=0s"));

        // 2) Sentence 1
        assert_eq!(pars[1].attribute("id"), Some("par_id_phrase_1"));
        let text1 = pars[1].children().find(|n| n.has_tag_name("text")).unwrap();
        let audio1 = pars[1].children().find(|n| n.has_tag_name("audio")).unwrap();
        assert_eq!(text1.attribute("id"), Some("text_id_phrase_1"));
        assert_eq!(text1.attribute("src"), Some("input-dtbook.xml#id_phrase_1"));
        assert_eq!(audio1.attribute("id"), Some("audio_id_phrase_1"));
        assert_eq!(audio1.attribute("clip-begin"), Some("npt=0s"));
        assert_eq!(audio1.attribute("clip-end"), Some("npt=1.975s"));

        // 3) Page anchor after sentence 1
        assert_eq!(pars[2].attribute("id"), Some("par_pagenum_X"));
        let text_p = pars[2].children().find(|n| n.has_tag_name("text")).unwrap();
        let audio_p = pars[2].children().find(|n| n.has_tag_name("audio")).unwrap();
        assert_eq!(text_p.attribute("id"), Some("text_pagenum_X"));
        assert_eq!(text_p.attribute("src"), Some("input-dtbook.xml#pagenum_X"));
        assert_eq!(audio_p.attribute("id"), Some("audio_pagenum_X"));
        assert_eq!(audio_p.attribute("clip-begin"), Some("npt=1.975s"));
        assert_eq!(audio_p.attribute("clip-end"), Some("npt=1.975s"));

        // 4) Sentence 2
        assert_eq!(pars[3].attribute("id"), Some("par_id_phrase_2"));
        let text2 = pars[3].children().find(|n| n.has_tag_name("text")).unwrap();
        let audio2 = pars[3].children().find(|n| n.has_tag_name("audio")).unwrap();
        assert_eq!(text2.attribute("id"), Some("text_id_phrase_2"));
        assert_eq!(text2.attribute("src"), Some("input-dtbook.xml#id_phrase_2"));
        assert_eq!(audio2.attribute("id"), Some("audio_id_phrase_2"));
        assert_eq!(audio2.attribute("clip-begin"), Some("npt=1.975s"));
        assert_eq!(audio2.attribute("clip-end"), Some("npt=3.975s"));
    }

    #[test]
    fn omits_heading_par_when_heading_has_no_id_and_falls_back_entry_par_id() {
        let xml = r#"<dtbook>
            <h1>Titre sans id</h1>
            <pagenum id="p_1">1</pagenum>
            <p><sent id="s1">Phrase.</sent></p>
        </dtbook>"#;

        let lots = parse_dtbook_lots_detailed(xml).unwrap();
        assert_eq!(lots.len(), 2);

        // Lot 2: h1 without id, leading pagenum, then one sentence.
        let audio = AudioFile {
            result_file: "/out/002-Titre_sans_id.mp3".to_string(),
            duration: 1_500,
            bytesize: 100,
            audio_data: vec![],
            sentences: vec![SentenceMark { id: 1, pos: 100 }],
        };

        let out = lot_to_smil_with_elapsed(
            &audio,
            &lots[1],
            "livre.html",
            "002-Titre_sans_id.mp3",
            0,
        );
        // Falls back to first emitted par (p_1) when heading has no id.
        assert_eq!(out.entry_par_id.as_deref(), Some("par_p_1"));

        let doc = parse_smil_xml(&out.xml);
        assert_unique_ids(&doc);

        let seq = doc.descendants().find(|n| n.has_tag_name("seq")).unwrap();
        let pars: Vec<_> = seq.children().filter(|n| n.has_tag_name("par")).collect();
        assert_eq!(pars.len(), 2);
        assert_eq!(pars[0].attribute("id"), Some("par_p_1"));
        let text_p = pars[0].children().find(|n| n.has_tag_name("text")).unwrap();
        assert_eq!(text_p.attribute("src"), Some("livre.html#p_1"));
        let audio_p = pars[0].children().find(|n| n.has_tag_name("audio")).unwrap();
        assert_eq!(audio_p.attribute("clip-begin"), Some("npt=0s"));
        assert_eq!(audio_p.attribute("clip-end"), Some("npt=0s"));
        assert_eq!(pars[1].attribute("id"), Some("par_s1"));
    }

    #[test]
    fn empty_lot_produces_zero_duration_smil_without_spurious_sentence_par() {
        let xml = r#"<dtbook><h1 id="h1"><sent id="s1">Chapitre</sent></h1></dtbook>"#;
        let lots = parse_dtbook_lots_detailed(xml).unwrap();

        // Even if the synthesizer returned a dummy mark for the empty string of lot 1,
        // lot 1 has no <sent> items so no sentence par is emitted.
        let audio = AudioFile {
            result_file: "/out/001.mp3".to_string(),
            duration: 0,
            bytesize: 0,
            audio_data: vec![],
            sentences: vec![SentenceMark { id: 1, pos: 0 }],
        };

        let smil = lot_to_smil(&audio, &lots[0], "livre.xml", "001.mp3");
        let doc = parse_smil_xml(&smil);
        assert_unique_ids(&doc);

        assert_eq!(meta_content(&doc, "ncc:timeInThisSmil"), Some("00:00:00.000"));
        assert_eq!(
            meta_content(&doc, "ncc:totalElapsedTime"),
            Some("00:00:00.000")
        );
        let seq = doc.descendants().find(|n| n.has_tag_name("seq")).unwrap();
        assert_eq!(seq.attribute("dur"), Some("0s"));
        let pars: Vec<_> = seq.children().filter(|n| n.has_tag_name("par")).collect();
        assert_eq!(pars.len(), 1);
        assert_eq!(pars[0].attribute("id"), Some("par_doctitle"));
        let text = pars[0].children().find(|n| n.has_tag_name("text")).unwrap();
        assert_eq!(text.attribute("src"), Some("livre.xml#doctitle"));
    }

    #[test]
    fn escapes_xml_special_characters_in_filenames_and_titles() {
        let xml = r#"<dtbook><doctitle id="dt"><sent id="s1">A &amp; "B" &lt;C&gt;</sent></doctitle></dtbook>"#;
        let lots = parse_dtbook_lots_detailed(xml).unwrap();
        let audio = AudioFile {
            result_file: "/out/a & b_001.mp3".to_string(),
            duration: 1_000,
            bytesize: 100,
            audio_data: vec![],
            sentences: vec![SentenceMark { id: 1, pos: 100 }],
        };

        let smil = lot_to_smil(&audio, &lots[0], "a & \"b\".xml", "a & \"b\"_001.mp3");
        let doc = parse_smil_xml(&smil);
        assert_unique_ids(&doc);

        assert_eq!(meta_content(&doc, "title"), Some("A & \"B\" <C>"));
        let text = doc
            .descendants()
            .find(|n| n.attribute("id") == Some("text_s1"))
            .unwrap();
        assert_eq!(text.attribute("src"), Some("a & \"b\".xml#s1"));
    }

    #[test]
    fn builds_valid_master_smil_with_refs_and_total_duration() {
        let entries = vec![
            MasterSmilEntry {
                lot_number: 1,
                title_text: "Louis Braille, mai-juin 2026".to_string(),
                smil_filename: "001-Louis_Braille_mai-juin_2026.smil".to_string(),
                entry_par_id: Some("par_doctitle".to_string()),
            },
            MasterSmilEntry {
                lot_number: 2,
                title_text: "Tarifs annuels:".to_string(),
                smil_filename: "002-Tarifs_annuels.smil".to_string(),
                entry_par_id: Some("par_part_1".to_string()),
            },
            MasterSmilEntry {
                lot_number: 3,
                title_text: "Sans fragment".to_string(),
                smil_filename: "003-Sans_fragment.smil".to_string(),
                entry_par_id: None,
            },
        ];

        let master = build_master_smil("Louis Braille, mai-juin 2026", 125_430, &entries);
        let doc = parse_smil_xml(&master);
        assert_unique_ids(&doc);

        assert!(master.starts_with(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE smil PUBLIC \"-//W3C//DTD SMIL 1.0//EN\" \"SMIL10.dtd\">\n"
        ));
        assert_eq!(meta_content(&doc, "dc:format"), Some("Daisy 2.02"));
        assert_eq!(
            meta_content(&doc, "dc:title"),
            Some("Louis Braille, mai-juin 2026")
        );
        assert_eq!(meta_content(&doc, "ncc:timeInThisSmil"), Some("00:02:05.430"));

        let refs: Vec<_> = doc.descendants().filter(|n| n.has_tag_name("ref")).collect();
        assert_eq!(refs.len(), 3);
        assert_eq!(refs[0].attribute("id"), Some("smil_001"));
        assert_eq!(refs[0].attribute("title"), Some("Louis Braille, mai-juin 2026"));
        assert_eq!(
            refs[0].attribute("src"),
            Some("001-Louis_Braille_mai-juin_2026.smil#par_doctitle")
        );
        assert_eq!(refs[1].attribute("id"), Some("smil_002"));
        assert_eq!(
            refs[1].attribute("src"),
            Some("002-Tarifs_annuels.smil#par_part_1")
        );
        assert_eq!(refs[2].attribute("id"), Some("smil_003"));
        assert_eq!(refs[2].attribute("src"), Some("003-Sans_fragment.smil"));
    }
}
