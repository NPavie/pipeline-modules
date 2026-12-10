# Porting `acapela` (C++ / Makefile) to Rust — Migration Plan

Source: `acapela/` (C++17, Linux, Makefile). Target: new top-level `rust/` Cargo
workspace in this repo. The reference attempt in `acapela-rust-copilot/` is ignored.

Constraint: no building on this Windows machine (no Acapela TTS server libs,
no libmp3lame). Code migration only; runtime verification must happen on the
Linux machine with `/opt/Acapela/TTS-Server` installed.

---

## 1. What the C++ project actually is

| File | Role |
|---|---|
| `nscube.h` | C API header of the proprietary Acapela TTS client library (`libnscube.so` / `libnscube64.so`), talks to a local TTS server on `127.0.0.1:6666` (cmd) / `6665` (data) |
| `Voice.hpp` | Generic `Voice<RawVoiceType>` metadata wrapper (only ever instantiated with `NSC_FINDVOICE_DATA`) |
| `acapela.h/.cpp` | The library: connect/disconnect, voice enumeration, `speak()` (in-memory PCM + bookmarks), `synthesize()` (batched file synthesis + MP3 + sentence timing JSON), `encodeMP3Raw()` (LAME), `toJson()` (hand-rolled) |
| `synthesize.cpp` | CLI binary: `./synthesize <input.txt> <outdir>` → `.mp3` + `.json` |
| `test.cpp` | Test binary (hardcoded voice `manon22k`) |
| `makefile` | Linux only; links `-lnscube64` (x86_64) / `-lnscube`, `-lmp3lame`, `-lmpg123`; `-I/-L /opt/Acapela/TTS-Server` |
| `legals/`, `test.txt` | Data files, not code — carried over unchanged |

### External dependencies
- `libnscube` / `libnscube64` — proprietary, **stays a C FFI dependency** (no Rust equivalent exists).
- `libmp3lame` — used by `encodeMP3Raw()` for MP3 encoding (22050 Hz, mono, CBR).
- `libmpg123` — **dead**: `extractPCM()` is declared in `acapela.h` but never defined; the MP3-decode path was replaced by direct PCM callbacks. Dropped.

### Key domain behaviors that MUST be preserved
1. Batched synthesis: content split on `sentencesSeparator` (usually `\n`), grouped into batches capped at **4096 sentences** / **64000 chars**, force-split when a sentence starts with `\vce=speaker` (voice change).
2. Mark injection: each sentence wrapped as ` \mrk=N\ <sentence>[.] \mrk=N+1\ \break\ ` with **odd = start, even = end** IDs, global counter across batches.
3. Server buffer limits: batches avoid Acapela error `-13` (`NSC_ERR_CHANNEL_NOTREADY`) on >~8000 sentences and crashes past ~100k UTF-8 chars.
4. Bookmark events carry byte positions in the audio stream; sentence-end mapping: even IDs → `id/2`, positions offset by accumulated batch byte sizes; warns on missing/gap marks.
5. Audio is 16-bit PCM, 22050 Hz, mono — hard-coded assumptions baked into duration math (`bytes/2 * 1000 / 22050`) and MP3 encoding.
6. Temp scratch file in `/dev/shm/` (Linux-specific).
7. Output JSON shape: `[{ "result_file", "duration", "bytesize", "endings": [{"id", "bytes", "ms"}] }]` with `ms` extrapolated proportionally from byte position.
8. Lexicon: optional `lexicon.dic` next to the binary, loaded/unloaded per channel.

### Bugs/quirks in the C++ NOT replicated (fixed during port)
- `synthesize()` early-error returns skip `nscUnlockChannel`/`nscCloseChannel` (channel leak) → RAII `ChannelGuard`.
- `std::wstring(name.begin(), name.end())` — lossy byte→wchar widening of voice names → proper UTF-8 handling.
- `test.cpp`: `if(!t.code == NSC_OK)` precedence bug; unchecked `selected` deref when voice not found.
- Hand-rolled JSON with `std::fixed` — replaced with serde.
- `encodeMP3Raw` wasteful byte-by-byte buffer copy and double-math size — reimplemented cleanly.
- `nscCHANID` is `unsigned long` (64-bit on Linux) — `repr(C)` width handled explicitly.

---

## 2. Rust structure

```
rust/
├── Cargo.toml                # [workspace]
├── crates/
│   ├── nscube-sys/           # raw FFI to libnscube (hand-written, no bindgen)
│   ├── lame-sys/             # minimal FFI to libmp3lame (8 functions)
│   ├── acapela/              # safe wrapper + domain logic (acapela.cpp port)
│   └── synthesize/           # CLI bin (port of synthesize.cpp)
```

### Dependency choices
- **nscube FFI**: hand-written `extern "C"` bindings for the used subset. `build.rs`
  links via `NSCUBE_LIB_DIR` (default `/opt/Acapela/TTS-Server/lib`), lib name
  `nscube64` on x86_64 else `nscube`, plus rpath. All `cfg(target_os = "linux")`.
- **LAME**: tiny own `lame-sys` matching the existing deployment (system libmp3lame).
- **JSON**: `serde` + `serde_json`, derived structs matching legacy output field-for-field.
- **CLI**: plain `std::env::args` (minimal dep surface).
- No `mpg123` anywhere.

### FFI surface bound (used subset of nscube.h)
Functions: `nscCreateServerContextEx`, `nscGetServerInfo`, `nscCreateDispatcher`,
`nscDeleteDispatcher`, `nscReleaseServerContext`, `nscFindFirstVoice`,
`nscFindNextVoice`, `nscCloseFindVoice`, `nscInitChannel`, `nscLockChannel`,
`nscUnlockChannel`, `nscCloseChannel`, `nscInfoVoice`, `nscAddTextUTF8`,
`nscExecChannel`, `nscLoadLexicon`, `nscUnloadLexicon`.

Structs (`#[repr(C)]`): `NSC_FINDVOICE_DATA` (three `[u8; 255]` arrays, total size
1560 bytes — compile-time asserted), `NSC_SRVINFO_DATA`, `NSC_EVENT_DATA_Bookmark`,
`NSC_EVENT_DATA_BookmarkExt` (`[u8; 50]`), `NSC_SOUND_DATA`, `NSC_EXEC_DATA`,
callback types, `NSC_EVID_*` / `NSC_EVTBIT_*` / `nscRESULT` codes.

### Callback design
`nscExecChannel` is synchronous; a `&mut BatchCollector { audio: Vec<u8>,
sentences: Vec<SentenceMark> }` is passed as `pAppInstanceData` for the duration
of one call, single-threaded, with documented safety invariants on the
trampolines. The `speak()` variant additionally collects bookmark positions and
names. A `ChannelGuard` RAII type does init → lock → … → unlock + close in `Drop`.

---

## 3. Phased migration order

1. **Scaffold** workspace + crates + `build.rs` link config (compiles on Windows with the FFI behind `#[cfg(target_os = "linux")]`).
2. **nscube-sys**: constants, structs, extern fns, compile-time size checks.
3. **lame-sys**: the 8 LAME functions used by `encodeMP3Raw`.
4. **Core types**: `AcapelaError` (+ `error_name_from_code`), `language_code`, `Voice`, `SentenceMark`, `AudioFile`, `Synthesis`.
5. **connection.rs**: `connect()` / RAII `Drop` `disconnect` / `get_voices()`.
6. **speak.rs**: channel guard, lexicon load/unload, mark callbacks, in-memory synthesis.
7. **synthesize.rs**: pure batching logic first (separator split, batch caps, `\vce=speaker` split, mark-tag generation) as pure functions with unit tests; then the batch loop + collector + mark remapping + duration math.
8. **mp3.rs + json.rs**: `encode_mp3_raw`, serde `AudioFile` serialization matching legacy JSON.
9. **CLI bin**: port of `synthesize.cpp`; `test.cpp` ported as `#[ignore]`d integration test.
10. **Docs**: README with Linux build/run instructions and the "cannot build on Windows" caveat.

## 4. Testing strategy (given no build possible here)
- Unit tests (`cargo test`) target pure logic and run on any OS: batching/splitting, mark-tag generation, odd/even ID remapping, missing-mark warnings, language table, JSON shape, duration math.
- FFI-dependent code: `#[cfg(target_os = "linux")]` + integration tests marked `#[ignore]` (require live Acapela server at 127.0.0.1:6666). `NSCUBE_LIB_DIR` env override in `build.rs` for non-default install locations.
- Acceptance checklist for the Linux box later: `cargo build --release`, run CLI on `test.txt`, compare `.mp3` duration and JSON `endings` counts against the C++ `synthesize` output for the same input (timing parity is the goal; byte-exact MP3 not guaranteed).

## 5. Portability notes
- `/dev/shm` stays the default temp dir, with fallback to `std::env::temp_dir()` when absent.
- The two-step temp→`copy_file` dance is preserved for parity; simplify only after validation on Linux.
- Voice names decoded via `CStr` + `from_utf8_lossy`.
