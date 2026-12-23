//! Scenes' pane fixtures: one pane in a named state, shared by several scenes.

use super::*;

/// Unified Capture settings with every fold resting closed, or all open.
#[cfg(all(target_os = "macos", hex_capture))]
pub(in crate::rune_ui) fn capture_fixture(ui: &mut Ui, expanded: bool) {
    *ui = mac_fixture();
    ui.platform.scrawl = Some(platform::ScrawlView::preview());
    ui.settings.labs.screenshots = true;
    ui.settings.labs.screen_recording = true;
    ui.settings.capture.enabled = true;
    ui.captures.view = scrawl::View::Settings;
    ui.pane = Pane::Capture;
    if expanded {
        ui.capture_folds.direct_shortcuts = true;
        ui.capture_folds.picker_window = true;
        ui.capture_folds.how_it_works = true;
    }
}

/// The Annotate pane with captures `enabled`, a 3-day video retention, and
/// `adjust` applied to what the host shows.
#[cfg(hex_capture)]
pub(in crate::rune_ui) fn scrawl_fixture(
    ui: &mut Ui,
    enabled: bool,
    adjust: fn(&mut platform::ScrawlView),
) {
    *ui = mac_fixture();
    ui.settings.capture.enabled = enabled;
    ui.settings.capture.media_days = Some(3);
    let mut view = platform::ScrawlView::preview();
    adjust(&mut view);
    ui.platform.scrawl = Some(view);
    ui.captures.view = scrawl::View::Settings;
    ui.pane = Pane::Capture;
}

/// Files on a Mac, showing `pane`.
pub(in crate::rune_ui) fn files_scene(ui: &mut Ui, pane: files::FilesPane) {
    *ui = mac_fixture();
    ui.settings.labs.files = true;
    ui.files = pane;
    ui.pane = Pane::Files;
}

/// The Paste Last picker's History (macOS): the mixed History over fixture
/// dictations and captures, as the pane draws it.
#[cfg(all(target_os = "macos", hex_capture))]
pub(in crate::rune_ui) fn unified_history(ui: &mut Ui) {
    *ui = mac_fixture();
    ui.settings.capture.enabled = true;
    ui.settings.labs.screenshots = true;
    ui.history = history::HistoryPane::fixture();
    ui.history.unified.enabled = true;
    ui.history.reload(ui.settings.labs.history_stats);
    ui.captures = captures::CapturesPane::fixture();
    ui.pane = Pane::History;
}

/// Saturday, 21 November 2026, 12:00 UTC: the Calls fixtures' now.
pub(super) const CALLS_NOW_MS: i64 = 1_795_262_400_000;

/// Calls Hex saw: Slack and Zoom with their catalog icons, Google Meet's
/// website, and one other website.
pub(in crate::rune_ui) fn calls_fixture(ui: &mut Ui, open: bool) {
    use crate::meeting::seen_calls::SeenCall;
    let hour = 60 * 60 * 1000;
    let seen = |key: &str, label: &str, application: Option<&str>, ago: i64| SeenCall {
        key: key.into(),
        label: label.into(),
        application: application.map(Into::into),
        last_seen_ms: CALLS_NOW_MS - ago * hour,
    };
    modes::fixture_call_catalog(ui);
    calls::fixture(
        ui,
        vec![
            seen(
                "com.tinyspeck.slackmacgap",
                "Slack huddles",
                Some("com.tinyspeck.slackmacgap"),
                2,
            ),
            seen("us.zoom.xos", "Zoom", Some("us.zoom.xos"), 26),
            seen("meet.google.com", "Google Meet", None, 50),
            seen("calls.example.org", "calls.example.org", None, 24 * 9),
        ],
        CALLS_NOW_MS,
        open,
    );
}

pub(in crate::rune_ui) fn staged_update(hold: Option<sidebar_update::MeetingHold>) -> Ui {
    let mut ui = mac_fixture();
    ui.restart_hold = hold;
    if hold.is_some() {
        #[cfg(hex_capture)]
        {
            ui.platform.scrawl = Some(platform::ScrawlView::preview());
        }
    }
    if let Some(view) = &mut ui.view {
        view.update_status = DesktopUpdateStatus::ReadyToRestart;
        view.update_notes = hold.map(|_| crate::desktop::host::UpdateNotes {
            items: vec![
                "Improve keyboard navigation".into(),
                "Fix shortcut labels".into(),
                "Update translations".into(),
            ],
            url: "https://github.com/makeaiwork/vibehex/releases".into(),
            ..Default::default()
        });
    }
    ui
}

/// Meetings › Settings with Summaries set to OpenCode, a model saved, and
/// `models` as the OpenCode catalog.
pub(in crate::rune_ui) fn summary_model_scene(ui: &mut Ui, models: models::Models) {
    *ui = mac_fixture();
    ui.settings.meetings.summaries = crate::app_settings::MeetingSummaries::OpenCode;
    ui.settings.meetings.opencode_model = Some("anthropic/claude-sonnet-4-5".into());
    ui.models = models;
    ui.meetings.view = meetings::View::Settings;
    ui.pane = Pane::Meetings;
}

pub(in crate::rune_ui) fn shortcut_row(ui: &mut Ui, capture: Capture) {
    *ui = mac_fixture();
    ui.settings.dictation_hotkey = HotkeyBinding {
        modifiers: HotkeyModifiers {
            option: Some(ModifierSide::Left),
            ..HotkeyModifiers::default()
        },
        key: None,
    };
    ui.capture = capture;
}

pub(in crate::rune_ui) fn listening(
    message: Option<&'static str>,
    held: HotkeyModifiers,
) -> Capture {
    Capture::Listening {
        target: ShortcutTarget::Dictation,
        message,
        held,
    }
}

/// Files' Original with the player unfolded and playing the second
/// paragraph, or folded, paused on a picked one.
pub(in crate::rune_ui) fn files_playback(ui: &mut Ui, playing: bool) {
    files_scene(ui, files::FilesPane::fixture());
    ui.settings.labs.playback = true;
    ui.files.tab = Some(files::Tab::Version(1));
    let of = super::playback::Of::File("preview-interview".into());
    ui.playback = super::playback::Playback::still(of, 25_000, 2_530_000, playing, playing);
}

/// A meeting's transcript with the player unfolded, the third turn
/// playing, or folded, paused on it.
pub(in crate::rune_ui) fn meetings_playback(ui: &mut Ui, playing: bool) {
    *ui = mac_fixture();
    meetings_on_codex(ui);
    ui.settings.labs.playback = true;
    ui.meetings.select("preview-notes".into());
    ui.meetings.tab = Some(super::meeting_tabs::MeetingTab::Transcript);
    super::meeting_tabs::requests::fixture(ui, "preview-notes");
    ui.pane = Pane::Meetings;
    let of = super::playback::Of::Meeting("preview-notes".into());
    ui.playback = super::playback::Playback::still(of, 10_500, 1_640_000, playing, playing);
}

/// Meeting notes on Codex, in Russian.
pub(in crate::rune_ui) fn meetings_on_codex(ui: &mut Ui) {
    ui.settings.labs.ai_cleanup_server = true;
    ui.settings.transcription = crate::transcription::models::TranscriptionSelection {
        model: crate::transcription::models::TranscriptionModelId::WhisperLargeV3Turbo,
        language: "ru".into(),
    };
    ui.files.codex_models = files::FilesPane::fixture_codex_models();
    ui.settings.meetings.notes.writer = Some("codex:gpt-6-luna".into());
}

/// Filter to one independent Lab; a replay can press Start and Stop without
/// touching the real listener, microphone, display, or output folder.
#[cfg(hex_capture)]
pub(in crate::rune_ui) fn recording_fixture(ui: &mut Ui, caps: platform::Capabilities) {
    *ui = fixture(DesktopShortcuts::Registered);
    ui.platform = platform::PlatformState::preview(caps);
    ui.host = platform::PlatformHost::Fixture(Vec::new());
    ui.settings.capture.enabled = false;
    ui.settings.labs.screenshots = false;
    ui.settings.labs.screen_recording = true;
    ui.settings.screenshots.record_hotkey = None;
    ui.settings.screenshots.folder = Some(
        if caps.os == platform::Os::Windows {
            r"C:\Videos\VibeHex"
        } else {
            "/home/demo/Videos/VibeHex"
        }
        .into(),
    );
    ui.labs_open = true;
    ui.lab_store.search = rune::TextEdit::new("screen recording".to_owned());
}

/// `mac-input-source-models`.
pub(in crate::rune_ui) fn mac_input_source_models(ui: &mut Ui) {
    use crate::app_settings::KeyboardModelChoice;
    *ui = mac_fixture();
    ui.advanced = vec![Pane::General];
    ui.settings.keyboard_model_switching.enabled = true;
    ui.settings.keyboard_model_switching.mappings = [
        (
            "com.apple.keylayout.ABC",
            TranscriptionModelId::ParakeetUnifiedEnglish,
            "en",
        ),
        (
            "com.apple.keylayout.RussianWin",
            TranscriptionModelId::ParakeetV3,
            "ru",
        ),
    ]
    .into_iter()
    .map(|(id, model, language)| {
        (
            id.into(),
            KeyboardModelChoice {
                model,
                language: language.into(),
            },
        )
    })
    .collect();
    ui.platform.input_sources = [
        ("com.apple.keylayout.ABC", "ABC", "en"),
        ("com.apple.keylayout.RussianWin", "Russian - PC", "ru"),
        ("com.apple.keylayout.Spanish", "Spanish", "es"),
    ]
    .into_iter()
    .map(
        |(id, name, language)| crate::transcription::keyboard_model_switching::InputSource {
            id: id.into(),
            name: name.into(),
            languages: vec![language.into()],
        },
    )
    .collect();
    ui.picker.installed = Some(vec![
        TranscriptionModelId::ParakeetUnifiedEnglish,
        TranscriptionModelId::ParakeetV3,
    ]);
}

/// `meetings-codex-notes`.
pub(in crate::rune_ui) fn meetings_codex_notes(ui: &mut Ui) {
    *ui = mac_fixture();
    meetings_on_codex(ui);
    if let Some(meeting) = ui
        .meetings
        .meetings
        .iter_mut()
        .find(|meeting| meeting.id == "preview-notes")
    {
        meeting.summary = Some(
            concat!(
                "**Summary:** one login for every Anomaly Arcade game; the build screen needs a proposal first.\n\n",
                "**Decisions:**\n- Ship the shared login before new games (00:12)\n\n",
                "**Action items:**\n- [ ] Draft the build screen proposal. Who: Them. By: Friday"
            )
            .into(),
        );
        meeting.notes_by = Some(
            "Written by Qwen3 4B, because the chosen writer failed: GPT-6-Luna: your ChatGPT plan's Codex limit is reached".into(),
        );
    }
    ui.meetings.select("preview-notes".into());
    ui.pane = Pane::Meetings;
}
