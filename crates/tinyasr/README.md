# tinyasr (vendored)

The engine of Telegram's TinyASR, copied from
<https://github.com/dkaraush/tinyasr> at
`c2e03f26442ab2e4b9e14c3919a85eede2f86d84` (2026-12-29), Apache-2.0 (`LICENSE`).

- **Why a copy:** crates.io has only 0.1.0, which reads older model files and
  has no vocabulary (`src/context.rs`), and a git dependency would download
  about 2 GB of model weights with the sources.
- **What differs:** the C API (`src/ffi.rs`, `src/lid/ffi.rs`) is left out, and
  `src/lib.rs` and `src/lid/mod.rs` lose the lines that named it. `src/lib.rs`
  allows every lint, and `rustfmt.toml` keeps the files as upstream has them.
- **The engine patch:** `patches/tinyasr-engine-v2.patch` of
  <https://github.com/alesha-pro/tinyasr-server> at `21f5a30` (Apache-2.0,
  Copyright 2026 alesha-pro) is applied, without its C API parts. A clip of one
  or two words is no longer answered with nothing, the vocabulary takes 10,000
  phrases instead of 64, and an index in the ARM kernel no longer underflows.
- **To update:** copy `src/` from the new commit, repeat the edits above (the
  patch only if upstream still lacks it), and
  check that the model files pinned in `src/transcription/tinyasr.rs` still
  load (`version()` in `src/lib.rs` says which formats it reads).
