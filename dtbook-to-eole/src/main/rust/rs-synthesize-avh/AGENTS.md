# AGENTS.md

## What this repo is

`rs-synthesize-acapela` is a Rust port of the C++ Acapela TTS wrapper kept in
`cpp_backup/` (reference only — do not edit it). It synthesizes text to MP3 via
a local Acapela TTS server. See `README.md` for the full user documentation and
`rust-port-plan.md` for the C++ → Rust file mapping.

## Architecture

Cargo workspace (edition 2021, resolver 2) with six crates under `crates/`:

| Crate | Role |
|---|---|
| `tts-core` | Shared, engine-agnostic core compiled on all platforms: domain types (`AudioFile`, `SentenceMark`, `VoiceSummary`, `SAMPLE_RATE`, `pcm_duration_ms`, `pcm_bytes_from_seconds`), input & DTBook XML document/lot parsing (`input`, `dtbook`), JSON, SMIL 1.0 (`lot` SMIL + `master.smil`), and DAISY 2.02 `ncc.html` serialization (`json`, `smil`, `ncc`), and cross-platform 22050 Hz mono CBR MP3 encoding via `mp3lame-encoder` (`mp3`). |
| `nscube-sys` | Hand-written `extern "C"` bindings to the proprietary Acapela `libnscube` client library (used subset of `nscube.h`, no bindgen), with compile-time struct-layout assertions. `build.rs` links only on Linux: lib dir from `NSCUBE_LIB_DIR` (default `/opt/Acapela/TTS-Server/lib`), `libnscube64` on x86_64 / `libnscube` otherwise, lib dir embedded as rpath. |
| `lame-sys` | Legacy minimal raw FFI bindings to system `libmp3lame` (Linux only; kept in workspace, while `tts-core::mp3` now uses cross-platform `mp3lame-encoder`). |
| `acapela` | Safe Acapela wrapper + domain logic (port of `acapela.cpp`). Re-exports `tts-core` modules for backward compatibility; pure Acapela modules (`batching`, `language`, `voice`, `error`, `types`) compile on every platform; FFI-touching modules (`connection`, `speak`, `synthesize`, `callbacks`) are gated with `#[cfg(target_os = "linux")]`. |
| `elevenlabs` | Cross-platform online TTS engine wrapping `elevenlabs-rust-sdk = "1.0.0"`: `.env` config (`ELEVENLABS_KEY`, `ELEVENLABS_MODEL`, `ELEVENLABS_VOICE`), account voice listing & single-voice name lookup, sentence sanitization (`*` removal, whitespace collapse), Unicode model-quota batching, `/with-timestamps` (`pcm_22050`) with retry/backoff, `\n` alignment extraction, empty-sentence zero-duration mark preservation, and multi-batch PCM/timestamp merging into `tts_core::AudioFile`. |
| `synthesize` | Multi-engine CLI binary running on Windows and Linux: `synthesize help`, `synthesize --elevenlabs voice`, `synthesize --elevenlabs [--smil] [--for-html] <input> <output-dir>`, and `synthesize [--smil] [--for-html] <input> <output-dir>` (Acapela, Linux only). Produces `<stem>.mp3` + `<stem>.json` (DTBook XML without `--smil`: `<stem>_XXX.mp3` + `.json`; with `--smil`: DTBook copy, `{XXX}-{title}.mp3` + `.smil`, `master.smil`, and `ncc.html`). |

Behaviors to preserve when editing (ported quirks, not bugs to fix):

- Batching caps: max 4096 sentences (effectively 4095 — the original
  `(counter+1) == max` quirk is kept) / 64000 chars per batch; force-split on
  `\vce=speaker` voice changes (avoids server error `-13`, `NSC_ERR_CHANNEL_NOTREADY`).
- Mark injection `\mrk=<odd>\ ... \mrk=<even>\` with a global counter across
  batches; only even (end-of-sentence) marks are reported, remapped to `id/2`,
  with byte offsets accumulated across concatenated batch audio.
- Audio assumptions: 16-bit PCM, mono, 22050 Hz; MP3 encoded CBR at the same rate.
- Temp scratch files go to `/dev/shm` when available.
- CLI voice is hardcoded to `manon22k`; an optional `lexicon.dic` next to the
  executable is loaded when present.
- Input file: plain UTF-8 text with one sentence per line, a JSON object
  `{ "id": "sentence", ... }` (detected when the file starts with `{`; key order
  is the synthesis order), or a DTBook XML file (detected when the file starts
  with `<`). Output JSON `endings` use the input ids for JSON/DTBook input,
  legacy numeric ids (`"1"`, `"2"`, ...) for plain text. DTBook input is split
  into lots by `acapela::dtbook::parse_dtbook_lots`: lot 1 = `<sent id="…">`
  before the first `h1`…`h6`, then one lot per heading section; each lot `XXX`
  writes `<stem>_XXX.mp3` + `<stem>_XXX.json` (XXX = 1-based lot number padded
  to 3 digits, see `lot_output_stem`). With `--smil` on DTBook XML input,
  `acapela::dtbook::parse_dtbook_lots_detailed` and `acapela::smil::lot_to_smil`
  replace each lot's `.json` with a SMIL 1.0 `<stem>_XXX.smil` file (`--smil`
  is ignored for plain text / JSON inputs). Job building lives in
  `acapela::input::build_synthesis_jobs`.

## Linux-only limitation

The proprietary Acapela client libraries exist only on Linux. On Windows/macOS
you can run `cargo check` and the pure-logic unit tests, but you cannot link or
run the real binary or the integration tests.

Full build, run and integration tests require a Linux machine with:

- the Acapela TTS Server installed under `/opt/Acapela/TTS-Server`
  (override with the `NSCUBE_LIB_DIR` environment variable),
- the TTS server itself running on `127.0.0.1` (command port 6666, data port 6665),
- system `libmp3lame` (e.g. the `libmp3lame-dev` package).

Build: `cargo build --release` (or `NSCUBE_LIB_DIR=/custom/path cargo build --release`).

## Tests

- Unit tests — run on Windows and Linux, offline, no native Acapela libs or API key needed:

  ```sh
  cargo test --workspace
  ```

  They cover `tts-core` (input/DTBook parsing, JSON/SMIL output, PCM duration
  math, cross-platform LAME MP3 encoding), `acapela` (batch splitting, mark
  injection/merging, language table), `elevenlabs` (`.env` config, model
  quotas, sanitization, Unicode batching, alignment extraction, multi-batch
  merging, mocked DTBook → MP3 + SMIL end-to-end) and `synthesize` CLI parsing.

- Acapela integration tests — Linux + live Acapela server only, ignored by default:

  ```sh
  cargo test -p acapela --test linux_server -- --ignored
  ```

- ElevenLabs integration tests — Windows/Linux + valid `.env` + network, ignored by default:

  ```sh
  cargo test -p elevenlabs --test live_api -- --ignored --nocapture
  ```

- Acceptance check on the Linux box: `cargo build --release`, run
  `./target/release/synthesize <sentence-file> <output-dir>`, then compare the
  MP3 duration and the JSON `endings` counts against the C++ `synthesize`
  binary output for the same input.

## Tools required for agents working on this repo

- Rust toolchain (`cargo`) — required for all Rust work: `cargo check`,
  `cargo test -p acapela --lib`, `cargo build`.
- `git` — the repo is a standard git repository on branch `main`.
- Only on the Linux test machine: Acapela TTS Server under
  `/opt/Acapela/TTS-Server` with the server running on `127.0.0.1:6666/6665`,
  plus `libmp3lame-dev`. Without these, restrict verification to
  `cargo check` and `cargo test -p acapela --lib`.
- No bindgen (FFI is hand-written) and no mpg123 (dropped from the C++ port);
  JSON handling is `serde` / `serde_json` with `preserve_order`.
