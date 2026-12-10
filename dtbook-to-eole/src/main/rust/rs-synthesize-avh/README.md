# rs-synthesize-avh

Interface de synthèse vocal de l'AVH pour la synthèse automatique d'ouvrage.

Ce projet fournis un outil en ligne de commande via la crate `synthesize` : 
```bash
synthesize help # => affiche le message d'aide
synthesize --elevenlabs voice # => affiche la liste des voix disponible pour elevenlabs
synthesize --elevenlabs [--smil] [--for-html] <dtbook.xml|sentences.txt|sentences.json> <output-directory> # => synthétise un fichier avec eleven labs
synthesize [--smil] [--for-html] <dtbook.xml|sentences.txt|sentences.json> <output-directory> # => synthétise un fichier avec un serveur acapela local (seulement sur linux)
```


## Specifications et prompts

| document | description | status |
|---|---|---|
| `docs/rust-port-plan.md` | plan de developement du portage de c++ vers rust | Implémenté |
| `docs/spec-tts-elevenlabs.md` | specification de la mise en place moteur TTS elevenlabs | Implémenté |
| `docs/smil-fix.md` | amélioration SMIL DAISY 2.02, `master.smil`, `ncc.html` et `--for-html` | Implémenté |

# Traitement d'origine

Rust port of the C++ Acapela TTS wrapper in [`../acapela/`](../acapela/)
(see [`../rust-port-plan.md`](../rust-port-plan.md) for the mapping between
the C++ sources and these crates).

## Crates

| Crate | Role / Port of | Content |
|---|---|---|
| `tts-core` | Shared core | Engine-agnostic domain types (`AudioFile`, `SentenceMark`, `VoiceSummary`), input/DTBook XML lot parsing, legacy-shaped JSON & SMIL 1.0 output, cross-platform LAME MP3 encoding (`mp3lame-encoder`, 22050 Hz mono CBR) |
| `nscube-sys` | `nscube.h` | Hand-written `extern "C"` bindings to the proprietary Acapela `libnscube` client library (used subset only), with compile-time struct-layout assertions |
| `lame-sys` | `lame/lame.h` | Legacy minimal bindings to system `libmp3lame` (kept in workspace; MP3 encoding now uses cross-platform `mp3lame-encoder` in `tts-core`) |
| `acapela` | `acapela.h/.cpp`, `Voice.hpp` | Safe Acapela wrapper: connection (RAII disconnect), voice enumeration, `speak()`, batched `synthesize()` with sentence marks, re-exporting `tts-core` modules |
| `elevenlabs` | ElevenLabs API | Online TTS engine via `elevenlabs-rust-sdk`: `.env` config, voice listing, text sanitization, model-quota Unicode batching, `/with-timestamps` (`pcm_22050`), PCM/timestamp merging, MP3 encoding |
| `synthesize` | `synthesize.cpp` | Multi-engine CLI binary: `synthesize help`, `synthesize --elevenlabs voice`, `synthesize [--elevenlabs] [--smil] <sentence-file> <output-dir>` |

## Requirements

- **ElevenLabs mode (`--elevenlabs`) — Windows & Linux**:
  - Rust toolchain + C compiler (MSVC Build Tools on Windows, `build-essential`/GCC on Linux — required once to compile bundled LAME sources in `mp3lame-encoder`)
  - A `.env` file (see `.env.example`) or environment variables:
    ```env
    ELEVENLABS_KEY=thekey
    ELEVENLABS_MODEL=eleven_flash_v2_5
    ELEVENLABS_VOICE=voiceidtoget
    ```
    (`ELEVENLABS_KEY` alone is sufficient for `synthesize --elevenlabs voice`.)
- **Acapela mode (default, without `--elevenlabs`) — Linux only**:
  - Acapela TTS Server installed under `/opt/Acapela/TTS-Server`
    (override with the `NSCUBE_LIB_DIR` environment variable), with the
    TTS server itself running on `127.0.0.1` (command port 6666, data port 6665)
  - `libnscube64` is linked on x86_64, `libnscube` otherwise (same logic as the
    original makefile). The library directory is embedded as an rpath, like the
    makefile's `-Wl,-rpath`.

## Build

```sh
cargo build --release
# Optional non-default Acapela install location:
NSCUBE_LIB_DIR=/custom/path cargo build --release
```

## Run

```sh
# Help
./target/release/synthesize help

# Acapela (Linux only)
./target/release/synthesize sentences.txt output-dir
./target/release/synthesize --smil book.xml output-dir

# ElevenLabs (Windows & Linux)
./target/release/synthesize --elevenlabs voice
./target/release/synthesize --elevenlabs sentences.txt output-dir
./target/release/synthesize --elevenlabs --smil book.xml output-dir
```

Reads a UTF-8 sentence file — either plain text with one sentence per line,
or a JSON object `{ "sentence-id": "sentence", ... }` (detected when the file
starts with `{`; key order is the synthesis order) — synthesizes it with the
hardcoded voice `manon22k` (as in the C++ binary; drop a `lexicon.dic` next
to the executable to have it loaded), and writes:

- `<output-dir>/<input-stem>.mp3` — 22050 Hz mono MP3
- `<output-dir>/<input-stem>.json` — sentence end positions:
  `[{ "result_file", "duration", "bytesize", "endings": [{"id", "bytes", "ms"}] }]`

With a JSON input file, the `endings` `id` values are the input sentence ids
instead of the numeric sentence positions, so the audio can be resynchronized
with the source content. With plain text input, the legacy numeric ids
(`"1"`, `"2"`, ...) are kept.

A DTBook XML file (detected when the file starts with `<`) is also accepted.
The sentences to synthesize are its `<sent id="…">` elements, split into
lots in document order: lot 1 holds every `<sent>` before the first `h1`…`h6`
heading, then each `h1`…`h6` element starts a new lot running until the next
one. Each lot `XXX` (1-based, zero-padded to 3 digits) is synthesized
independently and writes its own pair:

- `<output-dir>/<input-stem>_XXX.mp3`
- `<output-dir>/<input-stem>_XXX.json` — same shape as above, with the
  `<sent>` `id` values as `endings` ids

(e.g. `livre.xml` with 3 lots → `livre_001.mp3`/`livre_001.json`,
`livre_002.*`, `livre_003.*`). The text of a `<sent>` is all its descendant
text with whitespace collapsed to single spaces; tag matching is on local
names, so namespace prefixes are accepted.

Passing `--smil` with a DTBook XML input replaces each lot's `.json` output
with a DAISY 2.02 file set in `<output-dir>`:

- a copy of the source DTBook XML file,
- `{XXX}-{title_text_cleaned}.mp3` and `{XXX}-{title_text_cleaned}.smil` per
  lot (with `dc:format`, `title`, `ncc:timeInThisSmil`, and
  `ncc:totalElapsedTime` metadata, synchronizing the lot's heading target,
  each `<sent id="…">`, and each `<pagenum id="…">` anchor using `par_{id}` /
  `text_{id}` / `audio_{id}` identifiers),
- `master.smil` referencing all lot SMILs in reading order with the total
  duration,
- `ncc.html` (XHTML 1.0 Transitional DAISY 2.02 Navigation Control Center)
  with Dublin Core metadata, `ncc:*` counters/narrator, headings, and
  `page-front` / `page-normal` / `page-special` page entries.

Passing `--for-html` alongside `--smil` replaces the `.xml` extension with
`.html` in every SMIL `<text src="…" />` attribute so an externally generated
HTML counterpart can replace the DTBook XML in the output directory.

For plain text or JSON inputs, `--smil` and `--for-html` are ignored and
`.json` is produced as usual.

Library use:

```rust
use acapela::{AcapelaConnection, speak, synthesize};

let conn = AcapelaConnection::connect(None)?;          // or Some("lexicon.dic".as_ref())
let voice = conn.find_voice_by_name("manon22k")?;

// In-memory synthesis (raw PCM + bookmarks)
let result = speak(&conn, "Bonjour \\mrk=1\\ le monde", &voice)?;

// File synthesis (batched, sentence-marked)
let audio = synthesize(&conn, &content, &voice, "\n", "out.mp3".as_ref())?;
```

## Tests

- **Unit tests** (run on Windows & Linux, offline, no API key or Acapela server needed):

  ```sh
  cargo test --workspace
  ```

  They cover `tts-core` (input/DTBook parsing, JSON/SMIL output, duration math,
  cross-platform LAME MP3 encoding), `acapela` (batch splitting, mark
  injection/merging, language table, trim semantics), `elevenlabs` (`.env`
  config, model quotas, sanitization, Unicode batching, alignment parsing,
  empty-sentence preservation, mocked DTBook → MP3 + SMIL end-to-end) and
  `synthesize` (CLI argument parsing).

- **Acapela integration tests** (Linux + live Acapela server required):

  ```sh
  cargo test -p acapela --test linux_server -- --ignored
  ```

- **ElevenLabs integration tests** (Windows/Linux + valid `.env` + network):

  ```sh
  cargo test -p elevenlabs --test live_api -- --ignored --nocapture
  ```

## Behavior preserved from the C++ implementation

- Batching: content is split into batches of at most 4096 sentences
  (effectively 4095 — the original `(counter+1) == max` quirk is preserved)
  / 64000 characters, force-split on `\vce=speaker` voice changes, to avoid
  server error `-13` (`NSC_ERR_CHANNEL_NOTREADY`) on long content.
- Mark injection: `\mrk=<odd>\ <sentence>[.] \mrk=<even>\` with a
  global mark counter across batches; only even (end-of-sentence) marks are
  reported, remapped to `id/2` with positions offset across concatenated
  batch audio.
- Audio assumptions: 16-bit PCM, mono, 22050 Hz; MP3 encoded constant
  bitrate at the same rate.
- Temp scratch files go to `/dev/shm` when available (platform temp dir
  otherwise); the temp MP3 is copied to the final destination like the C++.
- Voice list ordering matches the C++ (reverse of the server's enumeration
  order, due to its list-prepend behavior).
- Legacy error-code behavior: lexicon load/unload results are ignored
  (the C++ overwrote the code without checking), warnings during `connect()`
  don't fail the connection.

Fixed relative to the C++:

- channel leak on error paths (RAII guard unlocks/closes in all cases),
- lossy `std::wstring` voice-name widening (proper UTF-8 handling),
- unchecked null-voice dereference in the CLI (proper error + exit code),
- hand-rolled fixed-precision JSON (serde; field names/order identical,
  whitespace differs — 2-space instead of the hand-rolled 4-space layout),
- no dead code: `extractPCM()` and the `mpg123` dependency (declared but
  never implemented/used in the C++) are not ported.

## Known limitations

- Untested against a live Acapela server: this port was written and
  type-checked (`cargo check --target x86_64-unknown-linux-gnu`) on
  Windows, where the proprietary libraries are unavailable. The acceptance
  check on the Linux box is: `cargo build --release`, run the CLI on a
  sentence file, and compare the MP3 duration and JSON `endings` counts
  against the C++ `synthesize` output for the same input.
- The CLI voice is still hardcoded to `manon22k` (as in the C++).
