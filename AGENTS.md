# VibeHex Fork Guide

## Fork scope and precedence

This checkout is the `makeaiwork/vibehex` fork of `anomalyco/hex`, stored in
`58. VibeHex`. `origin` points to the fork; `upstream` points to the original.
The default development branch is `dev`. The executable, the package, the
`hex` command, settings keys, and the data folder stay `hex`; every string a
user reads in the app says VibeHex (`app_paths::PRODUCT_NAME`, the fork's
rows in `src/desktop/i18n/vibehex/`; docs/features/about.md lists what keeps
the name Hex). Where the Hex guide below says to write "Hex" in copy, VibeHex's
copy says VibeHex, and no middle dot "·" joins words.

These fork instructions take precedence over conflicting instructions in
the inherited Hex guide below. Keep that guide's technical contracts, but
treat its upstream team workflow, personal paths, signing identities,
release infrastructure, and dated work list as upstream context. In
particular, its automatic PR merging, installation, and Rune pin updates
are not standing instructions for this fork. Preserve pinned dependencies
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
- `src/macos_rune/`, `src/linux/`, `src/windows/`, and Swift bridges in
  `src/`: native platform integration.
- `crates/router`: workspace library. `crates/capture` and
  `crates/capture-core` are path dependencies excluded from the workspace;
  `--workspace` alone does not select their tests.
- `tests/fixtures/`, `tests/golden/`, and inline Rust test modules: fixtures,
  visual baselines, and behavior tests.
- `sdk/`: Bun workspace containing the TypeScript client and service packages.
  `site/`: Hex's separate React/Vite website. `ios/` and `android/`: Hex
  Mobile, taken from upstream as it is.
- `docs/features/README.md`: capability index (Hex's slim one, with the
  fork's own maps linked from it); `docs/design-system.md`: UI conventions;
  `docs/README.md`: documentation index.
- VibeHex's own work and where it is described: Assistant (`src/assistant/`,
  `src/rune_ui/assistant/`, [docs/features/assistant.md](docs/features/assistant.md)),
  Files ([docs/features/files.md](docs/features/files.md)), About and the
  app's name ([docs/features/about.md](docs/features/about.md)), VibeHex's
  Labs, the Hex labs it reworked or hides, the first run's model step and the fork's other changes to Hex ([docs/features/vibehex.md](docs/features/vibehex.md)).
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
  - The first run's model choice (onboarding's model step) is the default on
    every OS, because it replaces a download that started without asking,
    and a Labs switch would keep that fault as the default. The first run
    never downloads a speech model by itself: nothing asks the service for a
    model until Download (or Use this model) is pressed.
  - The cloud speech model, OpenAI gpt-transcribe (`transcription/cloud`,
    `rune_ui/picker/cloud.rs`; macOS): a regular choice in the picker's Cloud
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
GitHub Actions are off on the fork: Linux tests and golden images run in an
arm64 Ubuntu container (docs/upstream-sync.md › Profile).

For SDK changes, install from `sdk/` with `bun install --frozen-lockfile`,
then run `bun run check`, `bun run test`, and `bun run build` from
`sdk/typescript/`. For website changes, use its own `site/bun.lock` and
`site/package.json`; `bun run build` is the website build command.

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
Golden comparison/regeneration runs on Linux. Inspect changed images;
fixture renders do not establish native microphone, shortcut, or paste
behavior. New experimental features follow the inherited Labs contract.

The upstream engineering guide follows, with the fork precedence rules
above applying throughout.

---

<!-- tallow -->
# Hex Agent Guide

## Workflow

- `dev` is canonical and ships the Rune desktop UI on macOS, Windows, and Linux (GPUI is
  gone; there is no `main`).
- `dev` and `production` accept changes only through pull requests. `.github/`,
  `CODEOWNERS`, `src/updater*`, `app/update-requirement.txt`, `*.entitlements`, and
  release/signing scripts require Dax (`@thdxr`).
- Branch from `dev`, open a PR to `dev`, and merge once it compiles locally without waiting
  on CI (`compile.yml` runs `cargo clippy --locked --bin hex -- -D warnings` on PRs; full
  test suites run in Release's `check`/`stable` channels and manual `check-<os>.yml`
  dispatches).
- Publish app releases from `dev` (`release.yml`). Fast-forward `production` from `dev` only
  to deploy the production site (`deploy.yml`); never commit directly to `production`.
- Any change to what the window draws must update goldens in the same PR: run
  `HEX_UPDATE_GOLDENS=1 cargo test --locked --bin hex rune_ui` on Linux (from macOS,
  dispatch `check-linux.yml` on the branch and take its `golden-actual` artifact), inspect
  every changed image, and commit them with the change.
- Bump Hex's Rune pin (`rune`, `rune-kit`, `rune-theme-opencode`, `rune-motion` in
  `Cargo.toml` and `Cargo.lock`) only in a dedicated dependency PR or when a task needs a
  Rune fix. When bumping, adapt to Rune's `CHANGELOG.md`, update
  `cargoGitDependencies."rune-0.0.1"` (rev and output hash) in `nix/package.nix`, keep
  `windows` at `0.62.2` for `gpu-allocator` in `Cargo.lock`, and run
  `scripts/check rune_ui`. Report Rune bugs upstream rather than working around them. Never
  run `cargo publish` (neither Hex nor Rune is published to crates.io).

## Product & Surface Rules

Hex is a local, observable native-Rust voice appliance (`anomaly.hex`) for macOS with
explicit Linux (X11 and compatible Wayland) and Windows (x64 and ARM64) contracts. Keep
consequential behavior explicit and modules deep. User settings persist in `<Application
Support>/hex/settings.json`; deterministic personal transcript transformations live in
`~/.config/hex/hex.config.ts` (embedded QuickJS; public contract at
`site/public/docs/transforms.md`).

- **Labs gate (`src/labs/feature.rs`, [`docs/features/labs.md`](docs/features/labs.md)):**
  Every build shows General, Output, History, **Meetings** (off by default via
  `meetings.enabled`), **Annotate** (on by default in every build via `capture.enabled`),
  and Labs. **New, unproven, user-requested, and externally contributed
  features land in Labs, off by default** — never add a master switch or ship them on by
  default. Each `labs::Feature` declares its settings key, group, OSes, and audience
  (`Everyone` or `Dev`; stable builds never list, accept, or run `Dev` labs). Gate where the
  feature's work starts (worker, thread, capture), not only its UI. Adding or changing a lab
  requires `HEX_UPDATE_LABS_JSON=1 scripts/check labs::web` (updates `site/src/labs.json`
  for `/hex/labs/<id>`) and `scripts/check labs control::settings`.
- **Feature map ([`docs/features/README.md`](docs/features/README.md)):** Read the index and
  relevant capability maps (`dictation.md`, `capture.md`, `meetings.md`, `labs.md`,
  `own-models.md`, `vocabulary.md`, `control-cli.md`, `transcript-cli.md`,
  `accessibility.md`, `recovery.md`) before changing user-facing behavior, then verify
  against the source. Update an affected map only when user-facing behavior, defaults,
  prerequisites, OS availability, or recovery contracts change — do not narrate internal
  refactors or paste dated test logs. Distinguish implemented behavior, automated checks,
  and physical-device proof limits. Keep future work in [`ROADMAP.md`](ROADMAP.md).
- **Desktop UI ([`docs/design-system.md`](docs/design-system.md)):** Read before touching
  any pane, capsule, or picker. Compose `rune-kit` components and Hex pieces
  (`src/rune_ui/controls.rs`, `src/rune_ui/lists.rs`) using `rune-theme-opencode` tokens —
  never color literals or off-scale spacing. Keep shared UI in pane modules and OS behavior
  in `src/rune_ui/{macos,windows,linux}_host.rs`. `platform::Capabilities` gates per-OS
  panes/rows and every OS difference must name a reason in `platform::DIFFERENCES`
  (`parity_tests`). Use sentence case, "Hex" in copy, `desktop::i18n`
  (`tr`/`tr_fill`/`tr_named` — tests fail if any language is missing), AccessKit names on
  every control (`accessibility_tests`), and at most one accent Primary button per screen.

## Repo Layout

- `src/audio/`, `src/dictation/`, `src/suppression/`, `src/recognition/`,
  `src/keyboard*.rs`, `src/paste/`, `src/continuation.rs`, `src/feedback/`: authoritative
  microphone timeline, bounded stream recovery, pre-roll/release-tail capture, chord state
  machine, foreground context/mode processing, tones, and clipboard-restoring paste
  ([`docs/features/dictation.md`](docs/features/dictation.md),
  [`docs/features/recovery.md`](docs/features/recovery.md)).
- `src/transcription/`, `src/parakeet/`, `src/apple_speech.*`: single-thread
  `TranscriptionEngine` owning the warm model, speculative GPU streaming with whole-clip
  fallback, catalog/custom/HuggingFace-found GGUF models, preparation worker, Silero VAD,
  and `/transcriptions` + `/streams` ([`docs/streams.md`](docs/streams.md),
  [`docs/features/own-models.md`](docs/features/own-models.md)).
- `src/meeting/`, `src/calendar*`, `src/microphone_activity/`, `src/apple_intelligence.*`:
  dual-track meeting capture, rolling pause-cut Parakeet transcription yielding to
  dictation, sample-timeline echo suppression, chapters/notes, retention, and read-only
  `meeting::query` + `hex mcp` ([`docs/features/meetings.md`](docs/features/meetings.md)).
- `src/capture_host/`, `crates/capture/`, `crates/capture-core/`, `crates/router/`: Annotate
  screen/window/area/iPhone capture (`cfg(hex_capture)`, `scrawl-capture` excluded from the
  Cargo workspace), `.hexannotation` packages, dictation-timeline audio sink, and in-process
  OpenCode session routing ([`docs/hex-annotation.md`](docs/hex-annotation.md),
  [`docs/features/capture.md`](docs/features/capture.md)).
- `src/rune_ui/`, `src/rune_hud/`, `src/macos_rune/`, `src/windows/`, `src/linux/`,
  `src/desktop/`: shared Rune window/onboarding/capsules, click-through GPU Dot-scope HUD
  (`src/rune_hud.wgsl`), and single-instance menu-bar/tray/daemon hosts
  ([`docs/linux.md`](docs/linux.md), [`docs/windows.md`](docs/windows.md),
  [`docs/nix.md`](docs/nix.md)).
- `src/app_settings/`, `src/app_paths.rs`, `src/control/`, `src/local_api/`,
  `src/personal_commands/`, `src/net/`, `src/updater/`, `src/policy.rs`: resilient
  `settings.json`, data-root paths, bearer-authenticated loopback API + `hex` CLI
  ([`docs/cli.md`](docs/cli.md), [`docs/transcript-cli.md`](docs/transcript-cli.md)),
  QuickJS user transforms, native TLS/proxy HTTP ([`docs/downloads.md`](docs/downloads.md)),
  release-service updater
  ([`docs/plans/release-service.md`](docs/plans/release-service.md)), and macOS
  managed-preference locks (`site/public/docs/admin.md`).
- `sdk/typescript/` (`@kitlangton/hex`,
  [`docs/specs/local-transcription-service.md`](docs/specs/local-transcription-service.md)),
  `site/` (Cloudflare Worker for `anoma.ly/hex` and `/hex/changelog`), `perf/` (strobe
  benches, [`docs/perf.md`](docs/perf.md)), `ios/` and `android/` (Hex Mobile; shared
  `.hexwords` contract in [`docs/specs/hex-words.md`](docs/specs/hex-words.md)).

## Cross-Cutting Invariants

- **Code shape (`scripts/code-shape.py`):** Keep source files under 800 non-test lines
  (1,500 hard cap; inline `#[cfg(test)]` excluded; test files warn over 1,000). Ceilings in
  `scripts/file-size-exceptions.txt` only ratchet down
  (`python3 scripts/code-shape.py --update-exceptions`).
- **Startup & platform guards:** GUI startup must call `keyboard::initialize_layout` on the
  OS main thread before settings, keyboard-using workers, or Rune start
  (`rune::prewarm_gpu()` runs on macOS app launches only, never CLI commands). macOS `main`
  sets `GGML_METAL_TENSOR_DISABLE` first (avoids M5 Metal tensor-API kernel bugs) and exits
  through `desktop/process_exit` (drains workers under a 5 s deadline, then calls `_exit` so
  C++/Metal static destructors never race live threads). Linux `main` sets `DISABLE_RTKIT`
  before any ALSA/PipeWire stream opens.
- **Real-time capture & single model owner:** Audio capture is lossless against UI, context,
  inference, and paste stalls; queues stay bounded and accepted dictation jobs finish in
  submission order without cancelling or blocking new captures. One `TranscriptionEngine`
  thread owns the loaded dictation model; meeting chunks, Annotate word chunks, and
  `/streams` yield to dictation and never load a second copy of the dictation model. Widen
  `GGML_VULKAN_SHADER_TYPES` in `.cargo/config.toml` before adding a catalog model whose
  weights use tensor types beyond `f32,f16,q8_0,q5_0`. Cohere chunks stay capped at 35 s.
- **Settings resilience & CLI parity (`src/app_settings/persistence.rs`):** Settings errors
  never prevent launch. Invalid fields default in memory and back up the exact original to
  `settings.json.unreadable-<sha256>` (owner-only) before any save; non-object or
  invalid-JSON files refuse every save until restart. Keep saved JSON backward-compatible
  (omit unchosen `meetings.retention`; never omit optional fields like `paste_last_hotkey`
  whose absence restores a nonempty default; preserve missing custom-model selections while
  falling back at runtime). Every persisted setting requires a `hex settings` key
  (`every_persisted_setting_has_a_cli_key`), and breaking `/control` or transcript CLI JSON
  changes must bump `CONTROL_VERSION` / schema versions ([`docs/cli.md`](docs/cli.md),
  [`docs/transcript-cli.md`](docs/transcript-cli.md)). Read-only CLIs (`hex history`, `hex
  meetings list|show|chapters|search`, `hex mcp`) and `/control` callers dispatch before
  process logging, instance locks, GUI, or permissions, and never launch Hex (only `hex
  start` and `hex restart` launch it).
- **Paths, network, OpenCode, and subprocesses:** Derive user/data/document directories
  through `app_paths` (and `scrawl_router::user_dirs` in Annotate crates), never `dirs`
  directly (on Windows `dirs` ignores redirected `USERPROFILE`/`APPDATA`/`LOCALAPPDATA` in
  tests and benchmarks). Make all outbound HTTPS requests through `src/net` (OS TLS, system
  proxy, resumable ranged downloads), never by shelling out to `curl`. Construct child
  processes through `desktop::background_process` (suppresses console flashes on Windows).
  Never start, probe, or search for an OpenCode binary; connect only to an already running
  service registered in `opencode/service*.json` via `desktop/opencode_service`
  ([`docs/opencode-compatibility.md`](docs/opencode-compatibility.md)). User `hex.config.ts`
  scripts reach `fetch` or `node:child_process` only after exact content-hash approval
  (`personal_commands/trust`).
- **Privacy & data liability:** Never persist captured audio by default
  (`HEX_RETAIN_DICTATION_AUDIO` and Labs › Keep recordings are explicit owner-only opt-ins).
  Event logs (`live.ndjson`, `process.log`, owner-only and trimmed in place under 10 MB)
  never record dictated text, full URLs, window titles, or transform payloads — `History`
  (7-day default retention, 10k entries / 16 MiB hard caps) is the only dictation text
  store. Meeting expiry and `hex meetings delete` move folders to the Trash (never `rm`;
  expiry never touches exported Markdown). Hugging Face cache scans (`found_models`) happen
  on demand, header-only and read-only. Keep private hostnames, devices, paths, accounts,
  and internal model names out of commits, PRs, fixtures, and screenshots.
- **Wayland & Linux boundaries ([`docs/linux.md`](docs/linux.md)):** Keep one general
  Wayland path (portals + `wl-copy` + `wtype`/RemoteDesktop; no compositor-specific code,
  raw input devices, or `uinput`, and XWayland only for the input-free HUD or explicit
  `gnome-*` Labs while XWayland already runs). Bind all GlobalShortcuts in one session with
  one `BindShortcuts` call (KDE wipes shortcuts on a second session) and never bind Escape
  on the portal.
- **Release & updater security boundary ([`docs/releasing.md`](docs/releasing.md),
  [`docs/windows-signing.md`](docs/windows-signing.md),
  [`docs/test-builds.md`](docs/test-builds.md)):** Build jobs run repository code with zero
  secrets or OIDC tokens; sign/publish/deploy jobs (`release`, `dev`, `production`
  environments) sparse-checkout only `.github/release/`, pin every action by SHA, verify
  `SHA256SUMS` digests, and treat build artifacts strictly as data. Never overwrite
  published artifacts with different bytes, never escalate privileges in updaters, and
  **never delete `docs/releases/*.md`** (they generate `/hex/changelog` and gate stable
  releases). Onboarding gates every stable release (`scripts/check-onboarding.sh`).

## Development & Verification

```sh
./scripts/setup.sh && ./scripts/setup-parakeet.sh
scripts/check                          # fmt, clippy, code-shape, and cargo-nextest (read full output)
scripts/check meeting::query           # fmt, then matching nextest cases only
scripts/check labs control::settings   # required before merging any lab or persisted setting
HEX_UPDATE_LABS_JSON=1 scripts/check labs::web  # regenerate site/src/labs.json after lab changes
cargo run -- status --json             # query running Hex over /control (docs/cli.md)
cargo run -- app -- --list-scenes
cargo run -- app -- --snap /tmp/hex-settings.png --scene mac-settings --theme dark
./scripts/test-app-identity.sh         # macOS bundle identity check
./scripts/test-install-linux-release.sh  # Linux installer + signature check (x86_64/aarch64)
```

- **Tests & headless UI:** Always run `scripts/check [filter]` rather than raw `cargo test`
  (`.config/nextest.toml` bounds hung tests). `--snap` renders fixture `SCENES` in
  `src/rune_ui.rs` without starting the runtime or touching user data (on GPU-less Linux,
  set `VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json`). Never play live audio or
  wake displays during automated tests; `HEX_AUDIO_FIXTURE=<wav>` feeds real-time fixture
  audio without opening a microphone. Use `termctrl` to check `hex dev dashboard` TUI
  changes.
- **Benchmarks ([`docs/perf.md`](docs/perf.md)):** `strobe.json` and `perf/*.bench.ts` drive
  release builds through AccessKit element keys (keep benchmarked keys stable;
  [`docs/features/accessibility.md`](docs/features/accessibility.md)) using isolated
  `HEX_APPLICATION_SUPPORT_DIR`, `HEX_DISABLE_UPDATES=1`, and redirected
  `HOME`/`USERPROFILE`. Add a benchmark case alongside performance changes.
- **TypeScript SDK (`sdk/typescript`, `@kitlangton/hex`):** User-facing SDK changes require
  a Changeset under `sdk/.changeset/`. From `sdk/`, run `bun install --frozen-lockfile`,
  then in `sdk/typescript/` run `bun run check && bun run test && bun run build && npm pack
  --dry-run`. Releases publish via Changesets and `.github/workflows/release-typescript.yml`
  (`--latest=false`), never direct `npm publish`.

## Diagnostics

- **macOS:** `~/Library/Application Support/hex/` (`logs/live.ndjson`, `logs/process.log`,
  `meetings/`, `annotations/`)
- **Windows:** `%APPDATA%\hex` for settings/install state; `%LOCALAPPDATA%\hex` for
  machine-local logs, models, and annotations
- **Linux:** `~/.local/share/hex` (or `$XDG_DATA_HOME/hex`)
