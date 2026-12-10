//! Minimal raw FFI bindings to `libmp3lame` — only the functions used by the
//! original C++ `encodeMP3Raw()` (acapela.cpp).
//!
//! `lame_global_flags` is treated as opaque.

#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals)]

use std::ffi::{c_int, c_void};

/// Opaque `lame_global_flags*`.
pub type lame_t = *mut c_void;

/// C: `vbr_mode` enum — `vbr_off` selects constant bitrate.
pub type vbr_mode = c_int;
pub const vbr_off: vbr_mode = 0;

extern "C" {
    pub fn lame_init() -> lame_t;
    pub fn lame_set_in_samplerate(gfp: lame_t, rate: c_int) -> c_int;
    pub fn lame_set_num_channels(gfp: lame_t, channels: c_int) -> c_int;
    pub fn lame_set_VBR(gfp: lame_t, mode: vbr_mode) -> c_int;
    pub fn lame_set_out_samplerate(gfp: lame_t, rate: c_int) -> c_int;
    pub fn lame_init_params(gfp: lame_t) -> c_int;
    /// `buffer_l`/`buffer_r` hold PCM samples (16-bit signed, native endianness);
    /// `nsamples` is the number of samples per channel.
    pub fn lame_encode_buffer(
        gfp: lame_t,
        buffer_l: *const i16,
        buffer_r: *const i16,
        nsamples: c_int,
        mp3buf: *mut u8,
        mp3buf_size: c_int,
    ) -> c_int;
    pub fn lame_encode_flush(gfp: lame_t, mp3buf: *mut u8, mp3buf_size: c_int) -> c_int;
    pub fn lame_close(gfp: lame_t) -> c_int;
}
