# Upstream sync

How VibeHex takes changes from Hex (`anomalyco/hex`). The `upstream-sync` skill reads this file
before every sync and writes to it after: the profile says how this fork is built and checked, the
standing decisions are answers the owner has already given, and each sync gets one entry.

## Profile

- Fork: `makeaiwork/VibeHex` (`origin`), branch `dev`. Upstream: `anomalyco/hex` (`upstream`), branch `dev`.
- A sync is one merge of `upstream/dev` on a branch `sync/upstream-<date>`, in its own worktree under
  `/Volumes/DropboxSSD/dev/wt/`. The PR goes to `origin` `dev` and is merged with a merge commit, never
  squashed: a squash loses the merge base and the next sync replays every old conflict.
- Build and checks: `scripts/check` on the Mac runs all of it (fmt, code shape, no leftover platform
  folders, the preset export, clippy, every test, the window's tests and the golden images included).
  Cargo is not on `PATH`; the toolchain lives on the external disk. GitHub Actions are off on the fork.
- After each merge run `python3 -I scripts/drop-platforms.py`: it deletes the folders in
  `scripts/platform-paths.txt` (Linux, Windows, iOS, Android, `site/`, `sdk/`) that the merge brought back.
- Golden images are drawn on the Mac: take upstream's side in the merge, then
  `HEX_UPDATE_GOLDENS=1 cargo test --locked --bin hex golden` (and `exposed_ends`). Upstream draws them on
  Linux, so upstream's copies never match here.
- Tests of the window that only hold on Linux carry `#[cfg(target_os = "linux")]`; upstream's new ones
  assume Linux (the `portal` scene, no unified History), so expect to gate or move some at each sync.
- Assistant's recorded conversations (`rune_ui/assistant/flow_pins.rs`) change when the base or the
  options change: print them with `HEX_PRINT_PINS=1`, read why, then replace.
- A Rune update moves the antialiasing of all text, so nearly every image changes. The skill's
  `golden-review.py` sorts them: images whose layout changed are all looked at, beside the fork's
  image from before the merge; the rest differ only in glyph rendering. The comparison lets 0.2% of
  the pixels differ, so an image can be stale: a regenerated one may show an older change.
- New upstream strings that name Hex: `python3 scripts/vibehex-names.py` rewrites them to VibeHex and
  adds their rows in every language from Hex's own translations (`--check` only lists them).
- A finished meeting has both `transcript.ndjson` and `transcript.md`; test fixtures need both.
- The first push of a sync branch carries upstream's history and the regenerated images and can end
  with HTTP 408: `git -c http.postBuffer=1048576000 -c http.version=HTTP/1.1 push`.
- The owner's builds share one data folder. An older build drops settings it does not know, so the
  owner's `settings.json` is copied aside before a merged build first starts, and the build in
  `/Applications` is replaced soon after.

## Standing decisions

| Area | Decision | Since |
|---|---|---|
| ~~Not taking a feature~~ | ~~It is hidden, not deleted: upstream's code stays in the tree and the fork leaves the row out or off. Deleted code conflicts at every later sync~~ (replaced 2026-12-22) | 2026-11-09 |
| ~~Labs hidden from a stable build~~ | ~~Import audio, Release notes link, Quit closes window, Annotate replay~~ (replaced 2026-11-30) | 2026-11-09 |
| ~~Labs hidden from a stable build~~ | ~~Import audio, Annotate replay (now "Annotate last 15 seconds"), Apple Intelligence cleanup and Voice prompt until they run on the fork's engines, Neutral voice, Rewrite as a prompt, Modes editor, Clean up what I say (and v2), Transcribe dropped audio, Annotate's Auto-send with Jev. Release notes link and Quit closes window left Labs upstream: About always shows Release notes, and ⌘Q quits~~ (replaced 2026-12-22) | 2026-11-30 |
| Fork Labs | A star on the card and a VibeHex chip after the groups. Each fork lab keeps its own on/off switch, apart from upstream's shared bit word, so a new upstream lab can never land on it | 2026-11-09, switches 2026-11-16 |
| App name | Every string a user sees says VibeHex. An upstream string that names Hex gets a VibeHex row in every language (`src/desktop/i18n/vibehex/`) | 2026-11-09 |
| Middle dots | No "·" between words. Upstream strings that use one are reworded with spacing, a colon or brackets | 2026-11-09 |
| Translations | Fork strings stay apart in `src/desktop/i18n/vibehex/`; upstream's tables are taken as they are | 2026-11-09 |
| README | `README.md` is the fork's. Upstream's edits are read for facts and paths are corrected to VibeHex | 2026-11-16 |
| ~~Sidebar~~ | ~~The fork's order, ending with About and Assistant. Version and updates live in About. Upstream's What's new pane is hidden: Assistant tells what is new~~ (replaced 2026-12-01) | 2026-11-16 |
| ~~Sidebar~~ | ~~The fork's order: the panes, Labs, About at the top; at the bottom Assistant, then What's new. Version and updates live in About~~ (replaced 2026-12-22) | 2026-12-01 |
| What's new | VibeHex's own page under Assistant, fed by VibeHex release notes' bilingual highlights and new labs; a dot after an update until opened. Upstream's `rune_ui/whats_new.rs` keeps its lab rows and date headings and its `feed` calls the fork's `whats_new_releases.rs`; its newest-eight feed and Sounds note are gone. Upstream's `LISTS_WHATS_NEW` row after About stays off. The dot moved off Assistant's row | 2026-12-01 |
| First run | The fork's language and model step comes first and nothing downloads before Download is pressed. Upstream's first-run story follows it | 2026-11-16 |
| Meeting recording pill | Upstream's design as it is, with the fork's wording (VibeHex, any notes writer, no middle dots). No Open button is added back | 2026-11-16 |
| Open in the recording pill | Upstream's own "Open in Hex" row in the pill is taken as "Open in VibeHex". The 2026-11-16 rule only meant the fork does not add its own Open button back | 2026-11-30 |
| AI features that only work through OpenCode | They come in hidden from a stable build until they run on the fork's cleanup engines (Codex, OpenRouter, own server, built-in model). A second "clean up" switch is not shown beside AI cleanup: it becomes one more engine | 2026-11-16 |
| Nearby text and the cloud | The owner's rule of 2026-11-16: a lab that is on works with whatever cleanup engine is chosen; the card and the guide say when that is a cloud engine; no separate consent switch (to keep the text on this Mac, run cleanup here); secrets are cut from the nearby text; terminals are read like any app. Built for Rewrite reads nearby text, shown in a stable build again: every engine gets the text (built-in model, own server, Codex, OpenRouter, OpenCode), the card's one muted line names where it goes with the engine chosen now, and known key and token shapes (PEM keys, SSH keys, provider tokens, JWTs, Authorization values, URL passwords, secret-named assignments, long opaque strings) are cut out in the reader thread, best effort. The section leads the user message, ahead of the transcript; a long dictation's first piece gets the text before the cursor, its last the text after. Assistant may turn the lab on. The fork's code is in `dictation/caret_prompt/cleanup.rs`, `dictation/caret_prompt/secrets.rs`, `rune_ui/labs/cursor_context.rs`; upstream files carry short `// VibeHex:` lines: `dictation/caret_prompt.rs`, `dictation/caret_text.rs`, `dictation/processor.rs`, `labs/description.rs`, `control/settings/registry.rs`, `control/settings.rs` (a test), `rune_ui/labs.rs`, `rune_ui/tests.rs`, `desktop/i18n.rs` | 2026-11-16 |
| Text before the cursor near a document's start | A bug in Hex 3.4.0, fixed in the fork and worth sending upstream: `accessibility::text_around_caret` took the start of the text before the cursor with `saturating_sub` on a signed location, so a cursor within the first 1,000 characters asked for a range below zero, which Notes answers with nothing; most fields gave no text before the cursor at all, only the text after it. The fork clamps the start at zero (`before_start`, one marked line and a unit test). Found on 2026-11-17 from the owner's History record. |
| A web field's placeholder is not nearby text | The owner's report of 2026-11-17: in Claude Code's panel in VS Code, History showed a "text before the cursor" the owner had never written. It was the grey suggested message in the empty field: Chromium gives a hint drawn inside a field as the field's value, with the cursor at its end. The fork tells it by the attribute list (`AXEditableAncestor` is listed only for what can be edited; asked for directly it answers for both) in `accessibility/placeholder.rs`, called from `text_around_caret` and `char_before_caret` (two marked lines each, plus the `AXUIElementCopyAttributeNames` declaration). Worth sending upstream with the row below. The owner asked whether the hint should be kept as context: it still feeds Screen vocabulary as text on screen, but it is not given to cleanup as text the person wrote. |
| Screen vocabulary and AI cleanup | The fork gives the window's terms to AI cleanup too, behind `labs.screen_vocabulary_cleanup` (off by default: a cloud engine then receives them; Assistant may turn it on like any setting; a term shaped like a key or a token is never given to cleanup), as a prompt section after the Vocabulary and as terms the vocabulary guard checks. With it on the window is read whatever the speech model; upstream's live-stream rule in `parakeet.rs` stays as it is. The fork's code is in `dictation/screen_vocabulary/cleanup.rs`, `labs/vibehex.rs` and `rune_ui/labs/screen_vocabulary.rs`; upstream files carry short `// VibeHex:` lines: `dictation/processor.rs`, `dictation/screen_vocabulary.rs`, `app_settings/labs.rs`, `labs/catalog.rs`, `control/settings/registry.rs`, `control/settings/requires.rs`, `control/settings.rs` (a test), `rune_ui/labs.rs`, `desktop/i18n.rs` | 2026-11-16 |
| What a dictation read is kept in History | The owner's decision of 2026-11-16: each dictation's History entry also keeps what VibeHex read for it, so it can be looked at and analysed later: the names Screen vocabulary read (the ones AI cleanup was given marked) and the text Rewrite reads nearby text read (secrets cut out), with what cleanup was given of it and whether it was asked again. Shown folded as "What VibeHex read" at the end of the entry's detail. It is written only when the entry is, follows its retention and leaves with it; it never goes to the logs, the local API or Assistant; `hex history --raw --json` prints it. The fork's code is in `history/read.rs` and `rune_ui/history/read.rs`; upstream files carry short `// VibeHex:` lines: `history.rs`, `parakeet.rs`, `dictation/processor.rs`, `dictation/modes.rs`, `dictation/context.rs` (a comment), `control/transcript_cli.rs`, `rune_ui/history.rs`, `rune_ui/scenes/mod.rs` (the `history` scene's fixture), `labs/card.rs`, `labs/description.rs`, `desktop/i18n.rs`, and every literal of `HistoryEntry`, `HistoryDraft` or `Processed` in tests | 2026-11-16 |
| Screen vocabulary skips interface labels | The owner's report of 2026-11-17: in VS Code the 24 names were all the app's own button, tab and panel labels (Code, Panel, Branch, Changes). Upstream's reader keeps the window's text as it is, and also returns where each `AXTitle` and `AXDescription` sits in it (same bounds and byte budget). The content's terms are ranked first as upstream ranks them; a term found only in labels is kept only when it is no ordinary word (mixed case, digits, or missing from macOS's `/usr/share/dict/words`, its lowercase entries, plurals and `-ed`/`-ing` forms included); function words from `/usr/share/dict/connectives` and the app's own name are never terms. The files are read once, lazily; missing, nothing is filtered; no word list is bundled. History says when a lab read and found nothing ("No names could be read from this window.", "This app gave no text near the cursor."). The fork's code is in `dictation/screen_vocabulary/labels.rs`, `history/read.rs` and `rune_ui/history/read.rs`; upstream files carry short `// VibeHex:` lines: `accessibility.rs` (`focused_window_text`), `dictation/screen_vocabulary.rs` (`extract` split from `uncapped`, `from_focused_window`, `started`), `dictation/caret_text.rs` (`started`), `recognition/context_watch.rs` (`finish`), `dictation/context.rs` (`ContextSnapshot::read_tried` and its literals), and the `ContextSnapshot` literals in `windows/context.rs`, `meeting/detection.rs` and `dictation/processor.rs` (a test) | 2026-11-17 |
| Screen vocabulary reads from the field outward | The owner's report of 2026-11-17: dictating into the Claude Code panel in VS Code gave 7 names, none from the conversation, because upstream's breadth-first walk spends its 1,500 elements on the window's chrome (the window is about 6,000 elements and the panel's messages start about 20 levels down). The owner's rule: what matters is the text above the field being dictated into, not the whole window. The fork reads around the focused element first (`accessibility/near.rs`): the field, then at each level above it the siblings before it, last first, then those after it, within 1,000 elements, 24 KB and 100 ms of upstream's budget; upstream's walk in `focused_window_text` then reads the rest of the window with what is left and skips what was read (a few marked lines there). Running text split over elements, links and bold or italic groups is put on one line; code (`AXCodeStyleGroup`) is marked like a title. `WindowText::near` and `labels::rank_near` put the names read around the field first, in the order read. `screen_vocabulary::uncapped` is split into `candidates` and its sort so `in_order` can reuse it, and a token gets `negation` (`Couldn't`). When upstream changes the reader or `extract`, keep its walk and bounds and re-apply these. |
| A star for reworked labs | The owner's request of 2026-11-17: Hex labs the fork reworked carry VibeHex's star too, so people see them as part of VibeHex's own work. Two labs: Screen vocabulary (reads from the field outward, skips interface labels, gives names to AI cleanup) and Rewrite reads nearby text (every cleanup engine, keys and tokens cut out). `Feature::vibehex_reworked` in `src/labs/vibehex.rs`; the card's star says "Reworked in VibeHex" (`rune_ui/labs.rs` `Lab::star`, `store.rs` `vibehex_star`) and the VibeHex chip keeps them; their Guide articles say `vibehex: reworked`. Nothing else treats them as the fork's own: Russian vibe coding, Hex's website and the card line stay Hex's (their titles are the fork's, next row). When a sync brings upstream changes to these labs, keep the mark while the fork's rework stands; drop a lab from the list only once the fork's changes to it are gone | 2026-11-17 |
| Names of the reworked labs | The owner's request of 2026-11-17: the two reworked labs carry names that say they are the improved ones, Enhanced screen vocabulary (upstream's "Screen vocabulary") and Enhanced cursor context (upstream's "Rewrite reads nearby text"). `Feature::vibehex_renamed` in `src/labs/vibehex.rs` overrides `Feature::title`; Hex's match became `Feature::hex_title` (`src/labs/card.rs`, its arms untouched), which Hex's website (`labs::web`, `site/src/labs.json`) still reads. `hex labs` names, settings keys, enum variants and Guide file names stay upstream's; the articles' Asked as keep the old names. The new titles' translations live in `src/desktop/i18n/vibehex/{screen,nearby}.rs`; Hex's rows for the old titles are left as they are. A sync keeps the fork's titles; if upstream renames one of these labs, `hex_title` takes upstream's new name and the card keeps the fork's | 2026-11-17 |
| Assistant's setup and new features | Setup asks at most five new questions for the person's profile and lists the rest under "more to try". Settings that left Labs are asked as one step for their area (meetings), only of people who use it. A feature that improves another is offered right after that one is chosen, and again when the person describes the problem it solves | 2026-11-16 |
| ~~Stop key and YOLO mode~~ | ~~One rule: a dictation long enough for YOLO mode is sent however it ended, by the shortcut or by the Stop key. Escape just after pastes without sending~~ (replaced 2026-11-30) | 2026-11-16 |
| Stop key and YOLO mode | Upstream removed YOLO's minimum length (#1903) and the fork follows: in a YOLO app every dictation is sent, ended by the shortcut or by the Stop key. Escape just after pastes without sending. `labs.yolo_mode_seconds` is gone; an old saved value is read and dropped | 2026-11-30 |
| Assistant's guide | Every feature has an article, upstream's new ones included. A lab that graduates is not dropped from the guide: its article moves to where the feature now lives, with its new setting, and Assistant can still change it and offers it in setup as a setting. Setup's questions follow the new features | 2026-11-16 |
| Version | `Cargo.toml` follows upstream's `X.Y.Z`. The release counter continues across upstream versions: after 3.3.0-vibe.7 comes 3.4.0-vibe.8 | 2026-11-16 |
| Updater | VibeHex stages updates in its own folder name, so Hex and VibeHex side by side never delete each other's waiting update | 2026-11-16 |
| Rune | The pin follows upstream's at each sync; `rune-kit` keeps the `markdown` feature | 2026-11-16 |
| ~~CI, site, SDK, iOS, packaging~~ | ~~Taken as they are. Actions are off on the fork, so no workflow runs~~ (replaced 2026-12-22) | 2026-11-16 |
| ~~Windows and Linux~~ | ~~macOS is the shipped platform. Where a fork feature cannot follow an upstream change there (Telemost on Windows), upstream's fallback is accepted~~ (replaced 2026-12-22) | 2026-11-16 |
| Dropped files | Files handles files dropped on the window. A Hex feature that takes the same drops (Transcribe dropped audio) is hidden from a stable build while Files does that job | 2026-11-30 |
| Clock | Every time the app shows follows the Mac's 12/24-hour choice (System Settings › Region), not the interface language. The fork's rule lives inside upstream's `i18n::clock_time`, so every caller follows it | 2026-11-30 |
| Mode rewrites | A feature that replaces the chosen cleanup engine with Apple Intelligence or OpenCode for some dictations (Neutral voice, Rewrite as a prompt, Modes editor's rewrite) is hidden from a stable build until it runs on the fork's engines | 2026-11-30 |
| Cloud speech model | The owner's decision of 2026-12-01: OpenAI gpt-transcribe is a regular choice (not Labs) in the picker's Cloud section, macOS only, for dictation, Files, meetings and the local API; the audio, the vocabulary terms (as keywords), the window's names and an optional recognition prompt go with it, keys and tokens cut; its key is AI cleanup's OpenAI key in the keychain, never in settings, logs, the local API or Assistant; a failure falls back on a downloaded local model and says why; no live text. AI cleanup gained OpenAI as an engine with the same key. The fork's code is in `transcription/cloud.rs` and `cloud/`, `rune_ui/picker/cloud.rs`, `control/settings/cloud_keys.rs`, `desktop/i18n/vibehex/cloud.rs`; upstream files carry short `// VibeHex:` lines: `transcription.rs` (`Transcriber::Cloud`), `transcription/definitions.rs` (`ModelRuntime::Cloud`, the catalog entry), `transcription/models.rs` (the id, `picker_models`, `is_installed`), `custom_models.rs` and `found_models.rs` (match arms), `parakeet.rs` (the fallback note), `dictation/modes/output.rs` (History's model line), `app_settings.rs` (`cloud_speech`), `rune_ui/picker.rs`, `picker/list.rs`, `picker/facts.rs`, `rune_ui/general.rs`, `rune_ui/platform.rs` (`cloud_speech`), `rune_ui/live_text.rs` (the notice), `rune_ui/scenes/mod.rs`, `local_api.rs`, `desktop/i18n.rs` | 2026-12-01 |
| One cleanup | AI cleanup is the only cleanup the person turns on. Hex labs that clean up text beside it (Clean up what I say, its v2 tagger) are hidden from a stable build; their code stays | 2026-11-30 |
| Platforms | The fork is macOS only. The Linux, Windows, iOS and Android folders, Hex's website (`site/`) and the TypeScript SDK (`sdk/`) are deleted, and `scripts/drop-platforms.py` deletes them again after each merge. Small `cfg` branches inside shared files stay | 2026-12-22 |
| Not taking a feature | It is hidden, not deleted: upstream's code stays in the tree, because deleted code conflicts at every later sync. The one exception is the platform folders above | 2026-12-22 |
| Labs | The owner sorted every lab into base (on after install, with a switch in ordinary settings where one is needed), option (off, in Labs) and removed (hidden, and off even where a saved value says on). The three lists are in the 2026-12-22 entry. A new upstream lab stays out of the base until the owner picks | 2026-12-22 |
| Turning the base on | Once, for everyone, at the first start after the update, saved choices included; What's new lists it and says where to turn each off. After that nobody's choice is touched | 2026-12-22 |
| Screenshots, recording, Annotate | Kept, off by default, and not in the sidebar while off; turned on from Labs. A saved choice stays | 2026-12-22 |
| Settings window | Upstream's new window with the fork's panes. Top: VibeHex's logo and the fold button, the search field under them (⌘K; a magnifier in the folded rail; results take the panes' place while searching). Coloured tiles: Output blue, History orange, Meetings green, Files teal, Labs violet, General and About grey. Labs stays as two-column cards. "Use VibeHex from your coding agent" stays in General, with VibeHex's own instructions | 2026-12-22 |
| Sidebar | The panes, Labs and About; at the bottom Assistant, a white face with blue eyes (a thin grey outline in light), with What's new as a newspaper icon at the right of its row, above the face when folded. Upstream's version and credit footer stays off: updates live in About | 2026-12-22 |
| Speech with no transcript | A recording a cloud model failed to transcribe may be the only copy: it is written at once and no size or count limit drops it | 2026-12-22 |

## Syncs

### 2026-12-22: upstream be96f54e (Hex 3.6 to 3.9.1 and later)

- Base: 14aa26be (sync of 2026-11-30). Fork at 5a5b562a (3.5.2-vibe.9). Branch `sync/upstream-2026-12-22`.
- Size: 608 upstream commits; surveyed at d4e94437 with 313 conflict hunks in 117 text files, 14 modify/delete,
  169 binary files. One merge.

**Order**: window tests move from Linux to macOS, the merge, the platform folders go, the window and the
lab choice, checks, a test build for the owner. The PR waits for the owner's look.

**Lab choice** (the owner's answer of 2026-12-22)

- Base: Files, AiCleanupServer, CleanupProgress, Playback, VocabularyPasteList, CollapsibleSidebar, ScreenVocabulary, CursorContext, VocabularyQuickAdd, LowerEveryApp, FailureNotices, LearnFromCorrections, PauseBrowser, ConfirmLongCancels, FillerWords, OutputFixes, SmartSpacing, RecentDictations, HistoryStats, PasteLastPicker, LiveChapters, TranscriptEdits, MeetingSpeakerNames, CalendarSelectAll, MeetingIndicatorDisplay, MeetingPause, MeetingExcludeDictation, MeetingRetranscribe, CancelAnyMode, VocabularySpellings.
- Option: RussianVibeCoding, StopShortcut, LiveText, NotchIndicator, Appearance, VoiceIsolation, SpeakersOnly, FasterLiveText, KeepMicrophoneOpen, HideMenuBarIcon, VocabularyFiles, SpokenSymbols, SpokenFormatting, YoloMode, ReturnToApp, KeepOnClipboard, ApiProcessing, ApiTimestamps, KeepRecordings, CalendarMenu, MeetingAudioSource, MeetingMicrophoneMute, StopAnyCallRecording, HideMeetingMenuBarTimer, MouseShortcuts, CapsLockDictation, MicrophoneKeyAlone, TapOrHold, DoubleTapModifiers, MoreDictationShortcuts, SidedChords, HoldThroughKeys, DictationMenu, KeyboardModelSwitching, ModelSwitchShortcut, UnloadIdle, BenchmarkDetails, PickerSortFilter, ParakeetUltra, Screenshots, UnifiedCapture, ScreenRecording, ScreenshotAutoClose, SpeakerDiarization, MeetingShortcut, MeetingTags, HideUnansweredInvites, MeetingApiStatus, MeetingLifecycleEvents, OnlyMyLanguages, AirpodsStereo, BackupMicrophone, LocalOcr, SoundAlikeVocabulary, SkipShortRewrites, ToggleStopImmediately, KeepCancelledWords, StartInMenuBar, LiquidGlassHud, HistoryActions, Cohere2 (a model, not a lab), RiseAndFallSounds, KeepBluetoothMicWarm, TechWords.
- Removed: StopPhrase, VocabularyMenu, HudHeight, IndicatorFollowsMouse, CopyOnly, DictationStyle, Signature, ClipboardPhrase, HistoryStatsStrip, CopyDictationAudio, SecondDictationShortcut, MiddleMouseDictation, SectionKeyAlone, PauseMenu, PickerDownloaded, ModelInPlace, KQuantModels, CopyCaptureZip, AnnotateAgentTools, AnnotateAgentInstall, AnnotateShortcutPastes, AnnotateLastSession, AnnotateRepeatSend, AnnotateArrowSuggestions, MeetingImportCli, ClassicIndicator, ShortcutPicksMode, PasteDictationAudio, ItalianCleanup, DictationMic, HorizonTyping, Translate, CleanupTagger, MeetingImport, DropTranscribe, ModesEditor, VoicePrompt, PromptRewrite, NeutralVoice, CleanUpWithAppleIntelligence, AnnotateReplay.

**Decisions**

- Meetings: Transcribe again keeps old answers in Requests; a citation of a replaced transcript lights
  the passage at its time instead of exact words.
- Chunking: upstream's chunker with the fork's sizes, so the cloud model keeps its long pieces.
- Enhanced screen vocabulary keeps the fork's reading; upstream's document names and short terms are ported in.
- Skip short rewrites gets its word limit outside the hidden Modes editor.
- Retention also trashes `microphone.echo-cancelled.wav`, copies already left behind included.

**Fixed after the merge**

- The local API answered a refused request and closed with the body unread, so on a Mac the client saw a
  reset connection instead of the reason: it reads a small body first.
- Search in the window had lost Notes (Written by, Reasoning, Summary prompt), Questions about a meeting,
  Files' Reasoning rows and Codex's plan usage; the built-in cleanup models are found too.
- Setup on a Mac no longer asks about Terminal paste, a Windows card.
- A long spelling ran out of Assistant's vocabulary card in a narrow window.
- The recording pill dropped "Screen Recording permission is off for VibeHex", three characters over its limit.
- Rise and fall sounds need their lab only when that theme is the one chosen.
- Seven base parts have no switch in ordinary settings (AiCleanupServer, CollapsibleSidebar, Files,
  MeetingPause, MeetingRetranscribe, Playback, VocabularyPasteList). Someone who turned one off could not
  turn it on again: its Labs card is back while it is off.
- A settings link to Annotate or Screenshots while capture is off opens the Labs card that turns it on.
- The preset exporter knows the keys that left Labs (`screen_vocabulary`, `meetings.live_chapters`).
- Golden tests that ran only on Linux (capsules, editor, recording, HUD) run on the Mac, so nothing the
  window draws goes unchecked.
- The recording card set length and size apart with a middle dot; it is space now.
- "Back to Assistant" no longer touches the pane's title.
- Tests read Codex's model names from the real data folder, so golden images depended on the computer;
  tests keep no list now.
- Search offered "Summary prompt" while its row was hidden (no writer chosen).
- Four window tests run side by side instead of Hex's two, and golden tests get more time: Hex's limits are
  for its CI runners.

**Deferred**

- `ROADMAP.md`, `docs/releasing.md` and other Hex documents still name the deleted folders: they are
  upstream's text and are left as they come.
- The long press of the middle mouse button left with Middle-mouse dictation (removed).

**Checks**

- On the Mac: `scripts/check` (format, code shape, lints for every package, 7,521 tests, golden
  images; five slow tests ran out of time on a busy Mac and passed when run again), `drop-platforms.py --check`, `vibehex-names.py --check`, the preset exporter's tests.
- One failure is Hex's own: `capture-core`'s
  `a_busy_picture_stays_under_the_rate_ceiling_on_the_hardware_encoders` expects its picture to need more
  bits than this Mac's encoder gives it. The ceiling itself holds.
- Golden images: every one whose layout moved was looked at.
- A copy of the owner's settings, read and saved as a stable build: no key lost, the base on, the options
  the owner had on still on. In the same copy all 11 meetings and 3,603 dictations open.
- The signed app builds. Not run by hand yet: dictation, a recorded call, screenshots. That is the owner's
  test build.


**After the sync: GigaAM v4 and GigaAM Multilingual v2** (branch `feat/gigaam-v4`, stacked on the
sync because they need the engine at 0.6.0)

- The owner asked for both on 2026-12-22, closing the item deferred on 2026-11-30. That item said
  "in Labs, off by default"; they went into the model list instead, as Cohere Transcribe 2 did: a
  model does nothing until someone picks and downloads it. GigaAM v3 stays. On
  2026-12-23 the owner made v4 the one recommended for Russian; saved choices are not touched.
  Hex recommends v3, so keep v4 in `choices_for_runtime` at the next sync.
- Quality run (FLEURS Russian test, 775 clips, the app's dictation path, M4 Pro, one scorer for
  all; wrong words): GigaAM v3 4.49%, v4 3.52%, Multilingual v2 3.15% (language set to Russian),
  Parakeet v3 5.43%, Orukeet 5.48%.
- Found in the owner's test build: "VibeHex 2" 3.9.1 took the published 3.5.2-vibe.9 for an update
  and would have put it in its own place at quit. Side-by-side copies no longer update themselves.
- The sidebar's update is a card (the owner's pick of three, 2026-12-23): title, What's new in the
  version, one button. Hex has a button with the first three changes under it; keep the card at the
  next sync.

**TinyASR** (branch `feat/tinyasr`, 2026-12-30, asked for by the owner)

- In the model list, not Labs, for the same reason as GigaAM v4. Not recommended for any language.
  The engine is vendored (`crates/tinyasr/README.md` says why and how to update). One catalog row;
  the file follows the language (`src/transcription/tinyasr.rs`). Auto picks among English,
  Russian, and Ukrainian with its own detector. No live text, though the engine can do it.
- FLEURS Russian test, 775 clips: 5.89% wrong words (the engine alone, beam 4, a similar scorer
  to the GigaAM run above, not the same run); 139 times real time on an M4 Pro with 4 threads.
- The vocabulary found 93 of 109 hard names against 9 without it. On 24 Russian phrases with 84
  English words (a synthetic voice) it got 67 right against 38. The engine read 64 phrases; now
  1,000, which cost nothing in wrong words and a third more time.
- Russian and Auto use alesha-pro's fine-tune TinyASR-RU-IT (the owner, 2026-12-31); English and
  Ukrainian keep Telegram's file. Telegram's against it, wrong words: people reading Russian with
  English words (CS-FLEURS, 337 clips) 23.7% and 17.4%, FLEURS Russian 5.9% and 6.1%, Ukrainian
  6.8% and 6.3%, English 7.6% and 9.0% (141 clips). The same 84 English words, by a scorer that also
  splits hyphens: 40 and 54, with the vocabulary 69 and 76.
- The same author's engine patch is in our copy. Without it Telegram's file answered 10 to 13 of 48
  one or two word clips with nothing; with it none, and nothing was made up on 40 clips of silence
  and noise. The dots the engine puts where a clip stops become a full stop (`settle_end`).
- Russian's second suggestion is TinyASR instead of Whisper large-v3-turbo (the owner,
  2026-12-31): keep it in `choices_for_runtime` at the next sync, as GigaAM v4. The same recordings
  through the app, wrong words on Russian with English words (329 clips): GigaAM v4 9.8%, TinyASR
  17.4%, Orukeet 23.8%, Parakeet v3 24.0%. Of the 84 tech terms, spelled right without and with the
  vocabulary: TinyASR 54 and 76, Parakeet v3 11 and 11, Orukeet 10 and 10, GigaAM v4 4; they write
  most of them in Cyrillic. Whisper was not run.
- Tried and dropped: a second pass in English where the Russian one is unsure. At the setting that
  gained the most it got 44 of those 84 right against 37, with 35 wrong replacements, and would
  have changed 32 of 48 plain Russian clips.

### 2026-11-30: upstream 14aa26be (767 commits, Hex 3.5.0 to 3.5.2)

- Base: 5f01839e (sync of 2026-11-16). Fork at baed9705 (3.4.0-vibe.8). Branch `sync/upstream-2026-11-30`.
- Size: 363 conflict hunks in 126 text files, 12 modify/delete, 100 binary files. Upstream's commits:
  404 touch nothing the fork changed (Android is new, iOS, site, SDK), 271 meet a conflict.
  One merge.

**Taken as it is**

- Dictation: paste about 136 ms sooner, Paste Last picker, pause chunks encoded during long
  captures, the doomed Unified English stream skipped, Mandarin-English and Qwen3-ASR 1.7B,
  Russian Whisper credits dropped, ? and ! kept with No final period, retired event taps, the
  SecondaryFn chord, the warm microphone released while the screen is locked, the start tone,
  OpenCode model retries, the engine's `ModelSlot` (it replaces the fork's `Follow`).
- Vocabulary: up to 128 terms, Normal boost 2.5 → 1.5 and Light 2.0 → 1.0, biasing always on
  (the owner's answer: upstream's values as they are), column labels in the sheet, Vocabulary files.
- Meetings: recordings with no speech go to the Trash, calendar matching, speaker names (Slack
  huddles, voiceprints), the Calls sheet, one setup screen, stop when the call ends on Windows and
  Linux, delete from the CLI, the system tap rebuilt, notes in the transcript's language.
- Annotate and screenshots: recording toolbar, agent tools and skill install, `.hexannotation`
  packages, tabbed pane, menu bar entry, routing labs, auto-close cards.
- History: stats chart, dictations and captures searched together, joining selections.
- Shell: updater state machine, ⌘F find, one Sounds row (Kalimba, Classic keys), macOS 27.3
  permissions, `hex restart`, modal sheets that scroll in a short window, the HUD dock that keeps
  overlays apart. Windows and Linux fixes. Rune pin 9d4b4636. CI, site, SDK, Android, iOS.

**Decisions** (the owner's answers of 2026-11-30; lasting ones are in the table above)

- YOLO: upstream's, every dictation is sent. The fork's time picker goes.
- Neutral voice, Rewrite as a prompt, Modes editor: hidden until they run on the fork's engines.
- Clean up what I say (v1 and v2): hidden.
- Transcribe dropped audio: hidden, Files handles drops.
- Meetings always in the sidebar, with its setup page while off. Captures moves into Annotate's
  tabs. The sidebar still ends Labs, About, Assistant.
- Calls: upstream's sheet; Telemost appears after its first call (or a rule saved by Assistant).
- Clock: the Mac's 12/24-hour setting everywhere; `meeting/hour_cycle.rs` folds into `clock_time`.
- Recording pill: upstream's Open row as "Open in VibeHex".
- Hungarian, Turkish, Traditional Chinese: shown. This sync translates the fork's lab cards and
  the VibeHex naming rows into them; Assistant, Files, About and the setup stay English there until
  a follow-up PR.
- CLAUDE.md: the release freeze is lifted, the folder rules upstream dropped go, the Rune line
  says the pin follows upstream at a sync.

**Applied from standing decisions** (not asked)

- New strings naming Hex → VibeHex in every language; new middle dots reworded (`· Local build`,
  the status item's meeting line, History's model line, screenshot sizes, `lower is better`).
- What's new stays hidden. Release notes link and ⌘Q closing the window left Labs upstream:
  About always shows Release notes.
- Auto-send with Jev (Annotate) hidden: it works only through OpenCode.
- `.hexannotation` keeps its type identifier; `build-app.sh` names it "VibeHex Annotation".
- Assistant's guide: about 40 new lab articles; 12 graduated or retired labs (Meetings, Vocabulary
  biasing, History multi-select, Picker active first, Settings search, Release notes link, Shell
  completions, Print start, App model switching, Browser access, Quit closes window, Playground)
  move into topic articles or leave. Screen vocabulary's upstream name is now "Words on screen";
  the card keeps "Enhanced screen vocabulary" and the article gains it in Asked as.
- Version 3.5.2; the next release is 3.5.2-vibe.9. rune-kit keeps `markdown`.

**Fork work carried onto upstream's new structure** (technique, no question)

- Labs: upstream's `define_features!` table and switch bank; the fork's 10 labs become rows,
  `vibehex::store` joins `store_all`, the Russian vibe coding preset's edge goes into `set`,
  `control/settings/access.rs` also refuses labs a stable build hides.
- Shortcuts: Stop and Add to vocabulary become `SlotDescriptor` rows and `TapPolicy` claims;
  Add to vocabulary's arm goes into `capture_actions.rs`.
- Dictation: `Processed.read`, `DictationProcessing.model` and History's read threaded through
  upstream's `DeliveryInput`; the fork's engine branch also gets Dictation style; Enhanced screen
  vocabulary keeps its walk from the field outward and drops upstream's focused seed, keeps the
  `AXMainWindow` fallback and takes upstream's short saved terms; paste helpers move to
  `paste/macos.rs` and honour a refused keystroke.
- Meetings: the fork's tabs, player and citations ported into upstream's `meetings/detail.rs`
  with its new line delete, speaker names and silent-microphone warning; one turn-joining rule
  (upstream's `turn.rs`) extended with word times and line ranges; `TranscriptEntry` gets `words`
  beside `speaker`; Assistant and Requests use the speaker labels; the notes writer named in the
  capsule and pane is the engine that writes (Codex, OpenRouter, own server, built-in model).
- Audio: the fork's lowering on outputs without volume (every app, players) and the stop tone's
  timing on upstream's `EffectHolds`.
- Shell: About's notes for every release since the installed one, on every channel; the update
  sheet on upstream's `Modal`; History's Assistant mark in the unified rows; first run keeps the
  fork's model step and takes upstream's hidden unrunnable models, failing picks and `RelaunchState`.
- HUD: the cleanup plate still takes the HUD's place, hooked into `set_presence`.
- Microphone driver: the fork's own `driver-requirement.txt` and test team (Voice filter is a Dev
  lab, nothing a stable build shows).
- Docs: AGENTS.md takes upstream's 215 lines; the fork's rules move into its VibeHex header.
  `docs/features/README.md` and `labs.md` take upstream's slim index; the fork's notes go to its
  own maps. Old release notes stay as written; their test accepts retired labs and keys.
  `scripts/vibehex-names.py` learns upstream's new tables and languages.

**Order of work**

1. Merge in the worktree; registries and the labs table first, then dictation, meetings and
   audio, shell, capture, docs, then Cargo.lock and versions.
2. One commit each after the merge: the owner's choices, fixes because of the merge, guide and
   translations, regenerated images.
3. Checks as in Profile: `scripts/check` on macOS; Linux tests and golden images in the
   container; the capture capsule's images on the Mac; every image with a layout change looked at;
   `vibehex-names.py --check`; the owner's settings copy through the new build.

**Follow-up after this sync**

- Assistant, Files, About and setup in Hungarian, Turkish and Traditional Chinese.
- Neutral voice, Rewrite as a prompt and the Modes editor on the fork's engines (with Voice prompt
  and Apple Intelligence, still open from 2026-11-16).
- Split the eight files the merge pushed over 1,500 lines (ratcheted in
  `scripts/file-size-exceptions.txt`): `rune_ui/scenes/mod.rs` (1,779) first, then
  `rune_ui/history.rs`, `rune_ui/labs.rs`, `desktop/onboarding.rs`, `rune_ui.rs`,
  `rune_ui/controls.rs`, `rune_ui/modes.rs`, `capture_host/routing.rs`.
- GigaAM-v4 and GigaAM-Multilingual-v2 (the owner's request of 2026-11-30): wait until
  handy-computer/transcribe.cpp#285 (Zapformer) is merged and released, then move the engine pin,
  add both in Labs, off by default, with a Russian quality run and a check of every other model.
- Assistant's chat fixtures still say Meetings is "in Labs" and name "Detected calls"; the cards
  around them are right. CLI descriptions in `labs/description.rs` still say "Hex" as before.

**What happened** (merge in `/Volumes/DropboxSSD/dev/wt/sync-upstream-2026-11-30`)

- Upstream moved two commits past the survey (#3162, #3164); the merge took 14aa26be.
- Six area agents resolved their files; the lead took the shared ones (Cargo, build.rs, nextest,
  size exceptions, the i18n tables). About 40 compile breaks had no marker.
- Fixed because of the merge, beyond the plan: upstream made `transcription.model` and
  `transcription.language` read-only for `hex settings set`, so every Assistant card that changed
  the model was refused (`control::settings::unavailable_to_cards` lets cards set them, as
  `apply_all` does); Download on a model this build can't run went to an empty download page (now
  the row fails with its reason and Try again); Select lines in a meeting started a selection on
  the Summary tab nobody could see (it opens Transcript); the Labs page needed a frame only for its
  chips' width, which broke Assistant's lit place; Signature's default is "Sent from VibeHex";
  Transcribe dropped audio hides only on macOS, where Files takes the drops; the fork's badge
  "Suggested" met upstream's group header of the same name (now "Recommended").
- The guide's whole-text budget is 55k tokens (was 50k): 40 new short articles took it to 53k.
- The fork's notes that lived in Hex's long feature maps are in `docs/features/vibehex.md`.
- "Set me up like Denis" re-exported from the owner's settings (91 terms; Monki and DingDone
  stay out; Also pause the browser is dropped while While dictating lowers volume, the owner's
  choice of 2026-12-01, and `scripts/export-preset` keeps that rule).

**Checks**

- macOS `scripts/check`: fmt, code shape, clippy, every test (see the final run in the PR).
- Linux (arm64 Ubuntu 24.04 container): clippy clean; every test passes but the two that refuse
  root (the installer move and the read-only agent install folder), which pass as an unprivileged
  user.
- Golden images: about 390 regenerated (324 on Linux, the capture capsule's on the Mac); 205 with
  a layout change were looked at one by one beside the fork's image from before, the rest differ
  only in glyph rendering. Seen: VibeHex everywhere, no middle dot, no side bars, the fork's panes,
  star and chip intact. Upstream's own changes kept: Kalimba and Classic keys, the new capsules.
- `python3 scripts/vibehex-names.py --check`: nothing to rename.
- Not run: Windows, a real dictation and meeting in the merged build, the first run with a real
  download. The owner tries the build before the PR is merged.

### 2026-11-16: upstream 5f01839e (173 commits, Hex 3.4.0)

- Base: a65a5e37 (sync of 2026-11-09). Fork at 6c218b7c. Branch `sync/upstream-2026-11-16`.
- Size: 218 conflict hunks in 78 text files, 133 golden images. 103 of upstream's commits meet the
  fork outside the shared lists, so the sync is one merge.

**Taken as it is**

- Dictation: keep an interrupted dictation, keep it for Paste Last when a paste fails, key shortcuts
  under secure input, dead-key shortcuts, the microphone key, double-tap on a lone modifier, more
  dictation shortcuts each with its own mode, Return and Escape while holding, YOLO mode, return to
  the starting app, speakers-only for While dictating, quiet-speech and long-clip fixes.
- Models: speech model per front app, custom model fixes, smaller model files, real download stages,
  waiting for another process's download.
- Meetings: ten labs graduate into normal behaviour and Meetings settings, notes in their own file,
  Teams web calls, a browser recording ends when its page names another call, upcoming meetings in
  the menu bar, quiet microphone chunks raised, OpenCode's default model when none is chosen.
- History and captures: select several dictations, ask before deleting, play and copy kept audio,
  annotations and replays in Captures, captures as a zip, choose the save folder.
- Settings: saves keep other writers' changes and unknown keys, refuse to save after an unreadable
  load, sorted keys, sound volume slider, Reset on shortcut rows, appearance setting.
- CLI and API: `hex transcribe` for any media file and long files, shell completions, browser access
  to the local API, word timestamps, `dictation start --print`.
- Logs capped at 10 MB. Windows and Linux fixes. CI, site, SDK, iOS.

**Decisions** (the owner's answers; the lasting ones are in the table above)

- First run: the fork's model step, then upstream's story. A run counts as finished by upstream's
  rule (the last button, or Continue without a model); the fork's Skip and Set up with Assistant still
  finish it. Continue without a model asks for each missing permission on its own page and then
  closes the first run; it does not show the Ready page.
- What's new pane: hidden.
- Meeting pill: upstream's, no Open button.
- Apple Intelligence cleanup, Voice prompt, Cursor context: hidden from a stable build in this sync;
  connected to the fork's engines in the follow-up below.
- Assistant: articles for all 23 new labs; the 11 graduated or retired labs move into topic articles
  with their new settings; presets and setup follow the new keys.
- Next release is 3.4.0-vibe.8.

**Fixed because of the merge** (no conflict marker shows these)

- Fork Labs sat on bits 63..57 and upstream's reached bit 60: four pairs of labs would have switched
  each other on. Fork labs get their own switches.
- Fork code that used what upstream removed or changed: the settings `save()`, `ld::item`, private
  `ComboboxState` fields, `labs::page`'s new argument, `known_meeting_providers`, the retired meeting
  labs in presets and Assistant, `jump_to_permissions`, the shortcut targets moved to `request.rs`,
  the Stop key beside upstream's new cancel rules.
- About 60 new upstream strings that name Hex or use a middle dot.
- Upstream's finished-meeting panel assumed Apple Intelligence wrote the notes.
- Upstream moved the Labs cards' text to `src/labs/card.rs`, and with it the Release notes link card
  said "in the sidebar footer" again; in VibeHex the link is in About.
- The capture capsule's permission images said "Hex needs Screen Recording".
- Two tests walk every scene and outgrew the shared time limit once the fork's scenes joined
  upstream's new ones; they have their own limit in `.config/nextest.toml`.
- Fork tests that met upstream's changes: the granted permissions now float off before the page
  moves on (1.3 s), Skip shows on the new sketch scene, the summary model's "none" reads "OpenCode's
  default model", and a meeting's retention note has its own line, which moved the cited passage.

**Follow-up after this sync** (separate PRs; the owner's answers of 2026-11-16)

1. The three hidden AI features on the fork's cleanup engines, shown again when they work.
   - Apple Intelligence is one more engine in Output › AI cleanup › Runs on, and only that: it is
     not a fallback for an engine that did not answer. It makes its light fixes (misheard words,
     spoken self-corrections) and the row says the person's instructions are not applied. Its Labs
     switch stays hidden.
   - Voice prompt runs on the chosen engine. It works with Clean up with AI off, as long as an
     engine is set up: the phrase sends that one dictation. The phrase follows the dictation
     language («перепиши это» for Russian, "rewrite this" for English) and changes with it. My
     reading, to confirm in the PR: a phrase typed in the card wins over the language's, and with
     the language on automatic the interface language picks it.
   - Cursor context works on every engine. Done in `feat/cursor-context-engines` under the
     owner's later rule (Standing decisions, "Nearby text and the cloud"), which replaces "Codex
     and OpenRouter ask once" and "terminals are not read by default": no consent switch, the card
     names where the text goes, secrets are cut out, terminals are read like any app. Voice prompt
     and Apple Intelligence stay open.
2. Assistant's setup.
   - One step for the meeting settings that left Labs (how long audio is kept, stop when the call
     ends, descriptive file names, notes in their own file), asked only of people who record
     meetings.
   - At most five new questions for the person's profile, the rest of the 23 new labs in one "more
     to try" list at the end. The PR carries the table of which lab is asked of whom.
   - Cursor context and Voice prompt are offered right after AI cleanup is chosen, with where the
     nearby text goes for the engine chosen, and suggested in conversation when the person
     describes what they fix ("it misspells names from my document").
3. Stop key and YOLO mode: decided, stays as it is (the table above). Done in this branch: the two
   guide articles say it.

**Checks**

- macOS, `scripts/check`: fmt, code shape, clippy, 3,827 of 3,827 tests.
- Linux (arm64 Ubuntu 24.04 container): clippy clean; 3,313 of 3,314 tests. The one failure is the
  installer test that refuses root (see Profile); it passes there as a normal user.
- Golden images: 293 regenerated on Linux and 4 on macOS (the capture capsule's permission bars).
  90 had a layout change (new scenes included) and were looked at one by one beside the fork's image
  from before the merge, as were the 4; the other 203 differ only in glyph rendering after the Rune
  update. Of the capsule images that came from upstream unchanged, 12 were looked at on one sheet.
- Seen in the images: no "Hex" as the app's name, no middle dot, no What's new row in the sidebar;
  the fork's model step, Back, Skip and Set up with Assistant in the first run; Keep audio and Export
  in Meetings settings.
- `python3 scripts/vibehex-names.py --check`: nothing left to rename. `git diff --check`: clean.
- The owner's `settings.json` (a copy) through this build's launch-time load: no existing value
  changes. New settings arrive with their defaults; the three retired meeting switches leave `labs`
  and their values move to `meetings.export`, `meetings.stop_when_call_ends` and the audio retention
  already under `meetings`; `migrations` gains its mark.
- The fork's `dev` moved during the sync (#42, documents only) and was merged into the branch; the
  macOS check was run again after it.
- `rune_ui::assistant::flow_pins::a_first_setup_then_a_returning_one` fails on the fork's `dev` at
  6c218b7c without this sync: the release notes for 3.3.0-vibe.7 moved two labs into a dated release
  after the pin was last written. This branch updates the pin.
- Not run: Windows (no machine), the first-run walkthrough that downloads a model
  (`scripts/check-onboarding.sh`), a real meeting and a real dictation in the merged build. The owner
  tries the build before this PR is merged.
- Flaky, upstream's own: `meeting_capsules::tests::a_light_host_draws_the_dark_recording_from_the_first_frame`
  compares 17 frames and fails when the machine is busy enough for the clock to cross a second
  before its first frame. It passed in both full runs and failed twice beside heavier tests.

**Documentation after the merge** (checked against the code by separate agents, 2026-11-16)

- The 23 new Labs articles: seven had a wrong or unclear sentence; every key, group and OS matches
  the code, and each article's sources now name the lines it was checked against.
- The topic articles: each of the eleven graduated features is described where it lives now, with
  its setting; sixteen plain settings the guide never mentioned were added (sounds and volume, the
  interface language, Files' prompt, the Summary prompt, Assistant's own engine).
- `docs/releases/next.md` said "Nothing new yet". It now lists what this sync brings, without the
  hidden features, so Assistant can answer "what's new" after the update.
- README, `docs/features` and AGENTS.md: only the fork's lines were touched. Upstream's text that is
  wrong for VibeHex has a fork line beside it instead of an edit.
- Guide search: four Russian phrasings joined "Asked as", after longer topics pushed their own
  questions out of the top three.

**Left as upstream has it** (seen in the review, not changed)

- A shortcut row has no trash button: Reset appears when the shortcut differs from its default, and
  Backspace in the recorder turns it off (#1809).
- The first-run story has its own "Skip →" under the keyboard beside the corner Skip.
- Assistant's Russian setup card says "Затем:" before an English sentence. It did before this sync.
