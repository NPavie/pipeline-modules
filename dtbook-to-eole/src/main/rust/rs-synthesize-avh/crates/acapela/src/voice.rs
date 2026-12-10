//! Voice metadata — port of `Voice.hpp` (the C++ template is dropped: it was
//! only ever instantiated with `NSC_FINDVOICE_DATA`).

use nscube_sys::NSC_FINDVOICE_DATA;
use std::ffi::CStr;

use crate::language;

/// A voice offered by the Acapela server.
///
/// `raw` is the original `NSC_FINDVOICE_DATA` structure; it is what gets passed
/// back to the nscube API (e.g. `raw.cVoiceName` selects the voice when
/// initializing a channel).
#[derive(Debug, Clone)]
pub struct Voice {
    pub raw: NSC_FINDVOICE_DATA,
    /// Voice name (from `raw.cVoiceName`, e.g. "manon22k").
    pub name: String,
    /// Human-readable display name (from `raw.cDisplayName`, falling back to
    /// `name` when empty).
    pub display_name: String,
    /// Always "acapela".
    pub vendor: String,
    /// Locale code (see [`language::language_code`]); may be empty.
    pub language: String,
    /// "female" or "male".
    pub gender: String,
    /// Always "adult" (as in the C++ code).
    pub age: String,
}

impl Voice {
    /// Port of the `Voice<NSC_FINDVOICE_DATA>` construction in `getVoices()`.
    ///
    /// The C++ code widened voice names byte-by-byte into `std::wstring`, which
    /// is lossy for non-ASCII names; here they are decoded as UTF-8.
    // The only callers are the Linux-gated FFI modules (and unit tests).
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub(crate) fn from_raw(raw: &NSC_FINDVOICE_DATA) -> Voice {
        let name = cstr_to_string(&raw.cVoiceName);
        let raw_display = cstr_to_string(&raw.cDisplayName);
        let display_name = if raw_display.trim().is_empty() {
            name.clone()
        } else {
            raw_display
        };
        Voice {
            raw: *raw,
            name,
            display_name,
            vendor: "acapela".to_string(),
            language: language::language_code(raw.nLanguage).to_string(),
            gender: if raw.nGender == 1 { "female" } else { "male" }.to_string(),
            age: "adult".to_string(),
        }
    }

    /// Narrator string for DAISY 2.02 `ncc:narrator`:
    /// `"{display_name}, Acapela group"`.
    pub fn narrator_label(&self) -> String {
        format!("{}, Acapela group", self.display_name)
    }
}

/// Read a NUL-terminated C char array as a UTF-8 Rust string.
// The only callers are the Linux-gated FFI modules; the unit test below runs
// everywhere.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub(crate) fn cstr_to_string(bytes: &[std::ffi::c_char]) -> String {
    let cstr = unsafe { CStr::from_ptr(bytes.as_ptr()) };
    cstr.to_string_lossy().into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cstr_reading_stops_at_first_nul() {
        let mut buf = [0 as std::ffi::c_char; 255];
        for (i, b) in b"manon22k".iter().enumerate() {
            buf[i] = *b as std::ffi::c_char;
        }
        assert_eq!(cstr_to_string(&buf), "manon22k");
    }

    #[test]
    fn voice_uses_display_name_for_narrator_and_falls_back_to_voice_name() {
        let mut raw = NSC_FINDVOICE_DATA::zeroed();
        for (i, b) in b"manon22k".iter().enumerate() {
            raw.cVoiceName[i] = *b as std::ffi::c_char;
        }
        for (i, b) in b"Manon 22k HQ".iter().enumerate() {
            raw.cDisplayName[i] = *b as std::ffi::c_char;
        }
        let voice = Voice::from_raw(&raw);
        assert_eq!(voice.name, "manon22k");
        assert_eq!(voice.display_name, "Manon 22k HQ");
        assert_eq!(voice.narrator_label(), "Manon 22k HQ, Acapela group");

        // Empty cDisplayName falls back to cVoiceName
        let mut raw_empty = NSC_FINDVOICE_DATA::zeroed();
        for (i, b) in b"manon22k".iter().enumerate() {
            raw_empty.cVoiceName[i] = *b as std::ffi::c_char;
        }
        let fallback_voice = Voice::from_raw(&raw_empty);
        assert_eq!(fallback_voice.display_name, "manon22k");
        assert_eq!(fallback_voice.narrator_label(), "manon22k, Acapela group");
    }
}
