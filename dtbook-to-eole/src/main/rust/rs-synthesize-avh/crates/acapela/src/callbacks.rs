//! C callback trampolines — ports of `CallBackSpeechEvent`, `CallBackSpeechData`,
//! `AudioFileSpeechEvent` and `AudioFileSpeechData` from acapela.cpp.
//!
//! ## Safety model
//!
//! `nscExecChannel` is synchronous: it invokes the callbacks on the calling
//! thread before returning. The safe wrapper passes `&mut Collector` (cast to
//! `*mut c_void`) as `pAppInstanceData` for the duration of the call, and the
//! collector outlives the call. There is therefore no concurrent access; the
//! trampolines only dereference the pointer the wrapper itself just passed.
//! Keeping this sound requires that:
//!
//! 1. a collector pointer is only ever passed to one `nscExecChannel` call,
//! 2. that call happens on the thread that owns the `&mut` borrow,
//! 3. the collector is not moved or dropped until the call returns.

use std::ffi::{c_int, c_uint};
use std::slice;

use nscube_sys as nsc;

use crate::types::SentenceMark;
use crate::voice::cstr_to_string;

/// Collector for [`crate::speak`] — port of the `Synthesis` accumulation in
/// `CallBackSpeechEvent` / `CallBackSpeechData`.
#[derive(Default)]
pub(crate) struct SpeakCollector {
    pub audio: Vec<u8>,
    pub bookmark_positions: Vec<usize>,
    pub bookmark_names: Vec<String>,
}

/// Collector for [`crate::synthesize`] — port of the `AudioFile` accumulation in
/// `AudioFileSpeechEvent` / `AudioFileSpeechData`.
#[derive(Default)]
pub(crate) struct BatchCollector {
    pub audio: Vec<u8>,
    pub marks: Vec<SentenceMark>,
}

/// Port of `CallBackSpeechData`.
pub(crate) unsafe extern "C" fn speak_data(
    p_data: *const u8,
    cb_data_size: c_uint,
    _p_sound_data: *mut nsc::NSC_SOUND_DATA,
    p_app_instance_data: *mut std::ffi::c_void,
) -> c_int {
    if !p_app_instance_data.is_null() && !p_data.is_null() {
        let collector = &mut *(p_app_instance_data as *mut SpeakCollector);
        let data = slice::from_raw_parts(p_data, cb_data_size as usize);
        collector.audio.extend_from_slice(data);
    }
    0
}

/// Port of `CallBackSpeechEvent`: only the bookmark events are handled; the
/// TEXT_STARTED / TEXT_DONE / WORD_SYNCH / PHO_SYNCH cases were empty no-ops
/// in the C++ too.
pub(crate) unsafe extern "C" fn speak_event(
    n_event_id: c_uint,
    _cb_event_data_size: c_uint,
    p_event_data: *mut nsc::NSC_EVENT_DATA,
    p_app_instance_data: *mut std::ffi::c_void,
) -> c_int {
    if p_app_instance_data.is_null() {
        return 0;
    }
    let collector = &mut *(p_app_instance_data as *mut SpeakCollector);
    match n_event_id {
        nsc::NSC_EVID_BOOKMARK => {
            let event = &*(p_event_data as *const nsc::NSC_EVENT_DATA_Bookmark);
            collector.bookmark_positions.push(event.uiByteCount as usize);
            collector.bookmark_names.push(event.uiVal.to_string());
        }
        nsc::NSC_EVID_BOOKMARK_EXT => {
            let event = &*(p_event_data as *const nsc::NSC_EVENT_DATA_BookmarkExt);
            collector.bookmark_positions.push(event.uiByteCount as usize);
            collector.bookmark_names.push(cstr_to_string(&event.szVal));
        }
        _ => {}
    }
    0
}

/// Port of `AudioFileSpeechData`.
pub(crate) unsafe extern "C" fn batch_data(
    p_data: *const u8,
    cb_data_size: c_uint,
    _p_sound_data: *mut nsc::NSC_SOUND_DATA,
    p_app_instance_data: *mut std::ffi::c_void,
) -> c_int {
    if !p_app_instance_data.is_null() && !p_data.is_null() {
        let collector = &mut *(p_app_instance_data as *mut BatchCollector);
        let data = slice::from_raw_parts(p_data, cb_data_size as usize);
        collector.audio.extend_from_slice(data);
    }
    0
}

/// Port of `AudioFileSpeechEvent`.
pub(crate) unsafe extern "C" fn batch_event(
    n_event_id: c_uint,
    _cb_event_data_size: c_uint,
    p_event_data: *mut nsc::NSC_EVENT_DATA,
    p_app_instance_data: *mut std::ffi::c_void,
) -> c_int {
    if p_app_instance_data.is_null() {
        return 0;
    }
    let collector = &mut *(p_app_instance_data as *mut BatchCollector);
    match n_event_id {
        nsc::NSC_EVID_BOOKMARK => {
            let event = &*(p_event_data as *const nsc::NSC_EVENT_DATA_Bookmark);
            let bookmark_id = event.uiVal as usize;
            let last_mark = collector.marks.last();
            if let Some(last_mark) = last_mark {
                if bookmark_id != last_mark.id + 1 {
                    eprintln!(
                        "missing mark(s) detected: {}",
                        ((last_mark.id + 1)..bookmark_id)
                            .map(|id| id.to_string())
                            .collect::<Vec<_>>()
                            .join(", ")
                    );
                }
            }

            collector.marks.push(SentenceMark {
                id: event.uiVal as usize,
                pos: event.uiByteCount as usize,
            });
        }
        nsc::NSC_EVID_BOOKMARK_EXT => {
            let event = &*(p_event_data as *const nsc::NSC_EVENT_DATA_BookmarkExt);
            // The C++ printed this event to stdout and used id 0.
            println!(
                "NSC_EVID_BOOKMARK_EXT found : {} / {}",
                cstr_to_string(&event.szVal),
                event.uiByteCount
            );
            collector.marks.push(SentenceMark {
                id: 0,
                pos: event.uiByteCount as usize,
            });
        }
        _ => {}
    }
    0
}
