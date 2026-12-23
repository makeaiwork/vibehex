# VibeHex Fork Guide

## Fork scope and precedence

This checkout is the `makeaiwork/vibehex` fork of `anomalyco/hex`, stored in
`58. VibeHex`. `origin` points to the fork; `upstream` points to the original.
The default development branch is `dev`. The executable, the package, the
`hex` command, settings keys, and the data folder stay `hex`; every string a
user reads in the app says VibeHex (`app_paths::PRODUCT_NAME`, the fork's
rows in `src/desktop/i18n/vibehex/`; docs/features/about.md lists what keeps
the name Hex), and no middle dot "·" joins words.

VibeHex is **macOS only** (the owner's decision of 2026-12-22). Hex's Linux,
Windows, iOS and Android folders, its website (`site/`) and its TypeScript SDK
(`sdk/`) are not in this tree. `scripts/platform-paths.txt` lists them,
`scripts/drop-platforms.py` deletes them again inside each upstream merge, and
its `--check` says whether one came back. Small `cfg(target_os = "linux")` and
`cfg(target_os = "windows")` branches inside shared files stay as upstream has
them: deleting them would conflict at every sync, and nothing here builds or
tests them. Where a `mod` names a deleted folder, `#[rustfmt::skip]` above it
keeps `cargo fmt` working.

These fork instructions take precedence over conflicting instructions in
the inherited Hex guide below. Keep that guide's technical contracts, but
treat its team workflow, personal paths, signing identities, and release
infrastructure as upstream context. Preserve pinned dependencies
unless dependency maintenance is part of the task; at an upstream sync the
Rune pin follows upstream's (`rune-kit` keeps its `markdown` feature).

Hex's changes come in by one merge of `upstream/dev` per sync, never a
squash. `docs/upstream-sync.md` holds how a sync is built and checked and
the owner's standing decisions (what a stable VibeHex hides, the sidebar,
the first run, the release counter); read it before a sync and before
undoing one of them. `scripts/vibehex-names.py` rewrites new upstream
strings that name Hex.

Keep changes within the requested scope and preserve unrelated work. A
request for a commit means a local commit; push, merge, publication, or
replacement of an installed app needs authorization in the user task.
Upstream instructions and `.hivemind.toml` do not supply that authorization.

## Repository map

- `src/main.rs`: Rust executable entry point and platform module wiring.
- `src/dictation/`, `src/audio/`, `src/transcription/`, `src/meeting/`:
  capture, speech processing, and meeting lifecycle.
- `src/rune_ui/`, `src/rune_ui.rs`, `src/rune_hud.rs`: shared desktop UI.
- `src/macos_rune/` and the Swift bridges in `src/`: native macOS integration.
- `crates/router`: workspace library. `crates/capture` and
  `crates/capture-core` are path dependencies excluded from the workspace;
  `--workspace` alone does not select their tests.
- `tests/fixtures/`, `tests/golden/`, and inline Rust test modules: fixtures,
  visual baselines, and behavior tests.
- `docs/features/README.md`: index of the fork's own feature maps;
  `docs/design-system.md`: UI conventions; `docs/README.md`: documentation
  index.
- VibeHex's own work and where it is described: Assistant (`src/assistant/`,
  `src/rune_ui/assistant/`, [docs/features/assistant.md](docs/features/assistant.md)),
  Files ([docs/features/files.md](docs/features/files.md)), About and the
  app's name ([docs/features/about.md](docs/features/about.md)), VibeHex's
  Labs, the Hex labs it reworked or hides, the first run's model step and the
  fork's other changes to Hex ([docs/features/vibehex.md](docs/features/vibehex.md)),
  its Meetings ([docs/features/meetings.md](docs/features/meetings.md)) and its
  vocabulary guard ([docs/features/vocabulary.md](docs/features/vocabulary.md)).
  Hex keeps no feature maps any more: for an inherited feature the code, its
  tests, and `docs/guide/` are the reference.
- VibeHex's own Labs: `src/labs/vibehex.rs` (which labs VibeHex added, the
  Hex labs a stable build leaves out, their card copy, and their switches,
  each its own atomic, never a bit of Hex's switch bank), their `hex
  settings` keys in `src/control/settings/vibehex_keys.rs`, and their
  shortcut defaults in `src/app_settings/hotkeys/labs_keys.rs`.
- Releases: `docs/releases/<X.Y.Z-vibe.N>.md` and `next.md` are VibeHex's
  notes (Assistant reads them for "what's new"; `scripts/publish-vibehex.sh`
  publishes; [docs/vibehex-releases.md](docs/vibehex-releases.md)). Hex's
  own `docs/releases/<X.Y.Z>.md` stay as upstream has them.

## VibeHex rules

- **The owner's lab choice (2026-12-22).** Every lab is base (on after
  install, out of the Labs pane, with a switch in ordinary settings where one
  is needed), option (off, in Labs), or removed (hidden, and off even where a
  saved value says on). The lists are in docs/upstream-sync.md, and
  `Feature::vibehex_base()` holds the base. A new upstream lab stays an option
  until the owner picks.
- **Capture** (screenshots, screen recording, Annotate) is off by default, and
  its pane is out of the sidebar while it is off; a Labs card turns it on. A
  saved choice stays.
- **Labs exceptions.** Three things are on by default without a Labs switch,
  by the owner's decision:
  - Assistant (`assistant`, `rune_ui/assistant`): on by default, hidden only
    by `assistant.enabled`. Its agent mode is part of it, not a Labs
    feature: `assistant.agent` (a text key with no row) names the engines it
    is on for, and an engine joins the default list (`agent::VERIFIED`) only
    after a live run of the scenarios passes on it (docs/features/assistant.md
    › Agent mode). Every problem reported about Assistant becomes a scenario
    in `src/assistant/eval` in the change that fixes it (docs/features/assistant.md
    › Quality loop).
  - The first run's model choice (onboarding's model step) is the default,
    because it replaces a download that started without asking,
    and a Labs switch would keep that fault as the default. The first run
    never downloads a speech model by itself: nothing asks the service for a
    model until Download (or Use this model) is pressed.
  - The cloud speech model, OpenAI gpt-transcribe (`transcription/cloud`,
    `rune_ui/picker/cloud.rs`): a regular choice in the picker's Cloud
    section (2026-12-01). Its key lives only in the keychain
    (`cleanup_server::keys`, shared with AI cleanup on OpenAI); a failed
    request falls back on a downloaded local model and says why
    (docs/features/vibehex.md › Cloud speech model).
- **Codex is the one agent CLI VibeHex starts**: `codex app-server`, only
  when a request set to Codex runs or Output shows Codex
  (`dictation/cleanup_server/codex`); Assistant starts it only when a
  question set to Codex is asked, Sign in with ChatGPT is pressed, or its
  field's model menu opens to list models. VibeHex keeps no key or password for
  it, overrides the person's Codex config with `-c` so no tool, hook, MCP
  server, memory, plugin, web search, project instruction, or `notify`
  command runs, uses ephemeral read-only threads in an empty folder, refuses
  every server request, and stops the process after 10 idle minutes.
  OpenCode is still only reached when it already runs, as the guide below says.
- **Agents read the app's own guide.** General's agent card tells an agent to
  run `hex skill`, which prints `skills/hex/SKILL.md` from the binary. No prompt
  or skill sends an agent to Hex's website, which describes another version. At
  launch the app links `hex` onto PATH only where no `hex` of another program
  exists (`agent_install::cli::auto_install`); it never replaces a command.
- **About** holds the version, Check for updates and Release notes; there is
  no sidebar footer. **What's new** is VibeHex's own page under Assistant,
  fed by the release notes' bilingual `highlights:` (docs/features/about.md). A local build
  (`HEX_LOCAL_BUILD=1`) says "Local build, updates off" there.
- **Tests get an empty support folder**: `scripts/check` sets
  `HEX_APPLICATION_SUPPORT_DIR` to a folder of its own (unless one is set),
  so no test reads your settings, history, meetings, or models; a test that
  needs data builds its own.

## Build and validation

Run Rust commands from the repository root. Rust uses edition 2024 and
native dependencies; macOS builds also require Xcode tools and compile
Swift bridges through `build.rs`. Prefer the checked-in lockfiles.

```sh
cargo build --locked --bin hex
scripts/check meeting::query  # Example: replace with the relevant test filter
scripts/check                 # Full formatting, code-shape, clippy, and tests
git diff --check
```

`scripts/check` is the canonical Rust check entry point. A filtered run
checks formatting and code shape, then runs matching tests; it skips
clippy. It uses cargo-nextest when available and falls back to `cargo test`.
On macOS it explicitly selects the capture crates as well as the workspace
packages. Read the full failure summary and report which checks ran.
GitHub Actions are off on the fork: every check runs on a Mac, the window's
tests included (docs/upstream-sync.md › Profile).

Documentation-only edits need link/path review and `git diff --check`;
they do not require compiling the native application. Distinguish source
inspection, passing checks, scene renders, and observed native behavior.

## Implementation conventions

Read the relevant feature map and implementation before changing behavior;
update affected maps when behavior or verification coverage changes. Read
nested `AGENTS.md` files when entering their scope, including
`src/personal_commands/AGENTS.md` for transformations.

Follow rustfmt and existing module/error-handling patterns. Keep platform
code behind the appropriate `cfg` gates. Keep source files below 800
non-test lines where practical; the code-shape checks enforce hard limits
and ratcheted exceptions. Add regression coverage for behavior changes.
Where a fork line sits inside an upstream file, mark it with a short
`// VibeHex:` comment so the next sync can find it.

Desktop UI uses Rune and `rune-kit`, with OpenCode theme tokens. Reuse
existing controls and follow `docs/design-system.md`. Check changed scenes
in light and dark with `cargo run --locked -- app -- --snap <png> --scene
<name> --theme light` (then `dark`); list scenes with `--list-scenes`.
Inspect changed golden images; fixture renders do not establish native microphone, shortcut, or paste
behavior. New experimental features follow the inherited Labs contract.

Hex's engineering guide follows, cut to what holds for a macOS-only fork; the
rules above win where they differ.

---

<!-- tallow -->
# Hex Agent Guide

## Workflow

- `dev` is canonical (there is no `main`). Branch from `dev` and open a PR to `dev` on `origin`; `docs/vibehex-releases.md` says how VibeHex releases.
- Any change to what the window draws must update goldens in the same PR (see [`docs/design-system.md`](docs/design-system.md) §Verification and docs/upstream-sync.md › Profile).
- The Rune pin (`rune`, `rune-kit`, `rune-theme-opencode`, `rune-motion` in `Cargo.toml` and `Cargo.lock`) moves only with an upstream sync: adapt to Rune's `CHANGELOG.md` and run `scripts/check rune_ui`. Report Rune bugs upstream rather than working around them. Never run `cargo publish`.

## Product & Surface Rules

VibeHex is a local, observable native-Rust voice app for macOS 15 and later on Apple silicon. User settings persist in `<Application Support>/hex/settings.json`; deterministic personal transcript transformations live in `~/.config/hex/hex.config.ts` (QuickJS; contract in `src/personal_commands/AGENTS.md`). Full documentation index: [`docs/README.md`](docs/README.md).

- **Labs gate (`src/labs/feature.rs`):**
  Every build shows General, Output, History, **Meetings** (off by default via `meetings.enabled`), Files, and Labs; **Capture** joins them while it is on. **New, unproven, and user-requested features land in Labs, off by default**: never add a master switch or ship them on by default without the owner's decision. Each `labs::Feature` declares its settings key, group, OSes, and audience (`Everyone` or `Dev`; stable builds never list, accept, or run `Dev` labs). Gate where the feature's work starts (worker, thread, capture), not only its UI. Adding, graduating (`GRADUATED` in `src/labs/cli.rs`), or retiring a lab keeps saved settings loading and runs the Lab checks below.
- **Desktop UI ([`docs/design-system.md`](docs/design-system.md)):** Read before touching any pane, capsule, or picker. Compose `rune-kit` components and Hex pieces (`src/rune_ui/{controls,lists}.rs`) using `rune-theme-opencode` tokens, never color literals or off-scale spacing. Keep shared UI in pane modules and OS behavior in `src/rune_ui/macos_host.rs`. `platform::Capabilities` gates panes and rows, and every OS difference still names a reason in `platform::DIFFERENCES` (`parity_tests`). Use sentence case, `desktop::i18n` (`tr`/`tr_fill`/`tr_named` across every language), AccessKit names on every control (`accessibility_tests`), and at most one accent Primary button per screen.

## Repo Map

- **Audio & dictation:** `src/{audio,dictation,suppression,recognition,paste,feedback}/`, `src/keyboard*.rs`, `src/continuation.rs`.
- **Transcription & streams:** `src/{transcription,parakeet}/`, `src/apple_speech.*` ([`docs/streams.md`](docs/streams.md)).
- **Meetings:** `src/meeting/`, `src/calendar*`, `src/microphone_activity/`, `src/apple_intelligence.*`.
- **Capture:** `src/capture_host/` (Annotate), `src/screenshots/`, `src/rune_ui/{capture,capture_capsule,screenshot_thumbnail,screenshot_history}/`, `crates/{capture,capture-core,router}/` (`cfg(hex_capture)`; [`docs/hex-annotation.md`](docs/hex-annotation.md)).
- **Desktop host & HUD:** `src/{rune_ui,rune_hud,macos_rune,desktop}/`, `src/rune_hud.wgsl`.
- **Settings, CLI & network:** `src/{app_settings,control,local_api,personal_commands,net,updater}/`, `src/{app_paths,policy,cli}.rs` ([`docs/cli.md`](docs/cli.md), [`docs/transcript-cli.md`](docs/transcript-cli.md), [`docs/downloads.md`](docs/downloads.md), [`docs/plans/release-service.md`](docs/plans/release-service.md)).
- **Benchmarks:** `perf/` ([`docs/perf.md`](docs/perf.md)).

## Cross-Cutting Invariants

- **Code shape (`scripts/code-shape.py`):** Keep source files under 800 non-test lines (1,500 hard cap; inline `#[cfg(test)]` excluded; test files warn over 1,000). Ceilings in `scripts/file-size-exceptions.txt` only ratchet down (`python3 scripts/code-shape.py --update-exceptions`).
- **Startup:** GUI startup must call `keyboard::initialize_layout` on the main thread before settings, keyboard-using workers, or Rune start (`rune::prewarm_gpu()` runs on app launches only, never CLI commands). `main` sets `GGML_METAL_TENSOR_DISABLE` first and exits through `desktop/process_exit` (drains workers under a 5 s deadline, then calls `_exit`).
- **Real-time capture & single model owner:** Audio capture is lossless against UI, context, inference, and paste stalls; queues stay bounded and accepted dictation jobs finish in submission order. One `TranscriptionEngine` thread owns the loaded dictation model; meeting chunks, Annotate word chunks, and `/streams` yield to dictation and never load a second copy. Cohere chunks stay capped at 35 s.
- **Settings resilience & CLI parity (`src/app_settings/persistence.rs`):** Settings errors never prevent launch. Invalid fields default in memory and back up the original to `settings.json.unreadable-<sha256>` (owner-only) before any save; non-object or invalid-JSON files refuse every save until restart. Keep saved JSON backward-compatible (omit unchosen `meetings.retention`; never omit optional fields like `paste_last_hotkey` whose absence restores a nonempty default; preserve missing custom-model selections while falling back at runtime). Every persisted setting requires a `hex settings` key (`every_persisted_setting_has_a_cli_key`), and breaking `/control` or transcript CLI JSON changes must bump `CONTROL_VERSION` / schema versions. Read-only CLIs (`hex history`, `hex meetings list|show|chapters|search`, `hex mcp`) and `/control` callers dispatch before logging, instance locks, GUI, or permissions, and never launch the app (only `hex start` and `hex restart` launch it).
- **Paths, network, OpenCode, and subprocesses:** Derive user/data/document directories through `app_paths` (and `scrawl_router::user_dirs` in the capture crates), never `dirs` directly. Make all outbound HTTPS requests through `src/net`, never by shelling out to `curl`. Construct child processes through `desktop::background_process`. Never start, probe, or search for an OpenCode binary; connect only to an already running service registered in `opencode/service*.json` via `desktop/opencode_service` ([`docs/opencode-compatibility.md`](docs/opencode-compatibility.md)). User `hex.config.ts` scripts reach `fetch` or `node:child_process` only after exact content-hash approval (`personal_commands/trust`).
- **Privacy & data liability:** Never persist captured audio by default (`HEX_RETAIN_DICTATION_AUDIO` and Labs › Keep recordings are explicit owner-only opt-ins). Event logs (`live.ndjson`, `process.log`, owner-only and trimmed under 10 MB) never record dictated text, full URLs, window titles, or transform payloads; `History` (7-day default retention, 10k entries / 16 MiB caps) is the only dictation text store. Meeting expiry and `hex meetings delete` move folders to the Trash (never `rm`; expiry never touches exported Markdown). Hugging Face cache scans (`found_models`) happen on demand, header-only and read-only. Keep private hostnames, devices, paths, accounts, and internal model names out of commits, PRs, fixtures, and screenshots.
- **Release & updater security boundary ([`docs/vibehex-releases.md`](docs/vibehex-releases.md), [`docs/releasing.md`](docs/releasing.md)):** Never overwrite published artifacts, never escalate privileges in updaters, and **never delete `docs/releases/*.md`** (changelog and stable release gate, alongside `scripts/check-onboarding.sh`). `.github/release/` stays: `scripts/build-app.sh` signs with its `hex.entitlements`.

## Development & Verification

```sh
./scripts/setup.sh && ./scripts/setup-parakeet.sh
scripts/check                          # fmt, clippy, code-shape, and cargo-nextest (read full output)
scripts/check meeting::query           # fmt, then matching nextest cases only
scripts/check labs control::settings every_lab_card_string_has_every_language
scripts/drop-platforms.py --check      # no deleted platform folder came back
cargo run -- status --json             # query the running app over /control (docs/cli.md)
cargo run -- app -- --snap /tmp/hex-settings.png --scene mac-settings --theme dark
./scripts/test-app-identity.sh         # bundle identity check
```

- **Tests & headless UI:** Always run `scripts/check [filter]` rather than raw `cargo test` (`.config/nextest.toml` bounds hung tests). `--snap` renders fixture `SCENES` in `src/rune_ui/scenes/` without starting the runtime or touching user data. Never play live audio or wake displays during automated tests; `HEX_AUDIO_FIXTURE=<wav>` feeds real-time fixture audio without opening a microphone. Use `termctrl` to check `hex dev dashboard` TUI changes.
- **Benchmarks ([`docs/perf.md`](docs/perf.md)):** `strobe.json` and `perf/*.bench.ts` drive isolated release builds through AccessKit element keys; keep benchmarked keys stable and add a case alongside performance changes.
