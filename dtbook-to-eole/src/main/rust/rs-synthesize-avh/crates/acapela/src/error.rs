//! Error type — port of the C++ `Result<T> { data, code, error }` pattern and
//! of `errorNameFromCode()`.

use std::fmt;
use std::io;

/// A nscube result code plus a human-readable context message.
///
/// The C++ code returned `Result<T> { data, code, error }` where `code` is the
/// raw `nscRESULT`. Idiomatically this becomes `Result<T, AcapelaError>`; the
/// raw code is preserved in [`AcapelaError::code`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AcapelaError {
    /// Raw `nscRESULT` code from the nscube library.
    pub code: i32,
    /// Context message (e.g. "Could not init channel - NSC_ERR_CONNECT").
    pub message: String,
}

impl AcapelaError {
    pub fn new(code: i32, message: impl Into<String>) -> Self {
        AcapelaError {
            code,
            message: message.into(),
        }
    }

    /// Build an error as the C++ code does: `"<context> - <error name>"`.
    pub fn with_name(code: i32, context: &str) -> Self {
        AcapelaError::new(code, format!("{} - {}", context, error_name_from_code(code)))
    }

    /// Port of `errorNameFromCode()` from acapela.cpp.
    pub fn name(&self) -> &'static str {
        error_name_from_code(self.code)
    }
}

impl fmt::Display for AcapelaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({})", self.message, self.code)
    }
}

impl std::error::Error for AcapelaError {}

impl From<io::Error> for AcapelaError {
    fn from(err: io::Error) -> Self {
        // Mirrors the C++ mapping onto NSC_ERR_INVALID_AUDIO_FILE for file
        // handling failures during synthesis.
        AcapelaError::new(nsc_invalid_audio_file_code(), format!("I/O error: {}", err))
    }
}

/// `NSC_ERR_INVALID_AUDIO_FILE` without depending on nscube-sys constants in
/// non-FFI modules.
pub(crate) fn nsc_invalid_audio_file_code() -> i32 {
    nscube_sys::NSC_ERR_INVALID_AUDIO_FILE
}

/// Port of `errorNameFromCode()` (acapela.cpp): map a `nscRESULT` code to its
/// C constant name, `"NSC_OK"` for unknown codes.
pub fn error_name_from_code(code: i32) -> &'static str {
    use nscube_sys as nsc;
    match code {
        nsc::NSC_NOT_ENOUGH_MEMORY => "NSC_NOT_ENOUGH_MEMORY",
        nsc::NSC_ERR_INVALID_HANDLE => "NSC_ERR_INVALID_HANDLE",
        nsc::NSC_ERR_INVALID_CHANNEL => "NSC_ERR_INVALID_CHANNEL",
        nsc::NSC_ERR_INVALID_SERVER => "NSC_ERR_INVALID_SERVER",
        nsc::NSC_ERR_VOICE_LIST => "NSC_ERR_VOICE_LIST",
        nsc::NSC_ERR_IDVOICE => "NSC_ERR_IDVOICE",
        nsc::NSC_ERR_VOICE_INIT => "NSC_ERR_VOICE_INIT",
        nsc::NSC_ERR_PROCESS_DATA => "NSC_ERR_PROCESS_DATA",
        nsc::NSC_ERR_EXEC_STARTED => "NSC_ERR_EXEC_STARTED",
        nsc::NSC_ERR_INVALID_PARAM => "NSC_ERR_INVALID_PARAM",
        nsc::NSC_ERR_RANGE_PARAM => "NSC_ERR_RANGE_PARAM",
        nsc::NSC_ERR_CHANNEL_LOCKED => "NSC_ERR_CHANNEL_LOCKED",
        nsc::NSC_ERR_CHANNEL_NOTREADY => "NSC_ERR_CHANNEL_NOTREADY",
        nsc::NSC_ERR_CONNECT => "NSC_ERR_CONNECT",
        nsc::NSC_ERR_TIMEOUT_INIT => "NSC_ERR_TIMEOUT_INIT",
        nsc::NSC_ERR_CONNRESET => "NSC_ERR_CONNRESET",
        nsc::NSC_ERR_CONNREJECT => "NSC_ERR_CONNREJECT",
        nsc::NSC_ERR_TOOMANY_VOICES => "NSC_ERR_TOOMANY_VOICES",
        nsc::NSC_ERR_AUDIO_INIT => "NSC_ERR_AUDIO_INIT",
        nsc::NSC_ERR_INVALID_FORMAT => "NSC_ERR_INVALID_FORMAT",
        nsc::NSC_ERR_INVALID_FREQ => "NSC_ERR_INVALID_FREQ",
        nsc::NSC_ERR_ACTIVE_CHANNEL => "NSC_ERR_ACTIVE_CHANNEL",
        nsc::NSC_ERR_CHANNEL_DOWN => "NSC_ERR_CHANNEL_DOWN",
        nsc::NSC_ERR_INVALID_POINTER => "NSC_ERR_INVALID_POINTER",
        nsc::NSC_ERR_NOT_SUPPORTED => "NSC_ERR_NOT_SUPPORTED",
        nsc::NSC_ERR_NO_MORE_SUPPORTED => "NSC_ERR_NO_MORE_SUPPORTED",
        nsc::NSC_ERR_INVALID_AUDIO_FILE => "NSC_ERR_INVALID_AUDIO_FILE or NSC_ERR_UNKNOWN_FILE",
        nsc::NSC_ERR_AUDIO_FILE_INIT => "NSC_ERR_AUDIO_FILE_INIT",
        nsc::NSC_NOT_IMPLEMENTED_YET => "NSC_NOT_IMPLEMENTED_YET",
        nsc::NSC_NO_MATCHING_VOICE => "NSC_NO_MATCHING_VOICE",
        nsc::NSC_ALREADY_STARTED => "NSC_ALREADY_STARTED",
        nsc::NSC_CHANNEL_NOTSTARTED => "NSC_CHANNEL_NOTSTARTED",
        nsc::NSC_TIMEOUT_EVENT => "NSC_TIMEOUT_EVENT",
        nsc::NSC_CHANNEL_UNLOCKED => "NSC_CHANNEL_UNLOCKED",
        nsc::NSC_AUTO_DISPATCH => "NSC_AUTO_DISPATCH",
        nsc::NSC_CLIENT_CONNECTED => "NSC_CLIENT_CONNECTED",
        nsc::NSC_CHANNEL_STOPPED => "NSC_CHANNEL_STOPPED",
        nsc::NSC_CHANNEL_NOTEXT => "NSC_CHANNEL_NOTEXT",
        nsc::NSC_CHANNEL_PAUSED => "NSC_CHANNEL_PAUSED",
        nsc::NSC_SRV_NOTRUNNING => "NSC_SRV_NOTRUNNING",
        nsc::NSC_SRV_NOTOEM_PROT => "NSC_SRV_NOTOEM_PROT",
        nsc::NSC_CHANNEL_TIMEOUT => "NSC_CHANNEL_TIMEOUT",
        _ => "NSC_OK",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_codes() {
        assert_eq!(error_name_from_code(0), "NSC_OK");
        assert_eq!(error_name_from_code(-13), "NSC_ERR_CHANNEL_NOTREADY");
        assert_eq!(error_name_from_code(-27), "NSC_ERR_INVALID_AUDIO_FILE or NSC_ERR_UNKNOWN_FILE");
        assert_eq!(error_name_from_code(9), "NSC_CHANNEL_STOPPED");
        // C++ default branch
        assert_eq!(error_name_from_code(1234), "NSC_OK");
    }

    #[test]
    fn with_name_formats_like_cpp() {
        let err = AcapelaError::with_name(-14, "Could not init channel");
        assert_eq!(err.message, "Could not init channel - NSC_ERR_CONNECT");
    }
}
