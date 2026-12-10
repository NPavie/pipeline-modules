//! Shared, engine-agnostic TTS building blocks:
//!
//! * Domain types ([`AudioFile`], [`SentenceMark`], [`SAMPLE_RATE`],
//!   [`pcm_duration_ms`], [`pcm_bytes_from_seconds`]);
//! * Input parsing (plain UTF-8 text, JSON object `{ "id": "sentence" }`,
//!   DTBook XML split into heading lots);
//! * Synchronized output generation (legacy-shaped JSON and SMIL 1.0);
//! * Cross-platform 22050 Hz mono CBR MP3 encoding via LAME.

pub mod dtbook;
pub mod engine;
pub mod input;
pub mod json;
pub mod mp3;
pub mod ncc;
pub mod smil;
pub mod types;

pub use dtbook::{
    clean_title_for_filename, looks_like_xml, lot_output_stem, parse_dtbook_document,
    parse_dtbook_lots, parse_dtbook_lots_detailed, smil_lot_output_stem, DtbookDocument, DtbookLot,
    DtbookLotItem, DtbookMetadata, LotHeadingKind, PageKind, DTBOOK_DEFAULT_DOCTITLE_ID,
    DTBOOK_DOCTITLE_TAG, DTBOOK_HEADING_TAGS, DTBOOK_ID_ATTR, DTBOOK_PAGENUM_TAG, DTBOOK_SENT_TAG,
    DTBOOK_TITLE_IGNORED_TAGS, MAX_TITLE_SLUG_CHARS,
};
pub use engine::VoiceSummary;
pub use input::{build_synthesis_jobs, parse_sentence_input, SentenceInput};
pub use json::{audio_files_to_json, audio_files_to_json_with_ids};
pub use mp3::{encode_mp3_raw, encode_pcm_to_mp3_file, temp_folder};
pub use ncc::{build_ncc_html, NccLotEntry};
pub use smil::{
    build_master_smil, escape_xml_attr, escape_xml_text, format_ncc_time, format_smil_seconds,
    lot_to_smil, lot_to_smil_with_elapsed, MasterSmilEntry, SmilLotOutput,
};
pub use types::{pcm_bytes_from_seconds, pcm_duration_ms, AudioFile, SentenceMark, SAMPLE_RATE};
