# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

`AGENTS.md` is the authoritative guide (module map, invariants, release rules). Claude Code loads it as
project instructions; if it is not in context, read it before non-trivial work. This file is the
quick orientation and does not override it.

## Workflow

- VibeHex is a macOS-only fork of Hex. The Linux, Windows, iOS and Android folders, `site/` and `sdk/` are
  deleted (`scripts/platform-paths.txt`, `scripts/drop-platforms.py`); small `cfg` branches for other
  systems inside shared files stay as upstream has them.
- Branch from `dev` and open a PR to `dev` on `origin` (`makeaiwork/vibehex`). There is no `main`. Merging,
  releasing and replacing the installed app need the owner's word.
- New or user-requested features land in Labs, off by default: a `labs::Feature`, a Labs row, and a
  `hex settings` key, gated where the work starts, not only in the UI (`AGENTS.md` › Labs gate).
- Before touching a feature VibeHex added or changed, read [docs/features/README.md](docs/features/README.md)
  and the map it names, and update that map in the same change when behaviour changes. Inherited features
  have no map: read the code, its tests and `docs/guide/`.
- Before touching any pane, capsule, or picker, read [docs/design-system.md](docs/design-system.md): Rune
  only, `rune-kit` + `rune_ui/controls.rs` / `rune_ui/lists.rs`, OpenCode theme tokens, no colour literals.
- What the app says names VibeHex, never Hex, with no middle dot between words; a new string needs rows in
  `src/desktop/i18n/vibehex/`.
- The Rune pin (`Cargo.toml`, `Cargo.lock`) follows upstream's at each sync; don't bump it at the start of a
  work round. `rune-kit` keeps `markdown`.

## Commands

```sh
./scripts/setup.sh && ./scripts/setup-parakeet.sh   # first-time setup
scripts/check                    # fmt, code-shape, clippy -D warnings, every test (nextest)
scripts/check meeting::query     # fmt + code-shape, then only tests matching the filter
cargo run -- listen              # run the listener
cargo run -- status --json       # ask the running Hex (docs/cli.md)
cargo run -- app -- --list-scenes
cargo run -- app -- --snap /tmp/x.png --scene mac-settings --theme light   # headless UI render
git diff --check
```

- Use `scripts/check [filter]`, not raw `cargo test`; it needs `cargo-nextest` and kills hung tests by
  name. Read its output whole (failures are summarized at the end). Exit codes: 10 fmt, 11 clippy,
  12 tests, 13 code-shape.
- `crates/capture` and `crates/capture-core` are excluded from the workspace (`crates/router` is a member);
  `scripts/check` names them explicitly, selecting the root package by `cargo pkgid` because a
  dependency is also called `hex`.
- Any change to what the window draws regenerates its golden images (`tests/golden/`) in the same PR; how is
  in `docs/upstream-sync.md` › Profile. Look at every changed image.
- Iterate on UI with `--snap` scenes (fixtures in `src/rune_ui/scenes/`) in light and dark; a scene
  is not end-to-end proof, and capsules/HUDs have no scene.

## Code shape (enforced by `scripts/code-shape.py`)

- Source files under 800 non-test lines; 1,500 hard cap (legacy exceptions in
  `scripts/file-size-exceptions.txt` only go down).
- Refresh the ratchet with `python3 scripts/code-shape.py --update-exceptions`.
- Keep modules deep; add a seam only when two real adapters exist or a test needs substitution.

## Architecture in one pass

VibeHex is one long-lived Rust process per user (edition 2024, single `hex` binary, CLI via `clap`):
a menu-bar app (`macos_rune`). Closing the window never stops the runtime.

- **Audio → transcript:** `audio` / `dictation/audio` own the authoritative microphone timeline;
  `suppression` (event taps) feeds the shortcut state machine (chords, hold, toggle, double-tap lock). `transcription/engine` is the single thread that owns the
  loaded model and runs every inference in order (live streams, whole clips, background meeting/API work
  that yields to dictation). `parakeet` / `transcription/local_transcriber` / `apple_speech` are the backends.
- **Text → app:** `dictation/modes` and `dictation/processor` apply corrections, optional AI cleanup
  (`dictation/cleanup_server`: built-in model, own server, Codex, OpenAI, OpenRouter; OpenCode only via an
  already running service, `desktop/opencode_service`), and user transformations
  (`personal_commands`: `~/.config/hex/hex.config.ts` run in embedded QuickJS). `paste` inserts via the
  clipboard and restores it; `history` keeps bounded retained output.
- **UI:** `rune_ui` is the one window; `platform::Capabilities` (`src/rune_ui/platform.rs`) decides which panes and rows
  exist, and every OS difference must be named in `platform::DIFFERENCES` (enforced by `parity_tests`).
  OS glue lives only in `rune_ui/macos_host.rs`. `rune_hud` draws the dictation HUD on the GPU.
- **Control surface:** the running app serves an authenticated loopback API (`local_api`, discovery file
  `local-api.json`); `hex` CLI control commands go through `POST /control` (`control`, contract in
  `docs/cli.md`). Every persisted setting needs a `hex settings` key (test enforces it).
- **Features:** `meeting/*` (two-track capture, rolling + final transcripts, notes, MCP via `hex mcp`),
  `capture_host` (Annotate, Scrawl's engine from `crates/capture`) and `screenshots` (both off by default),
  `assistant` (guide answers, settings, recordings), `files` (transcripts of audio and video), `updater/*` (release-service client),
  `labs` (feature registry), `app_settings` (the one `settings.json`; settings errors never block launch).

## Diagnostics

Data root: `~/Library/Application Support/hex`. Logs: `logs/live.ndjson` (state/transcript/outcome events) and `logs/process.log`.
