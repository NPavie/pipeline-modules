# Development Plan — DAISY 2.02 SMIL Enhancements, `master.smil`, and `ncc.html`

## Status

Implemented — targets `--smil` (and optional `--for-html`) mode on DTBook XML inputs for both **Acapela** (Linux) and **ElevenLabs** (Windows & Linux) engines.

---

## 1. Context & Objectives

Currently, invoking `synthesize [--elevenlabs] --smil <book.xml> <output-dir>` splits a DTBook XML file into heading lots and writes `<stem>_XXX.mp3` + `<stem>_XXX.smil` for each lot.

This plan upgrades `--smil` mode so that a DTBook XML synthesis produces a near-complete **DAISY 2.02** synchronized publication set:

1. **Title extraction & filename slugging** from each lot's DTBook heading (`<doctitle>` or `<h1>`–`<h6>`), ignoring non-title inline elements.
2. **New output naming scheme** for `--smil` lots: `{XXX}-{title_text_cleaned}.mp3` and `{XXX}-{title_text_cleaned}.smil`, reflected in all audio/SMIL cross-references.
3. **Enhanced per-lot SMIL 1.0 `<head>` metadata**: `dc:format`, `ncc:totalElapsedTime`, and `title`, alongside `ncc:timeInThisSmil`.
4. **`master.smil` generation**: top-level SMIL referencing all lot SMILs in reading order with the publication title and total duration.
5. **`ncc.html` generation**: DAISY 2.02 Navigation Control Center (XHTML 1.0 Transitional) carrying Dublin Core metadata, NCC counters/narrator metadata, and the full heading + page-number (`page-front`, `page-normal`, `page-special`) navigation tree.
6. **Self-contained output & `--for-html` option**: copy the source DTBook XML into `<output-dir>`, and support a `--for-html` CLI flag that rewrites `.xml` → `.html` in SMIL `<text src="..."/>` references so an external tool's HTML conversion can replace the DTBook XML to complete the DAISY 2.02 package.

### Scope & Backward Compatibility

- Applies **only** when `--smil` is enabled on a **DTBook XML** input.
- `--for-html` only takes effect when `--smil` is active on a DTBook XML input (ignored otherwise, consistent with `--smil` on plain text / JSON).
- Plain-text inputs, JSON inputs, and DTBook XML inputs **without** `--smil` keep their current behavior and `<stem>_XXX.mp3` + `<stem>_XXX.json` naming unchanged.
- Existing `tts_core::parse_dtbook_lots` and `tts_core::lot_output_stem` remain backward-compatible for non-SMIL callers.

> **Note on notation:** XPath expressions below describe the target values from the perspective of the generated XML/SMIL documents; in implementation, these values are computed directly from the parsed DTBook AST and synthesis results prior to XML serialization.

---

## 2. Functional Specifications

### 2.1. Per-Lot Title Strings

For each lot (1-based index `XXX`), three title-derived strings are computed from the DTBook element referenced by the lot's first `<par>` (`/smil/body/seq/par[1]/text/@src`):
- **Lot 1**: the first `<doctitle>` element in lot 1.
- **Lot 2+**: the `<h1>`–`<h6>` element that opened the lot.

#### `title_text`
Extracted from the corresponding DTBook element as follows:
1. **Ignore entire subtrees** of elements whose local tag name is one of:
   - `pagenum`
   - `noteref`
   - `annoref`
   - `prodnote`
2. **Unwrap all other descendant elements** (e.g. `<sent>`, `<emphasis>`, `<strong>`, `<sup>`, `<a>`, etc.) and concatenate their text nodes in document order.
3. **Normalize whitespace**: collapse consecutive whitespace runs (spaces, tabs, newlines) to a single ASCII space and trim leading/trailing whitespace.

*Fallback:* If lot 1 has no `<doctitle>` element (or its extracted text is empty), fall back to the DTBook `<head><meta name="dc:Title">` content if present; otherwise `""`.

#### `title_text_cleaned`
Derived from `title_text` through the following deterministic pipeline:
1. Keep every Unicode alphanumeric character (`char::is_alphanumeric()`, preserving accented letters such as `é`, `è`, `É`, `à`, `ç`), ASCII hyphen `'-'`, and underscore `'_'`. Replace every other character (spaces, punctuation, quotes, slashes, etc.) with `'_'`.
2. Collapse multiple consecutive underscores (`_+`) into a single `'_'`.
3. Trim leading and trailing underscores (`trim_matches('_')`).
4. Truncate to at most **52 Unicode characters** (`chars().take(52)` — character count, **not** UTF-8 byte length, to avoid splitting multi-byte accented characters), then trim any trailing `'_'` left at the cut boundary.

#### `title_text_attribute`
`title_text` escaped for double-quoted XML attributes (`&` → `&amp;`, `<` → `&lt;`, `>` → `&gt;`, `"` → `&quot;`). For XML text nodes (such as `<title>` and `<a>` content in `ncc.html`), apply XML text escaping (`&`, `<`, `>`).

#### Example (`dtbook-sample.xml`)

| Lot | Source DTBook element | `title_text` | `title_text_cleaned` | Output stem |
|---|---|---|---|---|
| 1 | `<doctitle id="doctitle">` | `Louis Braille, mai-juin 2026` | `Louis_Braille_mai-juin_2026` | `001-Louis_Braille_mai-juin_2026` |
| 2 | `<h1 id="part_1">` | `Tarifs annuels:` | `Tarifs_annuels` | `002-Tarifs_annuels` |
| 3 | `<h1 id="part_2">` | `Pour contacter la rédaction` | `Pour_contacter_la_rédaction` | `003-Pour_contacter_la_rédaction` |
| 4 | `<h1 id="part_3">` | `Éditorial` | `Éditorial` | `004-Éditorial` |

---

### 2.2. Output File Naming Scheme (`--smil` mode)

Each lot `N` (1-based, formatted as 3-digit zero-padded `{:03}`, expanding naturally past 999) produces:
- `{XXX}-{title_text_cleaned}.mp3`
- `{XXX}-{title_text_cleaned}.smil`

*Fallback for empty cleaned title:* If `title_text_cleaned` is empty (e.g. a heading containing only punctuation or an untitled lot 1), omit the hyphen and use `{XXX}.mp3` / `{XXX}.smil` (avoiding trailing hyphens like `001-.smil`).

All references to these files inside lot SMILs (`<audio src="...">`), `master.smil` (`<ref src="...">`), and `ncc.html` (`<a href="...">`) must use this exact naming scheme (UTF-8 characters preserved in filenames, XML-attribute escaped).

For `dtbook-sample.xml`, the generated files in `<output-dir>` are:
- `dtbook-sample.xml` (copied from input, skipped if input and destination are the same path)
- `001-Louis_Braille_mai-juin_2026.mp3` & `.smil`
- `002-Tarifs_annuels.mp3` & `.smil`
- `003-Pour_contacter_la_rédaction.mp3` & `.smil`
- `004-Éditorial.mp3` & `.smil`
- `master.smil`
- `ncc.html`

### 2.2.1. `--for-html` CLI Option

To facilitate generating a DAISY 2.02 package where an external tool converts the DTBook XML into a compatible HTML document placed in `<output-dir>`:

- Add an optional `--for-html` flag accepted in any option position alongside `--smil` (for both Acapela and ElevenLabs):
  - `synthesize [--smil] [--for-html] <input-file> <output-dir>`
  - `synthesize --elevenlabs [--smil] [--for-html] <input-file> <output-dir>`
- When `--for-html` is present, replace the `.xml` extension of the DTBook filename with `.html` in every SMIL `<text src="..." />` attribute (via `Path::with_extension("html")` on the filename, so e.g. `dtbook-sample.xml` → `dtbook-sample.html` and `my.book.XML` → `my.book.html`):
  - Without `--for-html`: `<text id="text_pagenum_2" src="dtbook-sample.xml#pagenum_2" />`
  - With `--for-html`: `<text id="text_pagenum_2" src="dtbook-sample.html#pagenum_2" />`
- When `--smil` is not set (or input is plain text / JSON), `--for-html` is ignored.
- `ncc:files` remains `2 * N + 3` in both modes (accounting for the single text content document, whether `.xml` or its `.html` replacement).

---

### 2.3. Duration Formatting & Cumulative Elapsed Time

- **Clock format (`format_ncc_time`)**: `hh:mm:ss.mmm` (expanding to `hhh:mm:ss.mmm` at ≥ 100 hours), i.e. Rust format `"{:02}:{:02}:{:02}.{:03}"`.
  - `0 ms` → `"00:00:00.000"` (update from current `"0:00:00.000"` single-digit hour format in `tts-core::smil::format_ncc_time`).
  - `3_975 ms` → `"00:00:03.975"`.
  - `360_000_000 ms` (100 h) → `"100:00:00.000"`.
- **Single source of truth for lot duration**: Each lot's `duration_ms` is the exact `last_ms` value written to `ncc:timeInThisSmil` and `<seq dur="...">` (the final sentence mark's end timestamp in ms, or `0` for an empty lot).
- **Cumulative elapsed time**:
  - Lot 1 (`i = 0`): `elapsed_time_ms = 0` → `00:00:00.000`.
  - Lot `i > 0`: `elapsed_time_ms[i] = elapsed_time_ms[i - 1] + duration_ms[i - 1]`.
- **Total publication duration** (used by `master.smil` `ncc:timeInThisSmil` and `ncc.html` `ncc:totalTime`):
  - `total_duration_ms = elapsed_time_ms[last] + duration_ms[last]` (or `0` if there are no lots).

---

### 2.4. Per-Lot SMIL 1.0 Enhancements

Each lot's `.smil` `<head>` is updated to include:

```xml
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE smil PUBLIC "-//W3C//DTD SMIL 1.0//EN" "SMIL10.dtd">
<smil>
    <head>
        <meta name="dc:format" content="Daisy 2.02" />
        <meta name="title" content="{title_text_attribute}" />
        <meta name="ncc:timeInThisSmil" content="{format_ncc_time(duration_ms)}" />
        <meta name="ncc:totalElapsedTime" content="{format_ncc_time(elapsed_time_ms)}" />
        <layout>
            <region id="txtView" />
        </layout>
    </head>
    <body>
        <seq dur="{format_smil_seconds(duration_ms)}">
            <!-- par_{heading_id}, par_{sent_id}, par_{pagenum_id} ... -->
        </seq>
    </body>
</smil>
```

Notes:
- Unify both per-lot SMILs and `master.smil` on the XML prolog `<?xml version="1.0" encoding="UTF-8"?>` and public DOCTYPE `<!DOCTYPE smil PUBLIC "-//W3C//DTD SMIL 1.0//EN" "SMIL10.dtd">`.
- `<par>`, `<text>`, and `<audio>` IDs reuse the source DTBook element IDs (`par_{id}`, `text_{id}`, `audio_{id}`), as already implemented in `crates/tts-core/src/smil.rs` (commit `ef353d0`).
- Every `<audio src="...">` points to `{XXX}-{title_text_cleaned}.mp3`.
- Every `<text src="...">` points to `{dtbook_filename}#{id}` (or `{dtbook_stem}.html#{id}` when `--for-html` is passed).
- For lot 1, `ncc:totalElapsedTime` is `"00:00:00.000"`.

---

### 2.5. `master.smil` Specification

Written to `<output-dir>/master.smil` after all lots have been synthesized.

#### Rules
- `<head>`:
  - `<meta name="dc:format" content="Daisy 2.02" />`
  - `<meta name="dc:title" content="{lot_1.title_text_attribute}" />` (reuses lot 1's `title_text_attribute`, assumed to be the document's first `<doctitle>`, with fallback to DTBook `dc:Title` meta).
  - `<meta name="ncc:timeInThisSmil" content="{format_ncc_time(total_duration_ms)}" />`
  - `<layout><region id="txtView" /></layout>`
- `<body>`:
  - One `<ref ... />` per generated lot SMIL, in synthesis / document order:
    ```xml
    <ref title="{title_text_attribute}" src="{smil_filename}#par_{heading_id}" id="smil_{XXX}" />
    ```
  - *Edge case (heading without `id`):* If a lot has `heading_id == None` (so no heading `<par>` was emitted in that lot's SMIL), emit a warning to `stderr` and link to the lot's first emitted `<par>` ID if one exists, otherwise omit the `#fragment` (`src="{smil_filename}"`) to avoid a dangling fragment reference.

#### Example (`dtbook-sample.xml`)

```xml
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE smil PUBLIC "-//W3C//DTD SMIL 1.0//EN" "SMIL10.dtd">
<smil>
    <head>
        <meta name="dc:format" content="Daisy 2.02" />
        <meta name="dc:title" content="Louis Braille, mai-juin 2026" />
        <meta name="ncc:timeInThisSmil" content="{total_duration}" />
        <layout>
            <region id="txtView" />
        </layout>
    </head>
    <body>
        <ref title="Louis Braille, mai-juin 2026" src="001-Louis_Braille_mai-juin_2026.smil#par_doctitle" id="smil_001" />
        <ref title="Tarifs annuels:" src="002-Tarifs_annuels.smil#par_part_1" id="smil_002" />
        <ref title="Pour contacter la rédaction" src="003-Pour_contacter_la_rédaction.smil#par_part_2" id="smil_003" />
        <ref title="Éditorial" src="004-Éditorial.smil#par_part_3" id="smil_004" />
    </body>
</smil>
```

*(Corrected from the original draft where lot 3 had `#part_2` instead of `#par_part_2`.)*

---

### 2.6. `ncc.html` Specification (DAISY 2.02 Navigation Control Center)

Written to `<output-dir>/ncc.html` after all lots have been synthesized. Must be well-formed XHTML 1.0 Transitional (`<?xml version="1.0" encoding="UTF-8"?>`).

#### Document Root & Language
```html
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE html PUBLIC "-//W3C//DTD XHTML 1.0 Transitional//EN" "xhtml1-transitional.dtd">
<html xmlns="http://www.w3.org/1999/xhtml" lang="{lang}">
```
- `{lang}` derivation: preserve the complete language tag including any region subtag from `<dtbook xml:lang="...">` (e.g. `fr-FR`), falling back to the first `dc:Language` meta in `<head>`, falling back to `"fr"` if neither is present.

#### `<head>` Metadata Rules

1. `<title>{escaped_doc_title}</title>` — XML text-escaped lot 1 `title_text` (fallback: DTBook `dc:Title`).
2. `<meta http-equiv="content-type" content="text/html; charset=UTF-8" />`
3. **Dublin Core (`dc:*`) pass-through**:
   - Collect every `<meta name="..." content="..."/>` inside DTBook `<head>` whose `name` starts with `dc:` (case-insensitive).
   - Preserve document order and repeated entries (e.g. multiple `dc:Language` tags).
   - Convert `name` to ASCII lowercase (`dc:Title` → `dc:title`, `dc:Identifier` → `dc:identifier`, `dc:Rights` → `dc:rights`, etc.) and XML-escape `content`.
   - Always emit `<meta name="dc:format" content="Daisy 2.02" />` exactly once (skip any source `dc:format` from the DTBook so it is not duplicated).
   - If the DTBook had no `dc:Title`, emit `<meta name="dc:title" content="{lot_1.title_text_attribute}" />` as fallback.
4. **NCC metadata tags**:

| Meta `name` | Value / Computation |
|---|---|
| `ncc:setInfo` | `"1 of 1"` |
| `ncc:narrator` | `"{voice_display_name}, {provider}"` (see Section 2.7) |
| `ncc:multimediaType` | `"audioFullText"` |
| `ncc:charset` | `"utf-8"` |
| `ncc:files` | Total publication files: `N` lot `.smil` + `1` `master.smil` + `N` lot `.mp3` + `1` source DTBook `.xml` + `1` `ncc.html` = `2 * N + 3` |
| `ncc:totalTime` | Exact same string as `master.smil`'s `ncc:timeInThisSmil` (`format_ncc_time(total_duration_ms)`) |
| `ncc:depth` | Maximum heading level (`1`–`6`) found among `<h1>`–`<h6>` in the DTBook; minimum `"1"` when only `<doctitle>` exists |
| `ncc:tocItems` | Total number of navigation entries emitted in `ncc.html` `<body>` (all headings including `<h1 class="title">` + all page `<span>` entries: `page-front`, `page-normal`, `page-special`) |
| `ncc:pageNormal` | Count of `<pagenum>` entries emitted with `page="normal"` (default when the `page` attribute is absent) |
| `ncc:maxPageNormal` | Maximum numeric value among normal `<pagenum>` entries (falling back to `ncc:pageNormal` if non-numeric; `"0"` if none) |
| `ncc:pageFront` | Count of `<pagenum>` entries emitted with `page="front"` |
| `ncc:pageSpecial` | Count of `<pagenum>` entries emitted with `page="special"` |
| `ncc:prodNotes` | Count of `<prodnote>` elements in the DTBook (local tag name) |
| `ncc:sidebars` | Count of `<sidebar>` elements in the DTBook (local tag name) |
| `ncc:footnotes` | Count of `<note>` elements in the DTBook whose `class` attribute contains `"Footnote"` |
| `ncc:endnotes` | Count of `<note>` elements in the DTBook whose `class` attribute contains `"Endnote"` |

> **Counting accuracy:** Document-level counts (`prodnote`, `sidebar`, `note` with `Footnote`/`Endnote`) must scan all descendants of `<book>` (not stopping at `<sent>` boundaries) so inline `<prodnote>` or nested notes are never missed.

#### `<body>` Navigation Entries Rules

Entries are emitted in lot / document order:

1. **Lot 1 title (`doctitle`)**:
   ```html
   <h1 class="title" id="{doctitle_id}"><a href="{smil_filename}#par_{doctitle_id}">{escaped_title_text}</a></h1>
   ```
   (Always emitted first in `<body>`, as required by DAISY 2.02.)
2. **Lot 2+ headings (`h1`–`h6`)**:
   ```html
   <h{level} id="{heading_id}"><a href="{smil_filename}#par_{heading_id}">{escaped_title_text}</a></h{level}>
   ```
   where `{level}` matches the DTBook heading tag (`1` for `h1` … `6` for `h6`).
   *(Edge case: if a heading had no `id` in the DTBook, omit `id="..."` or synthesize an NCC-local ID like `heading_{XXX}` and point `href` to the same target used by `master.smil`.)*
3. **Page numbers (`<pagenum id="...">`)**:
   For each `<pagenum>` in the lot, in document order, map its DTBook `page` attribute (case-insensitive) to the XHTML class:
   - `page="front"` → `class="page-front"`
   - `page="special"` → `class="page-special"`
   - `page="normal"` or absent → `class="page-normal"`

   ```html
   <span class="{page_class}" id="{pagenum_id}"><a href="{smil_filename}#par_{pagenum_id}">{escaped_pagenum_text}</a></span>
   ```
   where `{pagenum_text}` is the normalized text content of the `<pagenum>` element (e.g. `"i"`, `"1"`, `"2"`, `"A-1"`).

#### Example (`dtbook-sample.xml`)

```html
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE html PUBLIC "-//W3C//DTD XHTML 1.0 Transitional//EN" "xhtml1-transitional.dtd">
<html xmlns="http://www.w3.org/1999/xhtml" lang="fr-FR">
<head>
    <title>Louis Braille, mai-juin 2026</title>
    <meta http-equiv="content-type" content="text/html; charset=UTF-8" />
    <meta name="dc:identifier" content="urn:uuid:3689402708780266596" />
    <meta name="dc:title" content="Louis Braille, mai-juin 2026" />
    <meta name="dc:publisher" content="AVH" />
    <meta name="dc:creator" content="Collectif sous la direction de Françoise Magna (directrice de publication) et Pascale Isel (superviseure)." />
    <meta name="dc:date" content="2026-11-27" />
    <meta name="dc:description" content="Édité depuis 1929, le Louis Braille rend compte des actions menées par l’association Valentin Haüy. La revue s’intéresse à la situation sociale, professionnelle et l’autonomie des aveugles et malvoyants en France, en Europe et dans le monde. Elle annonce également les nouveaux articles en vente au Service du matériel spécialisé. Par ailleurs, elle présente les nouveaux livres audios et en braille disponibles à la médiathèque Valentin Haüy." />
    <meta name="dc:source" content="urn:isbn:2650—4545" />
    <meta name="dc:language" content="fr-FR" />
    <meta name="dc:language" content="pt-BR" />
    <meta name="dc:rights" content="Cette adaptation est réalisée et diffusée par l’Association Valentin Haüy dans le cadre de l’exception au droit d’auteur en faveur des personnes en situation de handicap prévue aux articles L. 122-5, L. 122-5-1 et L. 122-5-2 et R. 122-13 à 22 du code de la propriété intellectuelle. Cette adaptation ne peut être utilisée que par la personne qui l’a empruntée et ne doit en aucune manière être transmise à un tiers de quelque façon que ce soit. Ce livre vous est lu par les voix d’Acapela Group." />
    <meta name="dc:format" content="Daisy 2.02" />
    <meta name="ncc:setInfo" content="1 of 1" />
    <meta name="ncc:narrator" content="{voice_name}" />
    <meta name="ncc:multimediaType" content="audioFullText" />
    <meta name="ncc:charset" content="utf-8" />
    <meta name="ncc:files" content="11" />
    <meta name="ncc:totalTime" content="{total_duration}" />
    <meta name="ncc:depth" content="1" />
    <meta name="ncc:tocItems" content="8" />
    <meta name="ncc:pageNormal" content="4" />
    <meta name="ncc:maxPageNormal" content="4" />
    <meta name="ncc:pageFront" content="0" />
    <meta name="ncc:pageSpecial" content="0" />
    <meta name="ncc:prodNotes" content="0" />
    <meta name="ncc:sidebars" content="0" />
    <meta name="ncc:footnotes" content="0" />
    <meta name="ncc:endnotes" content="0" />
</head>
<body>
    <h1 class="title" id="doctitle"><a href="001-Louis_Braille_mai-juin_2026.smil#par_doctitle">Louis Braille, mai-juin 2026</a></h1>
    <span class="page-normal" id="pagenum_1"><a href="001-Louis_Braille_mai-juin_2026.smil#par_pagenum_1">1</a></span>
    <h1 id="part_1"><a href="002-Tarifs_annuels.smil#par_part_1">Tarifs annuels:</a></h1>
    <span class="page-normal" id="pagenum_2"><a href="002-Tarifs_annuels.smil#par_pagenum_2">2</a></span>
    <h1 id="part_2"><a href="003-Pour_contacter_la_rédaction.smil#par_part_2">Pour contacter la rédaction</a></h1>
    <span class="page-normal" id="pagenum_3"><a href="003-Pour_contacter_la_rédaction.smil#par_pagenum_3">3</a></span>
    <h1 id="part_3"><a href="004-Éditorial.smil#par_part_3">Éditorial</a></h1>
    <span class="page-normal" id="pagenum_4"><a href="004-Éditorial.smil#par_pagenum_4">4</a></span>
</body>
</html>
```

*(Corrected from the original draft: removed stray `"/>` on `dc:description`, added `dc:identifier` and `dc:rights` per the `dc:*` pass-through rule, and added `ncc:endnotes` to `<head>`.)*

---

### 2.7. Narrator Name Resolution (`ncc:narrator`)

Format: `"{voice_name}, {provider}"`

- **Acapela**:
  - `NSC_FINDVOICE_DATA` in `crates/nscube-sys/src/lib.rs` already defines `cDisplayName: [c_char; 255]` alongside `cVoiceName` and `cSpeakerName`.
  - Expose `pub display_name: String` on `acapela::Voice` populated directly from `raw.cDisplayName` (falling back to `raw.cVoiceName` only when `cDisplayName` is empty — no custom name-rewriting callback).
  - Add `Voice::narrator_label(&self) -> String` returning `format!("{}, Acapela group", self.display_name)`.
- **ElevenLabs**:
  - `ElevenLabsConfig` currently stores only `voice_id` (`ELEVENLABS_VOICE`).
  - Add a voice-name lookup method in `crates/elevenlabs` (on `ElevenLabsTransport` + `SdkClient`, exposed as `elevenlabs::get_voice_name(api_key, voice_id)`): query the single voice endpoint if available in `elevenlabs-rust-sdk = "1.0.0"`, otherwise look up `voice_id` in `list_voices()`.
  - Call once per CLI invocation when `--smil` is active on a DTBook XML file. On network/lookup failure, log a warning to stderr and fall back to `voice_id` rather than aborting synthesis.
  - Format as `"{voice_name}, Elevenlabs"`.

---

## 3. Architecture & Codebase Impact

### 3.1. `crates/tts-core/src/dtbook.rs`

1. **Extend `DtbookLotItem::PageNum` with text & page kind**:
   ```rust
   #[derive(Debug, Clone, Copy, PartialEq, Eq)]
   pub enum PageKind {
       Front,
       Normal,
       Special,
   }

   pub enum DtbookLotItem {
       Sentence { id: String, sentence_index: usize },
       PageNum { id: String, text: String, kind: PageKind },
   }
   ```
   Populate `text` with `element_text(node)` and `kind` from the element's `page` attribute (`"front"` → `Front`, `"special"` → `Special`, default `Normal`) in both the direct `<pagenum>` branch and `collect_descendant_pagenums` (for `<pagenum>` nested inside `<sent>`).

2. **Add heading kind & title text to `DtbookLot`**:
   ```rust
   #[derive(Debug, Clone, Copy, PartialEq, Eq)]
   pub enum LotHeadingKind {
       DocTitle,
       Heading(u8), // 1..=6
   }

   pub struct DtbookLot {
       pub input: SentenceInput,
       pub heading_id: Option<String>,
       pub heading_kind: LotHeadingKind,
       pub title_text: String,
       pub items: Vec<DtbookLotItem>,
   }
   ```
   - Add `extract_heading_title_text(node: roxmltree::Node) -> String`: recursive traversal skipping `pagenum`, `noteref`, `annoref`, `prodnote` subtrees, collecting text from all other descendants, then applying `normalize_text`.
   - For lot 1, capture `title_text` when the first `<doctitle>` is encountered (falling back to `<head><meta name="dc:Title">` if absent/empty).
   - For lot 2+, capture `heading_kind = LotHeadingKind::Heading(level)` (`1..=6`) and `title_text = extract_heading_title_text(child)` on the `<h1>`–`<h6>` element.

3. **Add title-cleaning & SMIL stem helpers**:
   - `pub const MAX_TITLE_SLUG_CHARS: usize = 52;`
   - `pub fn clean_title_for_filename(title: &str) -> String`
   - `pub fn smil_lot_output_stem(lot_number: usize, title_text: &str) -> String`
     Returns `format!("{:03}-{}", lot_number, cleaned)` when `!cleaned.is_empty()`, else `format!("{:03}", lot_number)`.

4. **Add document-level metadata & `parse_dtbook_document`**:
   ```rust
   #[derive(Debug, Clone, PartialEq, Eq)]
   pub struct DtbookMetadata {
       /// Complete language tag (including subtag, e.g. `"fr-FR"`) from `<dtbook xml:lang>` or first `dc:Language`.
       pub lang: Option<String>,
       /// All `dc:*` `<meta>` tags from `<head>` in document order, with lowercased `name`.
       pub dc_metas: Vec<(String, String)>,
       /// Maximum heading depth (`1..=6`), minimum `1`.
       pub max_heading_depth: u8,
       pub prodnotes_count: usize,
       pub sidebars_count: usize,
       pub footnotes_count: usize,
       pub endnotes_count: usize,
   }

   #[derive(Debug, Clone, PartialEq, Eq)]
   pub struct DtbookDocument {
       pub metadata: DtbookMetadata,
       pub lots: Vec<DtbookLot>,
   }

   pub fn parse_dtbook_document(content: &str) -> Result<DtbookDocument, String>
   ```
   - `parse_dtbook_lots_detailed(content)` delegates to `parse_dtbook_document(content).map(|d| d.lots)` to preserve existing callers.
   - Compute `prodnotes_count`, `sidebars_count`, `footnotes_count`, `endnotes_count`, and `max_heading_depth` via a clean pass over `doc.descendants()` so elements inside `<sent>` or nested blocks are always counted.

### 3.2. `crates/tts-core/src/smil.rs`

1. **Clock formatting**:
   - Update `format_ncc_time(ms: i64) -> String` to `format!("{:02}:{:02}:{:02}.{:03}", hours, mins, secs, millis)`.
2. **XML escaping helpers**:
   - Make `escape_xml_attr(value: &str) -> String` `pub(crate)` (or `pub`) and add `escape_xml_text(value: &str) -> String` (`&`, `<`, `>`), shared with `ncc.rs`.
3. **Per-lot SMIL generation**:
   - Add a `SmilLotOutput` struct (or `lot_to_smil_with_elapsed`):
     ```rust
     pub struct SmilLotOutput {
         pub xml: String,
         /// Exact SMIL duration in ms (`last_ms`, matching `ncc:timeInThisSmil` and `<seq dur>`).
         pub duration_ms: i64,
         /// Fragment target ID of the first `<par>` for `master.smil` / `ncc.html`
         /// (normally `Some("par_{heading_id}")`, falling back to first item's `par_{id}` if heading has no id).
         pub entry_par_id: Option<String>,
     }
     ```
   - Emit `<meta name="dc:format" content="Daisy 2.02" />`, `<meta name="title" content="..." />`, `<meta name="ncc:timeInThisSmil" content="..." />`, and `<meta name="ncc:totalElapsedTime" content="..." />` in `<head>`.
   - Keep `lot_to_smil(audio, lot, dtbook_filename, audio_filename)` as a thin wrapper passing `elapsed_time_ms = 0` if backward compatibility is useful, or update callers directly across the workspace.
4. **`master.smil` generator**:
   ```rust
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

   pub fn build_master_smil(
       doc_title: &str,
       total_duration_ms: i64,
       entries: &[MasterSmilEntry],
   ) -> String
   ```
5. **Fix pre-existing test drift**:
   - Update unit tests in `crates/tts-core/src/smil.rs` (lines 250–373) where assertions still expect `par_heading` / `par_1` / `par_page_1` from before commit `ef353d0` (now `par_{id}` / `text_{id}` / `audio_{id}`).

### 3.3. `crates/tts-core/src/ncc.rs` *(new module)*

Create a dedicated module for DAISY 2.02 `ncc.html` generation, re-exported from `crates/tts-core/src/lib.rs` (and `crates/acapela/src/lib.rs`):

```rust
pub struct NccLotEntry<'a> {
    pub lot: &'a DtbookLot,
    pub smil_filename: String,
    pub entry_par_id: Option<String>,
}

pub fn build_ncc_html(
    metadata: &DtbookMetadata,
    doc_title: &str,
    narrator: &str,
    total_duration_ms: i64,
    lots: &[NccLotEntry<'_>],
) -> String
```

Responsibilities:
- Determine `lang` attribute on `<html>` (complete language tag from `metadata.lang`, e.g. `"fr-FR"`, default `"fr"`).
- Compute `ncc:files = 2 * lots.len() + 3`.
- Build `<body>` entries in lot/document order, emitting `class="page-front"` / `class="page-normal"` / `class="page-special"` per `PageKind` while counting `toc_items`, `page_front`, `page_normal`, `page_special`, and `max_page_normal` (guaranteeing head counters always match emitted `<body>` nodes).
- Emit `dc:*` metas (lowercased, deduplicating/forcing `dc:format = "Daisy 2.02"` and ensuring `dc:title` is present), followed by all `ncc:*` metas.

### 3.4. `crates/acapela` & `crates/elevenlabs`

- **`crates/acapela/src/voice.rs`**:
  - Add `pub display_name: String` populated from `cstr_to_string(&raw.cDisplayName)` (falling back to `name` when empty).
  - Add `pub fn narrator_label(&self) -> String`.
- **`crates/elevenlabs/src/client.rs` & `synthesize.rs`**:
  - Add `get_voice_name(&self, voice_id: &str)` to `ElevenLabsTransport` and `SdkClient`, plus top-level `pub async fn get_voice_name(api_key: &str, voice_id: &str) -> Result<String, ElevenLabsError>`.
  - Add `pub fn narrator_label(voice_name: &str) -> String` → `format!("{}, Elevenlabs", voice_name)`.
  - Fix drifted test assertion in `crates/elevenlabs/src/synthesize.rs` line 303 (`par_page_1` → `par_p_2`).

### 3.5. `crates/synthesize/src/main.rs`

1. **CLI parsing (`--for-html`)**:
   - Extend `parse_synthesis_args` and `CliCommand::{AcapelaSynthesize, ElevenLabsSynthesize}` with `for_html: bool` (accepted in any option position alongside `--smil`, before `--`).
   - Add a pure helper `smil_text_filename(dtbook_filename: &str, for_html: bool) -> String` returning `dtbook_filename` when `for_html == false`, or replacing the extension with `.html` (via `Path::new(dtbook_filename).with_extension("html")`) when `for_html == true`.
2. **`PreparedJobs` / `prepare_jobs`**:
   - When `is_dtbook && smil`:
     - Call `parse_dtbook_document(&content)`.
     - Emit a warning to `stderr` for any lot whose `heading_id` is `None`.
     - Store `dtbook_metadata: Option<DtbookMetadata>` and `smil_text_filename: String` (computed with `for_html`) on `PreparedJobs`.
     - Compute each job's base name via `smil_lot_output_stem(index + 1, &lot.title_text)` instead of `lot_output_stem(&base_name, index + 1)`.
     - Copy the source DTBook XML into `output_dir.join(&dtbook_filename)` (skipping copy when input and destination resolve to the same canonical path).
3. **Memory-safe sequential SMIL synthesis & post-pass**:
   - **Important:** `AudioFile` owns the raw PCM buffer (`audio_data: Vec<u8>`), which can be tens of megabytes per chapter. Do **not** hold all lots' `AudioFile` structs in memory across a full audiobook.
   - Instead, as each lot completes synthesis:
     1. Write `{stem}.mp3` (already done by the engine).
     2. Generate `{stem}.smil` using `prepared.smil_text_filename` and the current `running_elapsed_ms` via `lot_to_smil_with_elapsed(...)`, and write it immediately.
     3. Advance `running_elapsed_ms += smil_out.duration_ms`.
     4. Record only the lightweight summary (`MasterSmilEntry` / `NccLotEntry`) and drop `AudioFile` (freeing `audio_data`).
   - After the loop finishes (all lots succeeded), write:
     - `<output-dir>/master.smil` using `build_master_smil(...)`
     - `<output-dir>/ncc.html` using `build_ncc_html(...)`
4. **Narrator resolution**:
   - In `run_acapela_synthesize`: `let narrator = voice.narrator_label();`
   - In `run_elevenlabs_synthesize`: if `prepared.dtbook_metadata.is_some()`, resolve voice name once via `rt.block_on(elevenlabs::get_voice_name(&cfg.api_key, &cfg.voice_id))` (fallback to `&cfg.voice_id` with stderr warning on error) and compute `elevenlabs::narrator_label(&voice_name)`.
5. **CLI help & docs**:
   - Update `usage_text()` in `crates/synthesize/src/main.rs`, `README.md`, and `AGENTS.md` to document `--for-html` and the new `{XXX}-{title}.mp3`/`.smil`, `master.smil`, `ncc.html`, and DTBook XML copy outputs.

---

## 4. Implementation Phases

- [x] **Phase 1 — DTBook parsing & title utilities (`crates/tts-core/src/dtbook.rs`)**
  - Add `PageKind`, `LotHeadingKind`, `DtbookMetadata`, `DtbookDocument`, `parse_dtbook_document`.
  - Add `text` and `kind` (`Front`/`Normal`/`Special`) to `DtbookLotItem::PageNum`.
  - Implement `extract_heading_title_text`, `clean_title_for_filename`, `smil_lot_output_stem`.
  - Add comprehensive unit tests (including parsing `dtbook-sample.xml`).
- [x] **Phase 2 — Enhanced SMIL & `master.smil` (`crates/tts-core/src/smil.rs`)**
  - Unify XML prolog (`UTF-8`) and public DOCTYPE (`SMIL10.dtd`).
  - Update `format_ncc_time` to `hh:mm:ss.mmm` (`00:00:00.000`).
  - Add `dc:format`, `title`, `ncc:totalElapsedTime` to per-lot SMIL `<head>` and return `SmilLotOutput`.
  - Implement `build_master_smil`.
  - Fix drifted `par_*` unit tests and add new unit tests.
- [x] **Phase 3 — `ncc.html` generator (`crates/tts-core/src/ncc.rs`)**
  - Implement `build_ncc_html` with full-tag `lang`, `dc:*` pass-through, `ncc:*` counters (`pageFront`, `pageNormal`, `maxPageNormal`, `pageSpecial`, etc.), and `<body>` heading/page entries (`page-front`, `page-normal`, `page-special`).
  - Export from `tts-core` and `acapela`.
  - Add unit tests verifying XML/XHTML well-formedness and exact metadata/body output on `dtbook-sample.xml`.
- [x] **Phase 4 — Narrator resolution (`crates/acapela`, `crates/elevenlabs`)**
  - Expose `Voice::display_name` (from `cDisplayName`) and `narrator_label()` in `acapela`.
  - Add `get_voice_name` and `narrator_label()` in `elevenlabs`; fix drifted `synthesize.rs` test.
- [x] **Phase 5 — CLI pipeline integration (`crates/synthesize/src/main.rs`)**
  - Add `--for-html` flag parsing and `smil_text_filename` helper (`.xml` → `.html`).
  - Switch DTBook `--smil` mode to `parse_dtbook_document`, `{XXX}-{title_text_cleaned}` stems, and copy the source DTBook XML into `<output-dir>`.
  - Emit a `stderr` warning when any heading lacks an `id` attribute.
  - Accumulate `running_elapsed_ms` across lots without retaining PCM buffers.
  - Write `master.smil` and `ncc.html` at the end of synthesis for both Acapela and ElevenLabs paths.
- [x] **Phase 6 — End-to-end tests & documentation**
  - Add mocked multi-lot DTBook → `{XXX}-{title}.mp3`/`.smil` + `master.smil` + `ncc.html` end-to-end test in `crates/elevenlabs/src/synthesize.rs` (including `h1`–`h6`, `pagenum` front/normal/special, `prodnote`, `sidebar`, `Footnote`, `Endnote`, and `--for-html`).
  - Add CLI parsing tests for `--for-html` in `crates/synthesize/src/main.rs`.
  - Update `README.md`, `AGENTS.md`, and CLI help text.

---

## 5. Resolved Design Decisions

All design decisions have been confirmed and folded into Sections 2–4 above:

1. **Copy DTBook XML into `<output-dir>`**: Yes — copy the source DTBook XML into `<output-dir>` in `--smil` mode (skip if source and destination are the same file).
2. **SMIL XML prolog & DOCTYPE**: Yes — unify both per-lot SMILs and `master.smil` on `<?xml version="1.0" encoding="UTF-8"?>` and `<!DOCTYPE smil PUBLIC "-//W3C//DTD SMIL 1.0//EN" "SMIL10.dtd">`.
3. **Acapela `cDisplayName`**: Use `raw.cDisplayName` directly (fallback to `raw.cVoiceName` only if empty) without any extra formatting callback.
4. **Front & special `<pagenum>` support**: Handle `page="front"` (`class="page-front"`, `ncc:pageFront`), `page="special"` (`class="page-special"`, `ncc:pageSpecial`), and `page="normal"`/default (`class="page-normal"`, `ncc:pageNormal`, `ncc:maxPageNormal`).
5. **Headings without `id`**: Link to the lot's first emitted `<par>` (or `{smil_filename}` without fragment if empty) **and** print a warning to `stderr`.
6. **HTML `lang` attribute**: Keep the full language tag including any subtag (e.g. `fr-FR`).
7. **`--for-html` flag**: Replace `.xml` with `.html` in SMIL `<text src="..."/>` attributes when `--for-html` is passed with `--smil`.

---

## 6. Verification & Test Plan

- **Offline unit tests (`cargo test --workspace`)**:
  - `dtbook`:
    - `title_text` ignores `pagenum`, `noteref`, `annoref`, `prodnote` subtrees and unwraps `sent`, `emphasis`, `sup`, `a`, etc.
    - `title_text_cleaned` preserves accents (`é`, `è`, `É`, `ç`), hyphens, underscores; replaces other characters with `_`; collapses `__+`; trims leading/trailing `_`; truncates at **52 Unicode chars** (verified with multi-byte accented characters at the boundary); handles empty titles gracefully.
    - `parse_dtbook_document` on `dtbook-sample.xml` extracts all `dc:*` metas (preserving both `dc:language` entries), `lang = "fr-FR"`, `max_heading_depth = 1`, 4 lots with expected titles/stems, and `<pagenum>` texts `"1"`..`"4"` with `PageKind::Normal`.
    - `<pagenum page="front">`, `<pagenum page="special">`, and `<pagenum page="normal">` / default are parsed to the corresponding `PageKind` variants.
    - Document counters accurately count `prodnote`, `sidebar`, `note[@class contains "Footnote"]`, `note[@class contains "Endnote"]` (including nested occurrences) and `max_heading_depth` up to `6`.
  - `smil`:
    - `format_ncc_time` produces `00:00:00.000`, `00:00:03.975`, `01:01:01.005`, `100:00:00.000`.
    - Per-lot SMIL starts with `<?xml version="1.0" encoding="UTF-8"?>` and `<!DOCTYPE smil PUBLIC "-//W3C//DTD SMIL 1.0//EN" "SMIL10.dtd">`, parses cleanly with `roxmltree`, has unique IDs, contains `dc:format`, `title` (XML-escaped), `ncc:timeInThisSmil`, `ncc:totalElapsedTime`, references `{XXX}-{title}.mp3`, and uses `.html` in `<text src="..."/>` when the HTML filename is supplied (`--for-html`).
    - `master.smil` parses cleanly, has correct `dc:title`, `ncc:timeInThisSmil` equal to the sum of lot durations, and `<ref>` entries in order with `id="smil_001"`..`smil_00N` (plus fallback `entry_par_id` when a heading lacks `id`).
  - `ncc`:
    - `ncc.html` parses as well-formed XML via `roxmltree` (`allow_dtd: true`), preserves full `lang="fr-FR"`, has unique IDs, lowercased `dc:*` metas, single `dc:format="Daisy 2.02"`, accurate `ncc:files` (`2*N + 3`), `ncc:totalTime`, `ncc:depth`, `ncc:tocItems`, `ncc:pageFront`, `ncc:pageNormal`, `ncc:maxPageNormal`, `ncc:pageSpecial`, `ncc:prodNotes`, `ncc:sidebars`, `ncc:footnotes`, `ncc:endnotes`, and properly escaped `<h1 class="title">`, `<h1..h6>`, and `<span class="page-front|page-normal|page-special">` entries matching SMIL `#par_*` IDs.
  - `synthesize`:
    - CLI parsing tests for `--for-html` in all positions (with `--smil`, with `--elevenlabs`, after `--`) and `smil_text_filename` extension replacement (`dtbook-sample.xml` → `dtbook-sample.html`, `book.XML` → `book.html`).
  - `elevenlabs`:
    - Mocked transport test for `get_voice_name` + full multi-lot DTBook end-to-end test verifying generated MP3s, lot SMILs, `master.smil`, and `ncc.html` cross-references.
- **Manual / Integration acceptance checks**:
  - Run `synthesize --elevenlabs --smil dtbook-sample.xml out` and `synthesize --elevenlabs --smil --for-html dtbook-sample.xml out-html` (Windows/Linux), plus `synthesize --smil [--for-html] dtbook-sample.xml out` (Linux with Acapela), and inspect all generated files (`dtbook-sample.xml`, `001-*`..`004-*`, `master.smil`, `ncc.html`).
  - Validate the output directory (with the converted `.html` when using `--for-html`) in a DAISY 2.02 reader or validator (e.g. Thorium / EasyReader / DAISY Pipeline validator) to confirm full playback, heading navigation, page navigation, and elapsed-time reporting.
