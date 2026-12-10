//! Connection management — port of `connect()` / `disconnect()` /
//! `getVoices()` from acapela.cpp, with RAII cleanup replacing the manual
//! `disconnect()` call.

use std::path::{Path, PathBuf};
use std::ptr;

use nscube_sys as nsc;

use crate::error::AcapelaError;
use crate::voice::Voice;

/// Connection to the local Acapela TTS server — port of `AcapelaConnection`.
///
/// Dropping the connection releases the dispatcher and the server context
/// (the C++ code required an explicit `disconnect()` call).
///
/// The server is expected on `127.0.0.1`, command port 6666, data port 6665
/// (hard-coded in the C++ client).
pub struct AcapelaConnection {
    pub(crate) server_handle: nsc::nscHSRV,
    /// Server info retrieved at connect time (port of `server_info`).
    pub server_info: nsc::NSC_SRVINFO_DATA,
    pub(crate) dispatch: nsc::nscHANDLE,
    /// Optional lexicon file loaded on each channel (empty = none), port of
    /// `lexicon_path`.
    pub lexicon_path: Option<PathBuf>,
}

impl AcapelaConnection {
    pub(crate) fn dispatch_handle(&self) -> nsc::nscHANDLE {
        self.dispatch
    }

    /// Port of `connect()`. Warnings (positive result codes) are ignored like
    /// in the C++ code; only negative codes fail.
    pub fn connect(lexicon_path: Option<&Path>) -> Result<AcapelaConnection, AcapelaError> {
        const CMD_PORT: i32 = 6666;
        const DATA_PORT: i32 = 6665;
        let address = b"127.0.0.1\0";

        let mut server_handle: nsc::nscHSRV = ptr::null_mut();
        let code = unsafe {
            nsc::nscCreateServerContextEx(
                nsc::NSC_AF_INET,
                CMD_PORT,
                DATA_PORT,
                address.as_ptr().cast(),
                &mut server_handle,
            )
        };
        if code < 0 {
            return Err(AcapelaError::new(code, "Could not create server context"));
        }

        let mut server_info = nsc::NSC_SRVINFO_DATA::zeroed();
        let code = unsafe { nsc::nscGetServerInfo(server_handle, &mut server_info) };
        if code < 0 {
            unsafe { nsc::nscReleaseServerContext(server_handle) };
            return Err(AcapelaError::new(code, "Could not retrieve server info"));
        }

        let mut dispatch: nsc::nscHANDLE = ptr::null_mut();
        let code = unsafe { nsc::nscCreateDispatcher(&mut dispatch) };
        if code < 0 {
            unsafe { nsc::nscReleaseServerContext(server_handle) };
            return Err(AcapelaError::new(code, "Could not create a dispatcher"));
        }

        Ok(AcapelaConnection {
            server_handle,
            server_info,
            dispatch,
            lexicon_path: lexicon_path.map(Path::to_path_buf),
        })
    }

    /// Port of `getVoices()`: enumerate the voices available on the server.
    ///
    /// Note on ordering: the C++ code *prepended* every voice to a
    /// `std::list`, so the returned order was the reverse of the server's
    /// enumeration order. That behavior is preserved here (collect, then
    /// reverse).
    pub fn get_voices(&self) -> Result<Vec<Voice>, AcapelaError> {
        let mut find = nsc::NSC_FINDVOICE_DATA::zeroed();
        let mut handle: nsc::nscHANDLE = ptr::null_mut();
        let mut voices: Vec<Voice> = Vec::new();

        let code = unsafe {
            nsc::nscFindFirstVoice(
                self.server_handle,
                ptr::null(), // no voice name filter, like the C++
                0,
                0,
                0,
                &mut find,
                &mut handle,
            )
        };
        if code != nsc::NSC_OK {
            return Err(AcapelaError::with_name(
                code,
                "Could not enumerate voices",
            ));
        }

        voices.push(Voice::from_raw(&find));
        loop {
            let code = unsafe { nsc::nscFindNextVoice(handle, &mut find) };
            if code != nsc::NSC_OK {
                break;
            }
            voices.push(Voice::from_raw(&find));
        }

        if !handle.is_null() {
            unsafe { nsc::nscCloseFindVoice(handle) };
        }
        voices.reverse();
        Ok(voices)
    }

    /// Select a voice by name (e.g. "manon22k"), like the search loops in
    /// synthesize.cpp / test.cpp — but returning a proper error instead of
    /// dereferencing a null pointer when the voice is missing.
    pub fn find_voice_by_name(&self, name: &str) -> Result<Voice, AcapelaError> {
        self.get_voices()?
            .into_iter()
            .find(|v| v.name == name)
            .ok_or_else(|| AcapelaError::new(nsc::NSC_OK, format!("Voice '{}' not found", name)))
    }
}

impl Drop for AcapelaConnection {
    /// Port of `disconnect()`.
    fn drop(&mut self) {
        if !self.dispatch.is_null() {
            unsafe { nsc::nscDeleteDispatcher(self.dispatch) };
        }
        if !self.server_handle.is_null() {
            unsafe { nsc::nscReleaseServerContext(self.server_handle) };
        }
    }
}
