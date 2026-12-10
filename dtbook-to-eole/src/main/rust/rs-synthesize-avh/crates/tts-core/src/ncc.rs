//! DAISY 2.02 Navigation Control Center (`ncc.html`) generation.
//!
//! Produces a well-formed XHTML 1.0 Transitional `ncc.html` document serving
//! as both the navigation table of contents (headings + page anchors) and the
//! package metadata manifest for DAISY 2.02 readers.

use std::fmt::Write as _;

use crate::dtbook::{DtbookLot, DtbookLotItem, DtbookMetadata, LotHeadingKind, PageKind};
use crate::smil::{escape_xml_attr, escape_xml_text, format_ncc_time};

/// One synthesized lot entry passed to [`build_ncc_html`].
#[derive(Debug, Clone)]
pub struct NccLotEntry<'a> {
    /// 1-based lot index (used for fallback heading id when a heading lacks an `id`).
    pub lot_number: usize,
    /// Parsed DTBook lot (heading metadata, title text, and ordered `<pagenum>` items).
    pub lot: &'a DtbookLot,
    /// Lot SMIL filename (e.g. `"001-Louis_Braille_mai-juin_2026.smil"`).
    pub smil_filename: String,
    /// Fragment target `<par>` ID inside `smil_filename` for the lot's heading.
    pub entry_par_id: Option<String>,
}

/// Generate a DAISY 2.02 `ncc.html` (XHTML 1.0 Transitional) document.
///
/// * `metadata` — document-level DTBook metadata (`lang`, `dc:*` head metas,
///   heading depth, and note/sidebar/prodnote counts);
/// * `doc_title` — publication title (lot 1's `title_text`, or DTBook `dc:Title`);
/// * `narrator` — formatted narrator string (`"{voice_name}, {provider}"`);
/// * `total_duration_ms` — cumulative SMIL duration of all lots in ms;
/// * `lots` — synthesized lots in document / reading order.
pub fn build_ncc_html(
    metadata: &DtbookMetadata,
    doc_title: &str,
    narrator: &str,
    total_duration_ms: i64,
    lots: &[NccLotEntry<'_>],
) -> String {
    let lang = metadata.lang.as_deref().unwrap_or("fr");
    let escaped_lang = escape_xml_attr(lang);
    let escaped_doc_title_text = escape_xml_text(doc_title);
    let escaped_doc_title_attr = escape_xml_attr(doc_title);
    let escaped_narrator = escape_xml_attr(narrator);
    let total_time = format_ncc_time(total_duration_ms);
    let ncc_files = 2 * lots.len() + 3;

    // Build <body> first so head counters (tocItems, pageFront, pageNormal,
    // maxPageNormal, pageSpecial) are guaranteed to match the emitted nodes.
    let mut body = String::new();
    let mut toc_items = 0usize;
    let mut page_front = 0usize;
    let mut page_normal = 0usize;
    let mut page_special = 0usize;
    let mut max_parsed_normal: Option<usize> = None;

    for entry in lots {
        toc_items += 1;
        let href_raw = match &entry.entry_par_id {
            Some(par_id) => format!("{}#{}", entry.smil_filename, par_id),
            None => entry.smil_filename.clone(),
        };
        let href_attr = escape_xml_attr(&href_raw);
        let title_text = escape_xml_text(&entry.lot.title_text);
        let heading_id = match &entry.lot.heading_id {
            Some(id) => escape_xml_attr(id),
            None => format!("heading_{:03}", entry.lot_number),
        };

        match entry.lot.heading_kind {
            LotHeadingKind::DocTitle => {
                let _ = writeln!(
                    body,
                    "    <h1 class=\"title\" id=\"{heading_id}\"><a href=\"{href_attr}\">{title_text}</a></h1>"
                );
            }
            LotHeadingKind::Heading(level) => {
                let clamped = level.clamp(1, 6);
                let _ = writeln!(
                    body,
                    "    <h{clamped} id=\"{heading_id}\"><a href=\"{href_attr}\">{title_text}</a></h{clamped}>"
                );
            }
        }

        for item in &entry.lot.items {
            if let DtbookLotItem::PageNum { id, text, kind } = item {
                toc_items += 1;
                match kind {
                    PageKind::Front => page_front += 1,
                    PageKind::Special => page_special += 1,
                    PageKind::Normal => {
                        page_normal += 1;
                        if let Ok(num) = text.trim().parse::<usize>() {
                            max_parsed_normal =
                                Some(max_parsed_normal.map_or(num, |cur| cur.max(num)));
                        }
                    }
                }
                let page_id = escape_xml_attr(id);
                let page_href_raw = format!("{}#par_{}", entry.smil_filename, id);
                let page_href = escape_xml_attr(&page_href_raw);
                let page_text = escape_xml_text(text);
                let page_class = kind.ncc_class();
                let _ = writeln!(
                    body,
                    "    <span class=\"{page_class}\" id=\"{page_id}\"><a href=\"{page_href}\">{page_text}</a></span>"
                );
            }
        }
    }

    let max_page_normal = if page_normal == 0 {
        0
    } else {
        max_parsed_normal.unwrap_or(page_normal)
    };

    // Build dc:* head metas (preserving document order & multiplicity,
    // deduplicating/forcing dc:format and ensuring dc:title is present).
    let mut dc_block = String::new();
    let mut has_dc_title = false;
    for (name, content) in &metadata.dc_metas {
        if name == "dc:format" {
            continue;
        }
        if name == "dc:title" {
            has_dc_title = true;
        }
        let name_attr = escape_xml_attr(name);
        let content_attr = escape_xml_attr(content);
        let _ = writeln!(
            dc_block,
            "    <meta name=\"{name_attr}\" content=\"{content_attr}\" />"
        );
    }
    if !has_dc_title {
        let _ = writeln!(
            dc_block,
            "    <meta name=\"dc:title\" content=\"{escaped_doc_title_attr}\" />"
        );
    }
    let _ = writeln!(
        dc_block,
        "    <meta name=\"dc:format\" content=\"Daisy 2.02\" />"
    );

    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <!DOCTYPE html PUBLIC \"-//W3C//DTD XHTML 1.0 Transitional//EN\" \"xhtml1-transitional.dtd\">\n\
         <html xmlns=\"http://www.w3.org/1999/xhtml\" lang=\"{escaped_lang}\">\n\
         <head>\n\
         \x20   <title>{escaped_doc_title_text}</title>\n\
         \x20   <meta http-equiv=\"content-type\" content=\"text/html; charset=UTF-8\" />\n\
         {dc_block}\
         \x20   <meta name=\"ncc:setInfo\" content=\"1 of 1\" />\n\
         \x20   <meta name=\"ncc:narrator\" content=\"{escaped_narrator}\" />\n\
         \x20   <meta name=\"ncc:multimediaType\" content=\"audioFullText\" />\n\
         \x20   <meta name=\"ncc:charset\" content=\"utf-8\" />\n\
         \x20   <meta name=\"ncc:files\" content=\"{ncc_files}\" />\n\
         \x20   <meta name=\"ncc:totalTime\" content=\"{total_time}\" />\n\
         \x20   <meta name=\"ncc:depth\" content=\"{}\" />\n\
         \x20   <meta name=\"ncc:tocItems\" content=\"{toc_items}\" />\n\
         \x20   <meta name=\"ncc:pageNormal\" content=\"{page_normal}\" />\n\
         \x20   <meta name=\"ncc:maxPageNormal\" content=\"{max_page_normal}\" />\n\
         \x20   <meta name=\"ncc:pageFront\" content=\"{page_front}\" />\n\
         \x20   <meta name=\"ncc:pageSpecial\" content=\"{page_special}\" />\n\
         \x20   <meta name=\"ncc:prodNotes\" content=\"{}\" />\n\
         \x20   <meta name=\"ncc:sidebars\" content=\"{}\" />\n\
         \x20   <meta name=\"ncc:footnotes\" content=\"{}\" />\n\
         \x20   <meta name=\"ncc:endnotes\" content=\"{}\" />\n\
         </head>\n\
         <body>\n\
         {body}\
         </body>\n\
         </html>\n",
        metadata.max_heading_depth,
        metadata.prodnotes_count,
        metadata.sidebars_count,
        metadata.footnotes_count,
        metadata.endnotes_count,
    )
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::dtbook::{parse_dtbook_document, smil_lot_output_stem};

    fn parse_xhtml(xhtml: &str) -> roxmltree::Document<'_> {
        roxmltree::Document::parse_with_options(
            xhtml,
            roxmltree::ParsingOptions {
                allow_dtd: true,
                ..Default::default()
            },
        )
        .expect("generated ncc.html must be well-formed XHTML")
    }

    fn assert_unique_ids(doc: &roxmltree::Document<'_>) {
        let mut seen = HashSet::new();
        for node in doc.descendants() {
            if let Some(id) = node.attribute("id") {
                assert!(seen.insert(id.to_string()), "duplicate NCC id: {}", id);
            }
        }
    }

    fn meta_values<'a>(doc: &'a roxmltree::Document<'a>, name: &str) -> Vec<&'a str> {
        doc.descendants()
            .filter(|n| n.has_tag_name("meta") && n.attribute("name") == Some(name))
            .filter_map(|n| n.attribute("content"))
            .collect()
    }

    #[test]
    fn builds_valid_ncc_html_from_dtbook_sample() {
        let sample = include_str!("../../../dtbook-sample.xml");
        let parsed = parse_dtbook_document(sample).unwrap();

        let entries: Vec<NccLotEntry<'_>> = parsed
            .lots
            .iter()
            .enumerate()
            .map(|(i, lot)| {
                let stem = smil_lot_output_stem(i + 1, &lot.title_text);
                NccLotEntry {
                    lot_number: i + 1,
                    lot,
                    smil_filename: format!("{stem}.smil"),
                    entry_par_id: lot.heading_id.as_ref().map(|id| format!("par_{id}")),
                }
            })
            .collect();

        let ncc = build_ncc_html(
            &parsed.metadata,
            &parsed.lots[0].title_text,
            "Manon 22k HQ, Acapela group",
            98_765,
            &entries,
        );

        let doc = parse_xhtml(&ncc);
        assert_unique_ids(&doc);

        assert_eq!(doc.root_element().attribute("lang"), Some("fr-FR"));
        assert_eq!(
            doc.descendants()
                .find(|n| n.has_tag_name("title"))
                .and_then(|n| n.text()),
            Some("Louis Braille, mai-juin 2026")
        );

        assert_eq!(
            meta_values(&doc, "dc:identifier"),
            vec!["urn:uuid:3689402708780266596"]
        );
        assert_eq!(
            meta_values(&doc, "dc:title"),
            vec!["Louis Braille, mai-juin 2026"]
        );
        assert_eq!(meta_values(&doc, "dc:publisher"), vec!["AVH"]);
        assert_eq!(meta_values(&doc, "dc:language"), vec!["fr-FR", "pt-BR"]);
        assert_eq!(meta_values(&doc, "dc:format"), vec!["Daisy 2.02"]);
        assert_eq!(
            meta_values(&doc, "ncc:narrator"),
            vec!["Manon 22k HQ, Acapela group"]
        );
        assert_eq!(meta_values(&doc, "ncc:files"), vec!["11"]);
        assert_eq!(meta_values(&doc, "ncc:totalTime"), vec!["00:01:38.765"]);
        assert_eq!(meta_values(&doc, "ncc:depth"), vec!["1"]);
        assert_eq!(meta_values(&doc, "ncc:tocItems"), vec!["8"]);
        assert_eq!(meta_values(&doc, "ncc:pageNormal"), vec!["4"]);
        assert_eq!(meta_values(&doc, "ncc:maxPageNormal"), vec!["4"]);
        assert_eq!(meta_values(&doc, "ncc:pageFront"), vec!["0"]);
        assert_eq!(meta_values(&doc, "ncc:pageSpecial"), vec!["0"]);
        assert_eq!(meta_values(&doc, "ncc:prodNotes"), vec!["0"]);
        assert_eq!(meta_values(&doc, "ncc:sidebars"), vec!["0"]);
        assert_eq!(meta_values(&doc, "ncc:footnotes"), vec!["0"]);
        assert_eq!(meta_values(&doc, "ncc:endnotes"), vec!["0"]);

        let body = doc.descendants().find(|n| n.has_tag_name("body")).unwrap();
        let elems: Vec<_> = body.children().filter(|n| n.is_element()).collect();
        assert_eq!(elems.len(), 8);

        assert_eq!(elems[0].tag_name().name(), "h1");
        assert_eq!(elems[0].attribute("class"), Some("title"));
        assert_eq!(elems[0].attribute("id"), Some("doctitle"));
        let a0 = elems[0].children().find(|n| n.has_tag_name("a")).unwrap();
        assert_eq!(
            a0.attribute("href"),
            Some("001-Louis_Braille_mai-juin_2026.smil#par_doctitle")
        );
        assert_eq!(a0.text(), Some("Louis Braille, mai-juin 2026"));

        assert_eq!(elems[1].tag_name().name(), "span");
        assert_eq!(elems[1].attribute("class"), Some("page-normal"));
        assert_eq!(elems[1].attribute("id"), Some("pagenum_1"));
        let a1 = elems[1].children().find(|n| n.has_tag_name("a")).unwrap();
        assert_eq!(
            a1.attribute("href"),
            Some("001-Louis_Braille_mai-juin_2026.smil#par_pagenum_1")
        );
        assert_eq!(a1.text(), Some("1"));

        assert_eq!(elems[6].tag_name().name(), "h1");
        assert_eq!(elems[6].attribute("id"), Some("part_3"));
        let a6 = elems[6].children().find(|n| n.has_tag_name("a")).unwrap();
        assert_eq!(a6.attribute("href"), Some("004-Éditorial.smil#par_part_3"));
        assert_eq!(a6.text(), Some("Éditorial"));
    }

    #[test]
    fn handles_front_special_pages_deep_headings_notes_and_missing_dc_format_dedup() {
        let xml = r#"<dtbook xml:lang="en-US">
            <head>
                <meta name="dc:Format" content="OldFormat"/>
            </head>
            <book>
                <frontmatter>
                    <doctitle id="dt"><pagenum id="pf1" page="front">i</pagenum><sent id="s0">Book &amp; Title</sent></doctitle>
                </frontmatter>
                <bodymatter>
                    <h1 id="c1"><pagenum id="p10" page="normal">10</pagenum><sent id="s1">Chapter 1</sent></h1>
                    <prodnote><sent id="s2">Producer note</sent></prodnote>
                    <sidebar><sent id="s3">Sidebar</sent></sidebar>
                    <note id="n1" class="Footnote"><sent id="s4">Foot</sent></note>
                    <note id="n2" class="Endnote"><sent id="s5">End</sent></note>
                    <h4 id="c1_4"><pagenum id="ps1" page="special">S-1</pagenum><sent id="s6">Deep &lt;4&gt;</sent></h4>
                </bodymatter>
            </book>
        </dtbook>"#;

        let parsed = parse_dtbook_document(xml).unwrap();
        let entries: Vec<NccLotEntry<'_>> = parsed
            .lots
            .iter()
            .enumerate()
            .map(|(i, lot)| {
                let stem = smil_lot_output_stem(i + 1, &lot.title_text);
                NccLotEntry {
                    lot_number: i + 1,
                    lot,
                    smil_filename: format!("{stem}.smil"),
                    entry_par_id: lot.heading_id.as_ref().map(|id| format!("par_{id}")),
                }
            })
            .collect();

        let ncc = build_ncc_html(
            &parsed.metadata,
            &parsed.lots[0].title_text,
            "Rachel, Elevenlabs",
            5_000,
            &entries,
        );
        let doc = parse_xhtml(&ncc);
        assert_unique_ids(&doc);

        assert_eq!(doc.root_element().attribute("lang"), Some("en-US"));
        // Source dc:Format replaced, not duplicated; missing dc:title auto-filled
        assert_eq!(meta_values(&doc, "dc:format"), vec!["Daisy 2.02"]);
        assert_eq!(meta_values(&doc, "dc:title"), vec!["Book & Title"]);
        assert_eq!(meta_values(&doc, "ncc:narrator"), vec!["Rachel, Elevenlabs"]);
        assert_eq!(meta_values(&doc, "ncc:files"), vec!["9"]); // 2*3 + 3
        assert_eq!(meta_values(&doc, "ncc:depth"), vec!["4"]);
        assert_eq!(meta_values(&doc, "ncc:tocItems"), vec!["6"]); // 3 headings + 3 pages
        assert_eq!(meta_values(&doc, "ncc:pageFront"), vec!["1"]);
        assert_eq!(meta_values(&doc, "ncc:pageNormal"), vec!["1"]);
        assert_eq!(meta_values(&doc, "ncc:maxPageNormal"), vec!["10"]);
        assert_eq!(meta_values(&doc, "ncc:pageSpecial"), vec!["1"]);
        assert_eq!(meta_values(&doc, "ncc:prodNotes"), vec!["1"]);
        assert_eq!(meta_values(&doc, "ncc:sidebars"), vec!["1"]);
        assert_eq!(meta_values(&doc, "ncc:footnotes"), vec!["1"]);
        assert_eq!(meta_values(&doc, "ncc:endnotes"), vec!["1"]);

        let spans: Vec<_> = doc
            .descendants()
            .filter(|n| n.has_tag_name("span"))
            .collect();
        assert_eq!(spans.len(), 3);
        assert_eq!(spans[0].attribute("class"), Some("page-front"));
        assert_eq!(spans[1].attribute("class"), Some("page-normal"));
        assert_eq!(spans[2].attribute("class"), Some("page-special"));

        let h4 = doc.descendants().find(|n| n.has_tag_name("h4")).unwrap();
        assert_eq!(h4.attribute("id"), Some("c1_4"));
        let a4 = h4.children().find(|n| n.has_tag_name("a")).unwrap();
        assert_eq!(a4.text(), Some("Deep <4>"));
    }
}
