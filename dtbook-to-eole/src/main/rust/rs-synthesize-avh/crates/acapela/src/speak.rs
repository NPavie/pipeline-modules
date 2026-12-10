//! In-memory synthesis — port of `speak()` from acapela.cpp.

use std::ffi::{c_char, c_void, CString};
use std::ptr;

use nscube_sys as nsc;

use crate::callbacks::{self, SpeakCollector};
use crate::connection::AcapelaConnection;
use crate::error::AcapelaError;
use crate::types::Synthesis;
use crate::voice::Voice;

/// RAII guard over an initialized + locked nscube channel.
///
/// The C++ code had to unlock + close the channel on every early return and
/// leaked it on several error paths; here `Drop` performs whatever cleanup is
/// still missing unless the explicit, error-checked close succeeded fully.
pub(crate) struct ChannelGuard<'a> {
    pub(crate) conn: &'a AcapelaConnection,
    pub(crate) channel: nsc::nscCHANID,
    pub(crate) tts: nsc::nscHANDLE,
    unlocked: bool,
    closed: bool,
}

impl ChannelGuard<'_> {
    /// Unlock and close the channel, mapping nonzero codes to errors.
    /// On failure the remaining cleanup still happens in `Drop`.
    pub(crate) fn unlock_and_close(&mut self) -> Result<(), AcapelaError> {
        if !self.unlocked {
            let code = unsafe { nsc::nscUnlockChannel(self.tts) };
            if code != nsc::NSC_OK {
                return Err(AcapelaError::with_name(
                    code,
                    "A problem happened with nscUnlockChannel",
                ));
            }
            self.unlocked = true;
        }
        let code = unsafe { nsc::nscCloseChannel(self.conn.server_handle, self.channel) };
        if code != nsc::NSC_OK {
            return Err(AcapelaError::with_name(
                code,
                "A problem happened with nscCloseChannel",
            ));
        }
        self.closed = true;
        Ok(())
    }
}

impl Drop for ChannelGuard<'_> {
    fn drop(&mut self) {
        if !self.unlocked && !self.tts.is_null() {
            unsafe { nsc::nscUnlockChannel(self.tts) };
        }
        if !self.closed {
            unsafe { nsc::nscCloseChannel(self.conn.server_handle, self.channel) };
        }
    }
}

/// Open (init + lock) a channel on `conn` for `voice`, returning the guard.
pub(crate) fn open_channel<'a>(
    conn: &'a AcapelaConnection,
    voice: &Voice,
) -> Result<ChannelGuard<'a>, AcapelaError> {
    let voice_name = cstring_from_field(&voice.raw.cVoiceName);

    let mut channel: nsc::nscCHANID = nsc::nscCHANID::MAX; // C++: (nscCHANID)-1
    let code = unsafe {
        nsc::nscInitChannel(
            conn.server_handle,
            voice_name.as_ptr(),
            0,
            0,
            conn.dispatch_handle(),
            &mut channel,
        )
    };
    if code != nsc::NSC_OK {
        return Err(AcapelaError::with_name(code, "Could not init channel"));
    }

    let mut tts: nsc::nscHANDLE = ptr::null_mut();
    let code = unsafe {
        nsc::nscLockChannel(conn.server_handle, channel, conn.dispatch_handle(), &mut tts)
    };
    if code != nsc::NSC_OK {
        unsafe { nsc::nscCloseChannel(conn.server_handle, channel) };
        return Err(AcapelaError::with_name(code, "Could not lock channel"));
    }

    Ok(ChannelGuard {
        conn,
        channel,
        tts,
        unlocked: false,
        closed: false,
    })
}

/// Optional lexicon load on a locked channel. The C++ overwrote the result
/// code without checking it (the next call overwrote it again); the result is
/// likewise ignored here.
pub(crate) fn load_lexicon(conn: &AcapelaConnection, tts: nsc::nscHANDLE) {
    if let Some(lexicon) = &conn.lexicon_path {
        if let Some(path) = lexicon_cstring(lexicon) {
            unsafe { nsc::nscLoadLexicon(tts, path.as_ptr(), 1) };
        }
    }
}

/// Optional lexicon unload (same error-swallowing as the C++).
pub(crate) fn unload_lexicon(conn: &AcapelaConnection, tts: nsc::nscHANDLE) {
    if let Some(lexicon) = &conn.lexicon_path {
        if let Some(path) = lexicon_cstring(lexicon) {
            unsafe { nsc::nscUnloadLexicon(tts, path.as_ptr(), 1) };
        }
    }
}

fn lexicon_cstring(path: &std::path::Path) -> Option<CString> {
    CString::new(path.to_string_lossy().as_bytes()).ok()
}

/// Synthesize UTF-8 text in memory — port of `speak()`.
///
/// Returns the raw audio plus the bookmark positions (bytes into the audio
/// stream) and names found during synthesis.
pub fn speak(
    conn: &AcapelaConnection,
    utf8_text: &str,
    voice: &Voice,
) -> Result<Synthesis, AcapelaError> {
    let mut guard = open_channel(conn, voice)?;

    // Port of the nscInfoVoice call: result checked, data unused afterwards.
    let mut voice_info = voice.raw;
    let code = unsafe { nsc::nscInfoVoice(guard.tts, 0, &mut voice_info) };
    if code != nsc::NSC_OK {
        return Err(AcapelaError::with_name(code, "Could get voice info"));
    }

    load_lexicon(conn, guard.tts);

    let text = CString::new(utf8_text).map_err(|_| {
        AcapelaError::new(nsc::NSC_ERR_INVALID_PARAM, "Text contains a NUL byte")
    })?;
    let code = unsafe { nsc::nscAddTextUTF8(guard.tts, text.as_ptr(), ptr::null_mut()) };
    if code != nsc::NSC_OK {
        return Err(AcapelaError::with_name(code, "Could not add utf8 text"));
    }

    let mut collector = SpeakCollector::default();
    let mut exec_data = nsc::NSC_EXEC_DATA::zeroed();
    exec_data.ulEventFilter = nsc::NSC_EVTBIT_TEXT
        | nsc::NSC_EVTBIT_WORD_SYNCH
        | nsc::NSC_EVTBIT_PHO_SYNCH
        | nsc::NSC_EVTBIT_BOOKMARK;
    exec_data.bEventSynchroReq = 1;
    exec_data.vsSoundData.uiSize = 0;
    exec_data.vsSoundData.pSoundBuffer = ptr::null_mut();
    exec_data.pAppInstanceData = &mut collector as *mut SpeakCollector as *mut c_void;
    exec_data.pfnSpeechData = Some(callbacks::speak_data);
    exec_data.pfnSpeechEvent = Some(callbacks::speak_event);

    let code = unsafe { nsc::nscExecChannel(guard.tts, &mut exec_data) };
    if code != nsc::NSC_OK {
        return Err(AcapelaError::with_name(
            code,
            "A problem happened during synthesis with nscExecChannel",
        ));
    }

    unload_lexicon(conn, guard.tts);
    guard.unlock_and_close()?;

    Ok(Synthesis {
        audio_data: collector.audio,
        bookmark_positions: collector.bookmark_positions,
        bookmark_names: collector.bookmark_names,
    })
}

/// Build a `CString` from a NUL-terminated C char-array field.
pub(crate) fn cstring_from_field(field: &[c_char]) -> CString {
    let len = field.iter().take_while(|&&c| c != 0).count();
    let bytes: Vec<u8> = field[..len].iter().map(|&c| c as u8).collect();
    // Voice names are ASCII in practice; from_utf8_lossy semantics like the C++.
    CString::new(String::from_utf8_lossy(&bytes).into_owned())
        .unwrap_or_else(|_| CString::new("").unwrap())
}
