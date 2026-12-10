//! Acapela TTS synthesis, ported from the C++ project in `acapela/`.
//!
//! * Engine-agnostic modules (`dtbook`, `input`, `json`, `smil`, `mp3`, core
//!   domain types) live in [`tts_core`] and are re-exported here for backward
//!   compatibility.
//! * Pure, OS-independent Acapela logic (`batching`, `language`, `voice`,
//!   `error`) is always compiled and unit-tested on any platform.
//! * Everything touching the proprietary `libnscube` server client is compiled
//!   only on Linux, where that library exists.

pub mod batching;
pub mod error;
pub mod language;
pub mod types;
pub mod voice;

pub use tts_core::{dtbook, input, json, mp3, ncc, smil};

#[cfg(target_os = "linux")]
pub mod callbacks;
#[cfg(target_os = "linux")]
pub mod connection;
#[cfg(target_os = "linux")]
pub mod speak;
#[cfg(target_os = "linux")]
pub mod synthesize;

pub use batching::{BATCH_MAX_CHAR_SIZE, BATCH_MAX_SENTENCES};
pub use dtbook::{
    clean_title_for_filename, looks_like_xml, lot_output_stem, parse_dtbook_document,
    parse_dtbook_lots, parse_dtbook_lots_detailed, smil_lot_output_stem, DtbookDocument, DtbookLot,
    DtbookLotItem, DtbookMetadata, LotHeadingKind, PageKind, DTBOOK_HEADING_TAGS,
};
pub use error::AcapelaError;
pub use input::{build_synthesis_jobs, parse_sentence_input, SentenceInput};
pub use json::{audio_files_to_json, audio_files_to_json_with_ids};
pub use ncc::{build_ncc_html, NccLotEntry};
pub use smil::{
    build_master_smil, lot_to_smil, lot_to_smil_with_elapsed, MasterSmilEntry, SmilLotOutput,
};
pub use types::{AudioFile, SentenceMark, Synthesis};
pub use voice::Voice;

#[cfg(target_os = "linux")]
pub use connection::AcapelaConnection;
#[cfg(target_os = "linux")]
pub use speak::speak;
#[cfg(target_os = "linux")]
pub use synthesize::synthesize;
