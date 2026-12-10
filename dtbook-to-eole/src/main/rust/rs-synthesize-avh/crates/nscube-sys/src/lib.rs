//! Raw FFI bindings to the Acapela `nscube` TTS client library.
//!
//! Hand-written bindings covering the subset of `nscube.h` actually used by the
//! original C++ project (`acapela/acapela.cpp`). Types and constants keep their
//! original C names so they can be cross-checked against the header.
//!
//! The functions are declared unconditionally: `cargo check` works on any OS,
//! but linking only succeeds on Linux where `libnscube.so` / `libnscube64.so`
//! is installed under `/opt/Acapela/TTS-Server/lib` (override with the
//! `NSCUBE_LIB_DIR` environment variable).

#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, dead_code)]

use std::ffi::{c_char, c_int, c_uint, c_ulong, c_void};
use std::mem;

pub type nscRESULT = c_int;
/// C: `typedef unsigned long nscCHANID;` — 64-bit on Linux.
pub type nscCHANID = c_ulong;
pub type nscHANDLE = *mut c_void;
pub type nscHSRV = *mut c_void;

pub const NSC_MAX_VOICE_LEN: usize = 255;

/* ERRORS & WARNINGS CODES (nscRESULT) */
pub const NSC_OK: nscRESULT = 0;
pub const NSC_NOT_ENOUGH_MEMORY: nscRESULT = -1;
pub const NSC_ERR_INVALID_HANDLE: nscRESULT = -2;
pub const NSC_ERR_INVALID_CHANNEL: nscRESULT = -3;
pub const NSC_ERR_INVALID_SERVER: nscRESULT = -4;
pub const NSC_ERR_VOICE_LIST: nscRESULT = -5;
pub const NSC_ERR_IDVOICE: nscRESULT = -6;
pub const NSC_ERR_VOICE_INIT: nscRESULT = -7;
pub const NSC_ERR_PROCESS_DATA: nscRESULT = -8;
pub const NSC_ERR_EXEC_STARTED: nscRESULT = -9;
pub const NSC_ERR_INVALID_PARAM: nscRESULT = -10;
pub const NSC_ERR_RANGE_PARAM: nscRESULT = -11;
pub const NSC_ERR_CHANNEL_LOCKED: nscRESULT = -12;
pub const NSC_ERR_CHANNEL_NOTREADY: nscRESULT = -13;
pub const NSC_ERR_CONNECT: nscRESULT = -14;
pub const NSC_ERR_TIMEOUT_INIT: nscRESULT = -15;
pub const NSC_ERR_CONNRESET: nscRESULT = -16;
pub const NSC_ERR_CONNREJECT: nscRESULT = -17;
pub const NSC_ERR_TOOMANY_VOICES: nscRESULT = -18;
pub const NSC_ERR_AUDIO_INIT: nscRESULT = -19;
pub const NSC_ERR_INVALID_FORMAT: nscRESULT = -20;
pub const NSC_ERR_INVALID_FREQ: nscRESULT = -21;
pub const NSC_ERR_ACTIVE_CHANNEL: nscRESULT = -22;
pub const NSC_ERR_CHANNEL_DOWN: nscRESULT = -23;
pub const NSC_ERR_INVALID_POINTER: nscRESULT = -24;
pub const NSC_ERR_NOT_SUPPORTED: nscRESULT = -25;
pub const NSC_ERR_NO_MORE_SUPPORTED: nscRESULT = -26;
pub const NSC_ERR_INVALID_AUDIO_FILE: nscRESULT = -27; // same value as NSC_ERR_UNKNOWN_FILE
pub const NSC_ERR_AUDIO_FILE_INIT: nscRESULT = -28;
pub const NSC_NOT_IMPLEMENTED_YET: nscRESULT = -50;

/* WARNING CODES */
pub const NSC_NO_MATCHING_VOICE: nscRESULT = 1;
pub const NSC_ALREADY_STARTED: nscRESULT = 2;
pub const NSC_CHANNEL_NOTSTARTED: nscRESULT = 3;
pub const NSC_TIMEOUT_EVENT: nscRESULT = 4;
pub const NSC_CHANNEL_LOCKED: nscRESULT = 5;
pub const NSC_CHANNEL_UNLOCKED: nscRESULT = 6;
pub const NSC_AUTO_DISPATCH: nscRESULT = 7;
pub const NSC_CLIENT_CONNECTED: nscRESULT = 8;
pub const NSC_CHANNEL_STOPPED: nscRESULT = 9;
pub const NSC_CHANNEL_NOTEXT: nscRESULT = 10;
pub const NSC_CHANNEL_PAUSED: nscRESULT = 11;
pub const NSC_SRV_NOTRUNNING: nscRESULT = 12;
pub const NSC_SRV_NOTOEM_PROT: nscRESULT = 13;
pub const NSC_CHANNEL_TIMEOUT: nscRESULT = 14;

/* ADDRESS FAMILY (NSC_AFTYPE_ENUM) */
pub const NSC_AF_INET: c_int = 2;

/* EVENT NOTIFICATION BITS (event filter for NSC_EXEC_DATA.ulEventFilter) */
pub const NSC_EVTBIT_TEXT: c_uint = 1;
pub const NSC_EVTBIT_WORD_SYNCH: c_uint = 2;
pub const NSC_EVTBIT_PHO_SYNCH: c_uint = 4;
pub const NSC_EVTBIT_BOOKMARK: c_uint = 8;

/* EVENT IDs (NSC_EVID_ENUM) */
pub const NSC_EVID_TEXT_STARTED: c_uint = 0;
pub const NSC_EVID_TEXT_DONE: c_uint = 1;
pub const NSC_EVID_WORD_SYNCH: c_uint = 2;
pub const NSC_EVID_PHO_SYNCH: c_uint = 3;
pub const NSC_EVID_BOOKMARK: c_uint = 4;
pub const NSC_EVID_TTSERROR: c_uint = 5;
pub const NSC_EVID_STOP_DONE: c_uint = 6;
pub const NSC_EVID_MOUTH_POS: c_uint = 7;
pub const NSC_EVID_PHO_SYNCH_EXT: c_uint = 8;
pub const NSC_EVID_BOOKMARK_EXT: c_uint = 9;
pub const NSC_EVID_LEXICON: c_uint = 10;

/// C: `typedef struct _NSC_FINDVOICE_DATA` — voice description.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct NSC_FINDVOICE_DATA {
    pub nGender: c_int,             /* female (1), male (2) */
    pub nLanguage: c_int,           /* language identifier (see language codes in nscube.h) */
    pub nInitialSampleFreq: c_int,  /* voice frequency: 8000 or 22050 */
    pub nInitialCoding: c_int,      /* payload: 1, 6 or 7 */
    pub nOutputSampleFreq: c_int,
    pub nOutputCoding: c_int,
    pub cSpeakerName: [c_char; NSC_MAX_VOICE_LEN],
    pub cDisplayName: [c_char; NSC_MAX_VOICE_LEN],
    pub cVoiceName: [c_char; NSC_MAX_VOICE_LEN],
}

impl NSC_FINDVOICE_DATA {
    pub fn zeroed() -> Self {
        unsafe { mem::zeroed() }
    }
}

/// C: `typedef struct _NSC_SRVINFO_DATA` — server info.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct NSC_SRVINFO_DATA {
    pub nServerType: c_int,
    pub nServerStatus: c_int,
    pub nServerVersion: c_int,
    pub nMaxNbVoice: c_int,
    pub nAuthRateCtrl: c_int,
    pub nAutMaxNbChannel: c_int,
    pub nAuthMaxRTRate: c_int,
    pub nCurRTRate: c_int,
    pub nCurNbChannel: c_int,
}

impl NSC_SRVINFO_DATA {
    pub fn zeroed() -> Self {
        unsafe { mem::zeroed() }
    }
}

/// C: `typedef struct _NSC_EVENT_DATA` — generic event payload; the concrete
/// event struct (e.g. `NSC_EVENT_DATA_Bookmark`) is obtained by pointer cast.
#[repr(C)]
pub struct NSC_EVENT_DATA {
    pub uiSize: c_uint,
    pub bData: [u8; 1],
}

/// C: `NSC_EVENT_DATA_Bookmark` (NSC_EVID_BOOKMARK event).
#[repr(C)]
pub struct NSC_EVENT_DATA_Bookmark {
    pub uiSize: c_uint,
    pub pUserData: *mut c_void,
    pub uiVal: c_uint,        /* bookmark value */
    pub uiByteCount: c_uint,  /* position in bytes in whole audio signal */
}

pub const MAX_BOOKMARK_SIZE: usize = 50;

/// C: `NSC_EVENT_DATA_BookmarkExt` (NSC_EVID_BOOKMARK_EXT event).
#[repr(C)]
pub struct NSC_EVENT_DATA_BookmarkExt {
    pub uiSize: c_uint,
    pub pUserData: *mut c_void,
    pub szVal: [c_char; MAX_BOOKMARK_SIZE],
    pub uiByteCount: c_uint,
}

/// C: `typedef struct _NSC_SOUND_DATA`.
#[repr(C)]
pub struct NSC_SOUND_DATA {
    pub uiSize: c_uint,
    pub pSoundBuffer: *mut u8,
}

/// C: `typedef int PNSC_FNSPEECH_DATA(const unsigned char*, unsigned int, PNSC_SOUND_DATA, void*)`.
pub type PNSC_FNSPEECH_DATA = Option<
    unsafe extern "C" fn(
        pData: *const u8,
        cbDataSize: c_uint,
        pSoundData: *mut NSC_SOUND_DATA,
        pAppInstanceData: *mut c_void,
    ) -> c_int,
>;

/// C: `typedef int PNSC_FNSPEECH_EVENT(unsigned int, unsigned int, PNSC_EVENT_DATA, void*)`.
pub type PNSC_FNSPEECH_EVENT = Option<
    unsafe extern "C" fn(
        nEventID: c_uint,
        cbEventDataSize: c_uint,
        pEventData: *mut NSC_EVENT_DATA,
        pAppInstanceData: *mut c_void,
    ) -> c_int,
>;

/// C: `typedef struct _NSC_EXEC_DATA` — parameters of `nscExecChannel`.
#[repr(C)]
pub struct NSC_EXEC_DATA {
    pub pfnSpeechData: PNSC_FNSPEECH_DATA,
    pub pfnSpeechEvent: PNSC_FNSPEECH_EVENT,
    pub ulEventFilter: c_uint,
    pub bEventSynchroReq: c_int,
    pub vsSoundData: NSC_SOUND_DATA,
    pub pAppInstanceData: *mut c_void,
}

impl NSC_EXEC_DATA {
    pub fn zeroed() -> Self {
        unsafe { mem::zeroed() }
    }
}

/* Layout checks against the C ABI (64-bit targets; the library only ships for
 * 64-bit Linux deployments). A mismatch here fails the Linux build loudly
 * instead of corrupting memory at runtime. */
#[cfg(target_pointer_width = "64")]
const _: () = {
    use std::mem::size_of;
    assert!(size_of::<NSC_FINDVOICE_DATA>() == 792); // 6 * 4 + 3 * 255 padded to 4
    assert!(size_of::<NSC_SRVINFO_DATA>() == 36);
    assert!(size_of::<NSC_EVENT_DATA_Bookmark>() == 24);
    assert!(size_of::<NSC_EVENT_DATA_BookmarkExt>() == 72);
    assert!(size_of::<NSC_SOUND_DATA>() == 16);
    assert!(size_of::<NSC_EXEC_DATA>() == 48);
};

extern "C" {
    pub fn nscCreateServerContextEx(
        nAddressFamily: c_int,
        nCmdPort: c_int,
        nDataPort: c_int,
        pszSrvAddress: *const c_char,
        phSrv: *mut nscHSRV,
    ) -> nscRESULT;
    pub fn nscReleaseServerContext(hSrv: nscHSRV) -> nscRESULT;
    pub fn nscGetServerInfo(hSrv: nscHSRV, pSrvInfoData: *mut NSC_SRVINFO_DATA) -> nscRESULT;
    pub fn nscFindFirstVoice(
        hSrv: nscHSRV,
        pszVoiceName: *const c_char,
        nSampleRate: c_int,
        nLanguage: c_int,
        nGender: c_int,
        pFindVoiceData: *mut NSC_FINDVOICE_DATA,
        phVoice: *mut nscHANDLE,
    ) -> nscRESULT;
    pub fn nscFindNextVoice(
        hFindVoice: nscHANDLE,
        pFindVoiceData: *mut NSC_FINDVOICE_DATA,
    ) -> nscRESULT;
    pub fn nscCloseFindVoice(hFindVoice: nscHANDLE) -> nscRESULT;
    pub fn nscCreateDispatcher(phDispatch: *mut nscHANDLE) -> nscRESULT;
    pub fn nscDeleteDispatcher(phDispatch: nscHANDLE) -> nscRESULT;
    pub fn nscInitChannel(
        hSrv: nscHSRV,
        pszVoice: *const c_char,
        nSampleRate: c_int,
        nCoding: c_int,
        pDispatch: nscHANDLE,
        pChId: *mut nscCHANID,
    ) -> nscRESULT;
    pub fn nscCloseChannel(hSrv: nscHSRV, ChId: nscCHANID) -> nscRESULT;
    pub fn nscLockChannel(
        hSrv: nscHSRV,
        ChId: nscCHANID,
        pDispatch: nscHANDLE,
        phTTS: *mut nscHANDLE,
    ) -> nscRESULT;
    pub fn nscUnlockChannel(hTTS: nscHANDLE) -> nscRESULT;
    pub fn nscInfoVoice(
        hTTS: nscHANDLE,
        nVoice: c_int,
        pFindVoice: *mut NSC_FINDVOICE_DATA,
    ) -> nscRESULT;
    pub fn nscAddTextUTF8(
        hTTS: nscHANDLE,
        pszInputTxt: *const c_char,
        pUserText: *mut c_void,
    ) -> nscRESULT;
    pub fn nscExecChannel(hTTS: nscHANDLE, pExecData: *mut NSC_EXEC_DATA) -> nscRESULT;
    pub fn nscLoadLexicon(
        hTTS: nscHANDLE,
        lpszLexiconFile: *const c_char,
        nLexiconID: c_int,
    ) -> nscRESULT;
    pub fn nscUnloadLexicon(
        hTTS: nscHANDLE,
        lpszLexiconFile: *const c_char,
        nLexiconID: c_int,
    ) -> nscRESULT;
}
