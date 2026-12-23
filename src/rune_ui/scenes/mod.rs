//! Fixtures for snapshots and tests: the named starting states `--scene`
//! opens.

use super::*;

mod base_fixtures;
#[cfg(hex_live_knobs)]
mod knobs_preview;
mod lab_fixtures;
mod pane_fixtures;
pub(super) use self::base_fixtures::{fixture, mac_fixture, portal_fixture};
use find_popover::sidebar::scene as sidebar_search;
use lab_fixtures::{auto_languages, backup_microphone_lab, labs_with_some_on, settings_window};
use onboarding_kit::scenes::{FirstRun, first_run, first_run_in, mac_first_run};
#[cfg(test)]
pub(super) use pane_fixtures::staged_update;
use pane_fixtures::*;

/// A named starting state for `--scene`.
pub(super) type Scene = (&'static str, fn(&mut Ui));

pub(super) const SCENES: &[Scene] = &[
    // The running service's real state, for headless snapshots and scripts
    // (`--snap`): waits for its first snapshot instead of drawing
    // "Connecting…" at virtual time zero.
    ("live", |ui| {
        // Reads the saved settings and the running Hex; writes neither.
        let settings = AppSettings::read().unwrap_or_default();
        crate::desktop::i18n::apply(settings.ui_language.as_deref());
        *ui = Ui::with(settings, Service::Fixture(Vec::new()));
        let mut backend = Backend::connect(Default::default(), Arc::new(|| {}));
        let deadline = Instant::now() + Duration::from_secs(5);
        while backend.state().is_none() && backend.error().is_none() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(25));
            backend.refresh();
        }
        ui.service = Service::Live(Box::new(backend));
        poll(ui, 0.0, &mut Tx::default());
    }),
    ("portal", |ui| *ui = portal_fixture()),
    ("portal-mouse", |ui| {
        *ui = portal_fixture();
        ui.settings.dictation_hotkey = HotkeyBinding {
            modifiers: Default::default(),
            key: crate::app_settings::HotkeyKey::mouse(3),
        };
        if let Some(view) = &mut ui.view {
            view.listener.shortcuts =
                DesktopShortcuts::Portal(vec![crate::desktop::host::DesktopGrantedShortcut {
                    name: "Dictation".into(),
                    trigger: None,
                    unconfirmed: false,
                }]);
        }
    }),
    ("commands", |ui| *ui = fixture(DesktopShortcuts::Commands)),
    ("disabled", |ui| {
        *ui = portal_fixture();
        if let Some(view) = &mut ui.view {
            view.listener.running = false;
            view.listener.status = crate::desktop::host::ListenerStatus::Disabled;
        }
    }),
    ("capturing", |ui| {
        *ui = portal_fixture();
        ui.capture = Capture::Listening {
            target: ShortcutTarget::Dictation,
            message: None,
            held: Default::default(),
        };
    }),
    ("chinese", |ui| {
        *ui = portal_fixture();
        ui.settings.ui_language = Some("zh".into());
        crate::desktop::i18n::apply(Some("zh"));
    }),
    ("chinese-dictation", |ui| {
        *ui = portal_fixture();
        ui.settings.transcription = crate::transcription::models::TranscriptionSelection {
            model: TranscriptionModelId::Qwen3Asr06B,
            language: "zh".into(),
        };
        ui.picker.installed = Some(vec![TranscriptionModelId::Qwen3Asr06B]);
    }),
    // Labs › Only my languages: Whisper on Auto picks between English and
    // Spanish; the menu offers the rest of its languages.
    ("auto-languages", |ui| {
        auto_languages(ui, TranscriptionModelId::WhisperLargeV3Turbo)
    }),
    ("auto-languages-menu", |ui| {
        auto_languages(ui, TranscriptionModelId::WhisperLargeV3Turbo);
        ui.open = Some(Menu::Pick("auto-languages"));
    }),
    // Parakeet v3 takes no language, so the row says it blocks other alphabets.
    ("auto-languages-script", |ui| {
        auto_languages(ui, TranscriptionModelId::ParakeetV3)
    }),
    ("menus", |ui| {
        *ui = portal_fixture();
        ui.open = Some(Menu::Microphone);
        ui.microphones = Ok(crate::audio::InputDevices {
            names: vec!["Built-in Audio Analog Stereo".into(), "Shure MV7".into()],
            system_default: Some("Shure MV7".into()),
            default_is_hex_microphone: false,
            ..Default::default()
        });
    }),
    ("history", history::read::scene), // VibeHex: one that read
    ("history-untranscribed", history::untranscribed::scene), // VibeHex: kept with no text
    ("about", |ui| {
        *ui = mac_fixture();
        ui.pane = Pane::About;
    }),
    // After a check the person asked for, with the release notes link.
    ("about-up-to-date", |ui| {
        *ui = mac_fixture();
        ui.pane = Pane::About;
        ui.update_asked = true;
        ui.build_preview = Some(BuildKind::Release);
    }),
    // Labs › Dictation stats: the Stats button with its dialog open, the
    // year heatmap, and the hourly strip.
    ("history-stats", |ui| {
        *ui = portal_fixture();
        ui.history = history::HistoryPane::fixture();
        ui.history.stats = Some(history::HistoryPane::fixture_stats());
        ui.history.usage = Some(history::HistoryPane::fixture_usage());
        ui.open_modal(Modal::HistoryStats);
        ui.settings.labs.history_stats = true;
        crate::labs::apply(&ui.settings.labs);
        ui.pane = Pane::History;
    }),
    // Labs › Stats on History: the dialog's six headline numbers as one
    // compact strip above History's list.
    ("history-stats-strip", |ui| {
        *ui = portal_fixture();
        ui.history = history::HistoryPane::fixture();
        ui.history.stats = Some(history::HistoryPane::fixture_stats());
        ui.history.usage = Some(history::HistoryPane::fixture_usage());
        ui.settings.labs.history_stats = true;
        ui.settings.labs.history_stats_strip = true;
        crate::labs::apply(&ui.settings.labs);
        ui.pane = Pane::History;
    }),
    // Two entries selected, with the card that copies or deletes them.
    ("history-selection", |ui| {
        *ui = portal_fixture();
        ui.history = history::HistoryPane::fixture_selection();
        ui.pane = Pane::History;
    }),
    // Shared screen captures and annotations, with and without history.
    #[cfg(hex_capture)]
    ("captures", |ui| {
        *ui = portal_fixture();
        ui.settings.capture.enabled = true;
        ui.settings.labs.screenshots = true;
        ui.platform.scrawl = Some(platform::ScrawlView::preview());
        ui.captures = captures::CapturesPane::fixture();
        ui.pane = Pane::Capture;
    }),
    #[cfg(hex_capture)]
    ("captures-empty", |ui| {
        *ui = portal_fixture();
        ui.settings.capture.enabled = true;
        ui.settings.labs.screenshots = true;
        ui.platform.scrawl = Some(platform::ScrawlView::preview());
        ui.captures = captures::CapturesPane::fixture_empty();
        ui.pane = Pane::Capture;
    }),
    // Annotate's default Annotations tab (without Labs › Screenshots).
    #[cfg(hex_capture)]
    ("mac-annotate", |ui| {
        *ui = mac_fixture();
        ui.settings.capture.enabled = true;
        ui.platform.scrawl = Some(platform::ScrawlView::preview());
        ui.captures = captures::CapturesPane::fixture();
        ui.pane = Pane::Capture;
    }),
    ("history-empty", |ui| {
        *ui = portal_fixture();
        ui.history = history::HistoryPane::fixture_empty();
        ui.pane = Pane::History;
    }),
    // The Paste Last picker's History (macOS): dictations, annotations, screenshots
    // and recordings in one History, with its type filter, its search, and
    // its empty states. The unified pane has no golden: it exists only in
    // macOS builds, and goldens render on Linux.
    #[cfg(all(target_os = "macos", hex_capture))]
    ("mac-history", |ui| {
        unified_history(ui);
        // The words a deliberate cancel kept: History-only, never pasted.
        ui.history.entries[2].cancelled = true;
    }),
    #[cfg(all(target_os = "macos", hex_capture))]
    ("mac-history-filtered", |ui| {
        unified_history(ui);
        ui.history
            .unified
            .set_filter(history::unified::Filter::Annotations);
    }),
    #[cfg(all(target_os = "macos", hex_capture))]
    ("mac-history-capture", |ui| {
        unified_history(ui);
        ui.history.selected = None;
        ui.history.selection.clear();
        ui.history.unified.picked = Some(std::path::PathBuf::from(
            "/Users/alex/Library/Application Support/Scrawl/captures/1.scrawl",
        ));
    }),
    // The Paste Last picker a held Paste Last opens, centred over the
    // window as it is over the display: the newest row, a capture, selected
    // with its picture in the preview.
    #[cfg(all(target_os = "macos", hex_capture))]
    ("mac-paste-picker", |ui| {
        *ui = mac_fixture();
        ui.paste_preview = paste_picker::Preview::capture();
    }),
    // A cleaned-up dictation selected: its whole text in the inspector,
    // with what it took and its Cleaned and Raw versions.
    #[cfg(all(target_os = "macos", hex_capture))]
    ("mac-paste-picker-dictation", |ui| {
        *ui = mac_fixture();
        ui.paste_preview = paste_picker::Preview::dictation();
    }),
    // The same dictation on Raw: its transcript before processing.
    #[cfg(all(target_os = "macos", hex_capture))]
    ("mac-paste-picker-raw", |ui| {
        *ui = mac_fixture();
        ui.paste_preview = paste_picker::Preview::raw();
    }),
    // Words typed over the list: only the rows that hold them, counted.
    #[cfg(all(target_os = "macos", hex_capture))]
    ("mac-paste-picker-search", |ui| {
        *ui = mac_fixture();
        ui.paste_preview = paste_picker::Preview::search();
    }),
    // The Cancelled scope: words a cancel kept, and why they never pasted.
    #[cfg(all(target_os = "macos", hex_capture))]
    ("mac-paste-picker-cancelled", |ui| {
        *ui = mac_fixture();
        ui.paste_preview = paste_picker::Preview::cancelled();
    }),
    // Words typed that no row holds: the empty state, and Escape clears.
    #[cfg(all(target_os = "macos", hex_capture))]
    ("mac-paste-picker-empty", |ui| {
        *ui = mac_fixture();
        ui.paste_preview = paste_picker::Preview::empty();
    }),
    #[cfg(all(target_os = "macos", hex_capture))]
    ("mac-history-empty", |ui| {
        unified_history(ui);
        ui.history.entries.clear();
        ui.captures.entries.clear();
    }),
    // A search with matches, as the store and the captures' own words
    // answer it.
    #[cfg(all(target_os = "macos", hex_capture))]
    ("mac-history-search", |ui| {
        unified_history(ui);
        ui.history.search = rune::TextEdit::new("deploy".to_string());
        ui.history.entries.retain(|e| {
            e.final_text.to_lowercase().contains("deploy")
                || e.application.as_deref() == Some("Slack")
        });
        ui.captures.entries.clear();
    }),
    // A search with nothing to show: the list keeps its field and says so,
    // and no card stays open.
    #[cfg(all(target_os = "macos", hex_capture))]
    ("mac-history-search-empty", |ui| {
        unified_history(ui);
        ui.history.search = rune::TextEdit::new("quarterly budget".to_string());
        ui.history.selected = None;
        ui.history.selection.clear();
        ui.history.entries.clear();
        ui.captures.entries.clear();
    }),
    ("output", |ui| {
        *ui = portal_fixture();
        output::fixture(ui);
        ui.pane = Pane::Output;
    }),
    ("output-open", |ui| {
        *ui = portal_fixture();
        output::fixture(ui);
        ui.output.expanded = Some(0);
        ui.output.prompt_copied = true;
        ui.pane = Pane::Output;
    }),
    ("output-trust", |ui| {
        *ui = portal_fixture();
        output::trust_fixture(ui);
    }),
    ("output-ai-cleanup", output::cleanup_scenes::custom),
    ("output-ai-cleanup-codex", output::cleanup_scenes::codex),
    ("output-ai-cleanup-local", output::cleanup_scenes::local),
    ("output-ai-cleanup-openai", output::cleanup_scenes::openai),
    ("output-empty", |ui| {
        *ui = portal_fixture();
        ui.pane = Pane::Output;
    }),
    // Labs › Dictation style on: its row sits above Every dictation.
    ("output-style", |ui| {
        *ui = portal_fixture();
        output::fixture(ui);
        ui.settings.labs.dictation_style = true;
        ui.settings.labs.dictation_style_choice = crate::app_settings::DictationStyle::Notes;
        ui.pane = Pane::Output;
    }),
    ("modes", |ui| {
        *ui = portal_fixture();
        modes::fixture(ui);
        ui.pane = Pane::Modes;
    }),
    ("modes-opencode-not-running", |ui| {
        *ui = portal_fixture();
        modes::fixture(ui);
        ui.models = models::Models::fixture_not_running();
        ui.settings.dictation_processing.modes[0]
            .post_processing
            .enabled = false;
        ui.pane = Pane::Modes;
    }),
    ("modes-global", |ui| {
        *ui = portal_fixture();
        modes::fixture(ui);
        ui.modes.select(modes::Selection::Default);
        ui.pane = Pane::Modes;
    }),
    ("modes-picker", |ui| {
        *ui = portal_fixture();
        modes::fixture(ui);
        ui.modes.application_picker_open = true;
        ui.pane = Pane::Modes;
    }),
    ("modes-transformation-menu", |ui| {
        *ui = portal_fixture();
        modes::fixture(ui);
        ui.open = Some(Menu::Transformations);
        ui.pane = Pane::Modes;
    }),
    ("picker", |ui| {
        *ui = portal_fixture();
        picker::fixture(ui, None);
    }),
    ("picker-cloud", picker::cloud::picker_scene), // VibeHex: the Cloud row's key field
    ("picker-cloud-all", picker::cloud::picker_all_scene),
    ("picker-cloud-in-use", picker::cloud::picker_in_use_scene),
    ("picker-downloading", |ui| {
        *ui = portal_fixture();
        picker::fixture(ui, Some(TranscriptionModelId::CohereTranscribe));
    }),
    // Labs › Parakeet Ultra: its card's details, credit, and published
    // benchmarks (lists Ultra only where the saved settings turn it on).
    ("picker-parakeet-ultra", |ui| {
        *ui = portal_fixture();
        picker::parakeet_ultra_fixture(ui);
    }),
    // Every model, with the full list's Add model file….
    ("picker-custom-models", |ui| {
        *ui = portal_fixture();
        picker::all_fixture(ui);
    }),
    // Found on this computer: Parakeet v3's exact file and an untested Whisper.
    ("picker-found", |ui| {
        *ui = portal_fixture();
        ui.found.models = found::fixture();
        picker::all_fixture(ui);
    }),
    // Japanese saved: Japanese models compared, Granite Speech downloading.
    ("picker-japanese", |ui| {
        *ui = portal_fixture();
        picker::japanese_fixture(ui, Some(TranscriptionModelId::GraniteSpeech5));
    }),
    // Every model: the English-only ones fold away and switch the language.
    ("picker-japanese-all", |ui| {
        *ui = portal_fixture();
        picker::japanese_fixture(ui, None);
        (ui.picker.view, ui.picker.others_open) = (picker::View::All, true);
    }),
    // Parakeet chosen over Japanese: Settings names the language change.
    ("language-fallback", |ui| {
        *ui = portal_fixture();
        ui.picker.fallback = Some(picker::LanguageFallback {
            model: TranscriptionModelId::ParakeetUnifiedEnglish,
            from: "ja".into(),
        });
    }),
    // Whisper's languages open below the model.
    ("language-menu", |ui| {
        *ui = portal_fixture();
        ui.settings.transcription.model = TranscriptionModelId::WhisperLargeV3Turbo;
        ui.picker.installed = Some(vec![TranscriptionModelId::WhisperLargeV3Turbo]);
        ui.open = Some(Menu::Pick("transcription-language"));
    }),
    ("shortcut-mode", shortcut_mode::scene_modifier),
    ("shortcut-mode-key", shortcut_mode::scene_key),
    ("shortcut-mode-chord", shortcut_mode::scene_chord),
    ("shortcut-mode-motion", shortcut_mode::scene_motion),
    // The Shortcut row with a modifier-only shortcut, Left Option, beside
    // its side picker (macOS), in each face of the recorder.
    ("shortcut-row", |ui| shortcut_row(ui, Capture::Idle)),
    ("shortcut-row-right", |ui| {
        shortcut_row(ui, Capture::Idle);
        ui.settings.dictation_hotkey.modifiers.option = Some(ModifierSide::Right);
    }),
    // Two sided modifiers have no side picker, so their keycaps name the side.
    ("shortcut-row-sided-chord", |ui| {
        shortcut_row(ui, Capture::Idle);
        ui.settings.dictation_hotkey.modifiers.command = Some(ModifierSide::Right);
    }),
    ("shortcut-row-recording", |ui| {
        shortcut_row(ui, listening(None, HotkeyModifiers::default()));
    }),
    ("shortcut-row-held", |ui| {
        shortcut_row(ui, listening(None, HotkeyModifiers::option_command()));
    }),
    ("shortcut-row-rejected", |ui| {
        let message = crate::desktop::i18n::tr("Add a modifier");
        shortcut_row(ui, listening(Some(message), HotkeyModifiers::default()));
    }),
    ("shortcut-row-saved", |ui| {
        shortcut_row(
            ui,
            Capture::Saved {
                target: ShortcutTarget::Dictation,
                until: None,
            },
        );
    }),
    // The first run on Linux (Windows is the same window): the model step
    // as it opens on an English system (nothing downloads), with Russian
    // chosen there, with the pick downloading, failed, and with models
    // found here; then the demo while the model downloads, waiting for it,
    // the practice game, and Hex is ready.
    ("onboarding", |ui| {
        first_run(ui, FirstRun::Choosing, Page::Download)
    }),
    ("onboarding-choice-russian", |ui| {
        first_run(ui, FirstRun::Choosing, Page::Download);
        onboarding_kit::choice::choose_language(ui, "ru");
    }),
    // Russian with a file found here that speaks it: its four offers and
    // the found row, the most rows the step shows.
    ("onboarding-choice-russian-found", found::russian),
    // The same two in Russian and German, the longest lines the page has.
    ("onboarding-choice-in-russian", |ui| {
        first_run_in(ui, "ru");
        onboarding_kit::choice::choose_language(ui, "ru");
    }),
    ("onboarding-choice-in-german", |ui| first_run_in(ui, "de")),
    // Back on the list while the pick downloads: its progress, and Cancel.
    ("onboarding-choice-downloading", |ui| {
        first_run(ui, FirstRun::Downloading, Page::Demo);
        onboarding_kit::live::back_to_models(ui);
        onboarding_kit::live::fixture_resume(ui, Page::Download);
    }),
    ("onboarding-choice-failed", |ui| {
        first_run(ui, FirstRun::Failed, Page::Download)
    }),
    // The failure where the practice waits for the model, with its ways on.
    ("onboarding-download-failed", |ui| {
        first_run(ui, FirstRun::Failed, Page::Waiting)
    }),
    // Continue without a model from the start, then Settings with no model.
    ("onboarding-no-model", |ui| {
        first_run(ui, FirstRun::Choosing, Page::Download);
        onboarding_kit::live::continue_without_model(ui);
    }),
    // "All models…" from the model step: the picker for the language chosen
    // there, where a model is only chosen for the step.
    ("picker-first-run", |ui| {
        first_run(ui, FirstRun::Choosing, Page::Download);
        onboarding_kit::choice::choose_language(ui, "ru");
        onboarding_kit::choice::all_models(ui);
    }),
    ("onboarding-model-found", found::listed),
    ("onboarding-model-found-downloading", found::loading),
    ("onboarding-model-found-recommended", found::present),
    ("onboarding-model-found-back", found::chosen),
    ("onboarding-demo", |ui| {
        first_run(ui, FirstRun::Downloading, Page::Demo)
    }),
    ("onboarding-waiting", |ui| {
        first_run(ui, FirstRun::Downloading, Page::Waiting)
    }),
    // "Watch another one": the first sketch, after its second reply.
    ("onboarding-sketch", |ui| {
        first_run(ui, FirstRun::Downloading, Page::Waiting);
        onboarding_kit::sketch_fixture(ui, 11.0);
    }),
    // GNOME and KDE on Wayland: why the desktop asks before the first paste.
    ("onboarding-paste", |ui| {
        first_run(ui, FirstRun::PasteAccess, Page::Permissions)
    }),
    ("onboarding-try", |ui| {
        first_run(ui, FirstRun::Ready, Page::Try)
    }),
    ("onboarding-ready", |ui| {
        first_run(ui, FirstRun::Ready, Page::Ready)
    }),
    // Windows with its microphone privacy switch off.
    ("windows-onboarding-microphone", |ui| {
        *ui = fixture(DesktopShortcuts::Registered);
        ui.platform = platform::PlatformState::preview(platform::Capabilities::WINDOWS);
        ui.host = platform::PlatformHost::Fixture(Vec::new());
        ui.platform.permissions.microphone =
            crate::desktop::onboarding::PermissionState::NeedsSettings;
        onboarding::fixture(ui, crate::desktop::onboarding::Step::Setup, true);
        onboarding_kit::live::fixture(ui, Page::Permissions);
    }),
    // macOS and Windows surfaces, from preview data (see `platform`).
    ("mac-settings", |ui| *ui = mac_fixture()),
    ("general-cloud", picker::cloud::general_scene), // VibeHex: the cloud model's key and prompt
    ("mac-settings-search", |ui| {
        *ui = mac_fixture();
        find_popover::fixture(ui, "microphone");
    }),
    // Labs › New settings window's sidebar search (`find_popover::sidebar::scene`).
    ("mac-sidebar-search-idle", |ui| sidebar_search(ui, "idle")),
    ("mac-sidebar-search", |ui| sidebar_search(ui, "results")),
    ("mac-sidebar-search-letter", |ui| {
        sidebar_search(ui, "letter")
    }),
    ("mac-sidebar-search-empty", |ui| sidebar_search(ui, "empty")),
    ("mac-sidebar-search-picked", |ui| {
        sidebar_search(ui, "picked")
    }),
    ("mac-sidebar-search-meetings-off", |ui| {
        sidebar_search(ui, "meetings-off")
    }),
    ("mac-sidebar-search-german", |ui| {
        sidebar_search(ui, "german")
    }),
    ("mac-whats-new", |ui| {
        *ui = mac_fixture();
        ui.pane = Pane::WhatsNew;
    }),
    // Labs › New settings window: the same settings grouped by job.
    ("mac-settings-rows", settings_window),
    ("mac-shortcuts", |ui| lab_fixtures::shortcuts(ui, "")),
    ("mac-shortcuts-filtered", |ui| {
        lab_fixtures::shortcuts(ui, "Esc")
    }),
    ("mac-settings-rows-reset", |ui| {
        settings_window(ui);
        ui.settings.shortcut_mode = crate::dictation::ShortcutMode::Toggle;
        ui.settings.cancel_hotkey = HotkeyBinding::paste_last_default();
        ui.settings.paste_last_hotkey = None;
    }),
    // Local Knobs preview: `mac-settings-rows` with fixture Capture
    // (Screenshots and Annotate) available in the sidebar.
    #[cfg(hex_live_knobs)]
    ("mac-settings-rows-knobs", knobs_preview::scene),
    // General's agent setup, installed and then finished.
    ("mac-settings-rows-agents-installed", |ui| {
        *ui = mac_fixture();
        ui.agent_card = agent_card::AgentCard::fixture(agent_card::Fixture::Ready);
    }),
    ("mac-settings-rows-agents-done", |ui| {
        *ui = mac_fixture();
        ui.settings.labs.new_settings_window_agents_done = true;
        ui.agent_card = agent_card::AgentCard::fixture(agent_card::Fixture::Ready);
    }),
    // Paste last dictation changed from its default, then off: Reset brings
    // the default back.
    ("mac-settings-reset", |ui| {
        *ui = mac_fixture();
        let mut changed = HotkeyBinding::paste_last_default();
        changed.modifiers.shift = None;
        changed.modifiers.command = Some(ModifierSide::Either);
        ui.settings.paste_last_hotkey = Some(changed);
        ui.advanced.push(Pane::General);
    }),
    ("mac-settings-reset-off", |ui| {
        *ui = mac_fixture();
        ui.settings.paste_last_hotkey = None;
        ui.advanced.push(Pane::General);
    }),
    // Recording Paste last dictation, which ⌫ turns off.
    ("mac-settings-recording-optional", |ui| {
        *ui = mac_fixture();
        ui.advanced.push(Pane::General);
        ui.capture = Capture::Listening {
            target: ShortcutTarget::PasteLast,
            message: None,
            held: HotkeyModifiers::default(),
        };
    }),
    // The microphone row following a recorded voice (`--video`), and with
    // the microphone released while idle, when no audio arrives.
    ("mac-settings-mic-level", |ui| {
        *ui = mac_fixture();
        ui.mic_level = general::MicLevel::playing(std::path::Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/vocabulary/audio/term-opencode-2.wav"
        )));
    }),
    ("mac-settings-mic-released", |ui| {
        *ui = mac_fixture();
        ui.settings.release_microphone_while_idle = true;
        ui.mic_level = general::MicLevel::closed();
    }),
    ("mac-settings-ducking", |ui| {
        *ui = mac_fixture();
        ui.settings.recording_audio_behavior = crate::app_settings::RecordingAudioBehavior::Duck;
    }),
    ("mac-input-source-models", mac_input_source_models),
    // The sound sets sheet at rest, then Wood's dictation playing with the
    // sounds off.
    ("sound-sets", |ui| {
        *ui = mac_fixture();
        sound_sets::fixture(ui, None);
    }),
    ("sound-sets-playing", |ui| {
        *ui = mac_fixture();
        ui.settings.sound_effects = false;
        sound_sets::fixture(ui, Some(crate::feedback::SoundSet::Wood));
    }),
    ("mac-microphone-missing", |ui| {
        *ui = mac_fixture();
        ui.settings.microphone = Some("Shure MV7".into());
        ui.open = Some(Menu::Microphone);
    }),
    ("mac-microphone-lid-closed", |ui| {
        *ui = mac_fixture();
        if let Ok(devices) = &mut ui.microphones {
            devices.system_default = Some("Studio Display Microphone".into());
            devices.off_with_lid_closed = Some("MacBook Pro Microphone".into());
            devices.default_is_off_with_lid_closed = true;
        }
        ui.open = Some(Menu::Microphone);
    }),
    // System default passes over the Bluetooth default for the built-in mic.
    ("mac-microphone-bluetooth", |ui| {
        *ui = mac_fixture();
        if let Ok(devices) = &mut ui.microphones {
            devices.system_default = Some("MacBook Pro Microphone".into());
            devices.bluetooth_default_passed_over = Some("Alex Pods".into());
        }
        ui.advanced = vec![Pane::General];
    }),
    ("mac-settings-vocabulary", |ui| {
        *ui = mac_fixture();
        vocabulary::fixture(ui, true);
    }),
    ("mac-settings-vocabulary-text", |ui| {
        *ui = mac_fixture();
        vocabulary::fixture(ui, true);
        vocabulary::text_fixture(ui);
    }),
    ("mac-settings-vocabulary-empty", |ui| {
        *ui = mac_fixture();
        vocabulary::fixture(ui, false);
    }),
    ("mac-settings-vocabulary-text-en", |ui| {
        *ui = mac_fixture();
        vocabulary::fixture(ui, true);
        vocabulary::english_text_fixture(ui);
    }),
    // Labs › Add to vocabulary from a selection: the card the shortcut opens
    // over another app, on the window's backdrop.
    ("vocabulary-card", |ui| {
        *ui = mac_fixture();
        vocabulary::card::fixture(ui, "", None);
    }),
    ("vocabulary-card-filled", |ui| {
        *ui = mac_fixture();
        vocabulary::card::fixture(ui, "Claude Code", None);
    }),
    // A word AI cleanup wrote: Heard is what transcription heard.
    ("vocabulary-card-cleanup", |ui| {
        *ui = mac_fixture();
        vocabulary::card::fixture(ui, "Claude Code", Some("Cloud Code"));
    }),
    // General's Control with an agent card once hex is linked and every
    // agent found has the skill: the label line shows the status.
    ("mac-settings-agents-ready", |ui| {
        *ui = mac_fixture();
        ui.agent_card = agent_card::AgentCard::fixture(agent_card::Fixture::Ready);
    }),
    // The lead prompt just copied.
    ("mac-settings-agents-copied", |ui| {
        *ui = mac_fixture();
        ui.agent_card = agent_card::AgentCard::fixture_copied(
            agent_card::Fixture::Ready,
            agent_card::Copied::Prompt(agent_card::Prompt::Teach),
        );
    }),
    // The Agent setup sheet with an agent in each state.
    ("mac-settings-agent-setup", |ui| {
        *ui = mac_fixture();
        ui.agent_card = agent_card::AgentCard::fixture(agent_card::Fixture::Mixed);
        agent_card::open(ui);
    }),
    // The sheet before anything is installed.
    ("mac-settings-agent-setup-new", |ui| {
        *ui = mac_fixture();
        agent_card::open(ui);
    }),
    // The sheet with nothing left to do: the header says so.
    ("mac-settings-agent-setup-ready", |ui| {
        *ui = mac_fixture();
        ui.agent_card = agent_card::AgentCard::fixture(agent_card::Fixture::Ready);
        agent_card::open(ui);
    }),
    // Another program's hex in ~/.local/bin, which PATH doesn't name: the
    // Command-line tool row says whose and where on its one line.
    ("mac-settings-agent-setup-foreign", |ui| {
        *ui = mac_fixture();
        ui.agent_card = agent_card::AgentCard::fixture(agent_card::Fixture::Foreign);
        agent_card::open(ui);
    }),
    // The sheet's MCP command just copied.
    ("mac-settings-agent-setup-copied", |ui| {
        *ui = mac_fixture();
        ui.agent_card = agent_card::AgentCard::fixture_copied(
            agent_card::Fixture::Ready,
            agent_card::Copied::Mcp,
        );
        agent_card::open(ui);
    }),
    // Cohere ignores the list: the row and the sheet say so.
    ("vocabulary-unused", |ui| {
        *ui = portal_fixture();
        ui.settings.transcription.model = TranscriptionModelId::CohereTranscribe;
        ui.picker.installed = Some(vec![TranscriptionModelId::CohereTranscribe]);
        vocabulary::fixture(ui, true);
    }),
    // Whisper reads only the terms that fit its prompt: the sheet says how many.
    ("vocabulary-budget", |ui| {
        *ui = portal_fixture();
        ui.settings.transcription.model = TranscriptionModelId::WhisperLargeV3Turbo;
        ui.picker.installed = Some(vec![TranscriptionModelId::WhisperLargeV3Turbo]);
        vocabulary::fixture(ui, true);
        let entries: Vec<_> = (1..=52)
            .map(|n| crate::dictation::vocabulary::VocabularyEntry {
                term: format!("Project codename {n}"),
                sounds_like: Vec::new(),
            })
            .collect();
        ui.settings.vocabulary = entries;
        ui.vocabulary.reload(&ui.settings.vocabulary);
    }),
    ("mac-settings-recording", |ui| {
        *ui = mac_fixture();
        let held = crate::app_settings::HotkeyModifiers {
            option: Some(crate::app_settings::ModifierSide::Either),
            command: Some(crate::app_settings::ModifierSide::Either),
            ..Default::default()
        };
        ui.capture = Capture::Listening {
            target: ShortcutTarget::Dictation,
            message: None,
            held,
        };
    }),
    ("mac-settings-permissions", |ui| {
        platform_settings::mac_permissions_fixture(ui, false)
    }),
    ("mac-settings-permissions-stale", |ui| {
        platform_settings::mac_permissions_fixture(ui, true)
    }),
    ("mac-settings-pause-browser", |ui| {
        *ui = mac_fixture();
        ui.settings.recording_audio_behavior =
            crate::app_settings::RecordingAudioBehavior::PauseMedia;
        ui.settings.pause_browser_media = true;
        ui.platform.system_audio = false;
    }),
    ("mac-settings-advanced", |ui| {
        *ui = mac_fixture();
        ui.advanced = vec![Pane::General];
    }),
    ("mac-settings-dev-channel", |ui| {
        *ui = mac_fixture();
        ui.settings.updates.channel = Some(crate::app_settings::UpdateChannel::Dev);
    }),
    // A local build: About's badge and quiet status line, both parts pinned
    // independent of the render host.
    ("mac-local-build", |ui| {
        *ui = mac_fixture();
        ui.pane = Pane::About;
        ui.build_preview = Some(BuildKind::Local {
            version: "3.4.0",
            commit: Some("fc837db"),
        });
        if let Some(view) = &mut ui.view {
            view.update_status = DesktopUpdateStatus::SourceBuild;
        }
    }),
    ("mac-test-build", |ui| {
        *ui = mac_fixture();
        ui.pane = Pane::About;
        ui.build_preview = Some(BuildKind::Test);
    }),
    ("mac-update-ready", |ui| {
        *ui = staged_update(None);
    }),
    ("mac-update-recording", |ui| {
        *ui = staged_update(Some(sidebar_update::MeetingHold::Recording));
    }),
    ("mac-update-finishing", |ui| {
        *ui = staged_update(Some(sidebar_update::MeetingHold::Finishing));
    }),
    ("mac-update-sheet", |ui| {
        *ui = mac_fixture();
        super::update_sheet::fixture(ui);
    }),
    // A check the person asked for, under way.
    ("mac-update-checking", |ui| {
        *ui = mac_fixture();
        ui.pane = Pane::About;
        ui.update_asked = true;
        if let Some(view) = &mut ui.view {
            view.update_status = DesktopUpdateStatus::Checking;
        }
    }),
    ("mac-update-downloading", |ui| {
        *ui = mac_fixture();
        ui.pane = Pane::About;
        if let Some(view) = &mut ui.view {
            view.update_status = DesktopUpdateStatus::Downloading;
        }
    }),
    ("windows-settings", |ui| {
        *ui = fixture(DesktopShortcuts::Registered);
        ui.platform = platform::PlatformState::preview(platform::Capabilities::WINDOWS);
        ui.host = platform::PlatformHost::Fixture(Vec::new());
        ui.settings.paste_with_shift = false;
    }),
    ("meetings", |ui| {
        *ui = mac_fixture();
        ui.pane = Pane::Meetings;
    }),
    ("meetings-settings", |ui| {
        *ui = mac_fixture();
        ui.meetings.view = meetings::View::Settings;
        ui.pane = Pane::Meetings;
        calls_fixture(ui, false);
    }),
    // The Calls sheet: Ask each time for every call, Slack huddles
    // recording automatically, a website not offered, and the calls Hex
    // has seen, newest first.
    ("meetings-calls", |ui| {
        *ui = mac_fixture();
        ui.meetings.view = meetings::View::Settings;
        ui.pane = Pane::Meetings;
        calls_fixture(ui, true);
    }),
    // Before Hex has seen a call or saved an answer.
    ("meetings-calls-empty", |ui| {
        *ui = mac_fixture();
        ui.meetings.view = meetings::View::Settings;
        ui.pane = Pane::Meetings;
        ui.settings.meetings.providers.clear();
        calls::fixture(ui, Vec::new(), CALLS_NOW_MS, true);
    }),
    ("meetings-notes", |ui| {
        *ui = mac_fixture();
        meetings_on_codex(ui);
        ui.meetings.view = meetings::View::Settings;
        ui.pane = Pane::Meetings;
    }),
    ("meetings-questions-menu", |ui| {
        *ui = mac_fixture();
        meetings_on_codex(ui);
        ui.settings.meetings.questions.engine = Some("codex:gpt-6.1-sol".into());
        ui.meetings.view = meetings::View::Settings;
        ui.pane = Pane::Meetings;
        ui.open = Some(Menu::Pick("meeting-questions-engine"));
    }),
    ("meetings-notes-unavailable", |ui| {
        *ui = mac_fixture();
        ui.settings.labs.ai_cleanup_server = true;
        ui.platform.notes = super::platform::NotesAvailability::NotEnabled;
        ui.meetings.view = meetings::View::Settings;
        ui.pane = Pane::Meetings;
    }),
    ("meetings-notes-writer", |ui| {
        *ui = mac_fixture();
        meetings_on_codex(ui);
        ui.meetings.view = meetings::View::Settings;
        ui.pane = Pane::Meetings;
        ui.open = Some(Menu::Pick("meeting-notes-writer"));
    }),
    ("meetings-codex-notes", meetings_codex_notes),
    ("meetings-requests", |ui| {
        *ui = mac_fixture();
        meetings_on_codex(ui);
        ui.meetings.select("preview-notes".into());
        ui.meetings.tab = Some(super::meeting_tabs::MeetingTab::Requests);
        super::meeting_tabs::requests::fixture(ui, "preview-notes");
        ui.pane = Pane::Meetings;
    }),
    ("meetings-transcript-ask", |ui| {
        *ui = mac_fixture();
        meetings_on_codex(ui);
        ui.meetings.select("preview-notes".into());
        ui.meetings.tab = Some(super::meeting_tabs::MeetingTab::Transcript);
        super::meeting_tabs::requests::fixture(ui, "preview-notes");
        ui.pane = Pane::Meetings;
    }),
    ("meetings-recent", |ui| {
        *ui = mac_fixture();
        meetings_on_codex(ui);
        ui.meetings.select("preview-notes".into());
        ui.meetings.tab = Some(super::meeting_tabs::MeetingTab::Transcript);
        super::meeting_tabs::requests::fixture(ui, "preview-notes");
        ui.files.recent = vec![
            "Who owns the next step?".into(),
            "What did we agree on about the launch date?".into(),
        ];
        ui.open = Some(super::Menu::Pick("meeting-recent"));
        ui.pane = Pane::Meetings;
    }),
    ("meetings-requests-sessions", |ui| {
        *ui = mac_fixture();
        meetings_on_codex(ui);
        ui.meetings.select("preview-notes".into());
        ui.meetings.tab = Some(super::meeting_tabs::MeetingTab::Requests);
        super::meeting_tabs::requests::fixture(ui, "preview-notes");
        ui.open = Some(super::Menu::Pick("meeting-sessions"));
        ui.pane = Pane::Meetings;
    }),
    // A question that read other recordings, and one waiting for leave.
    ("meetings-requests-linked", |ui| {
        *ui = mac_fixture();
        meetings_on_codex(ui);
        ui.meetings.select("preview-notes".into());
        ui.meetings.tab = Some(super::meeting_tabs::MeetingTab::Requests);
        super::meeting_tabs::linked::fixture(ui, "preview-notes", false);
        ui.pane = Pane::Meetings;
    }),
    ("meetings-requests-consent", |ui| {
        *ui = mac_fixture();
        meetings_on_codex(ui);
        ui.meetings.select("preview-notes".into());
        ui.meetings.tab = Some(super::meeting_tabs::MeetingTab::Requests);
        super::meeting_tabs::linked::fixture(ui, "preview-notes", true);
        ui.pane = Pane::Meetings;
    }),
    ("meetings-prompt", |ui| {
        *ui = mac_fixture();
        meetings_on_codex(ui);
        ui.meetings.view = meetings::View::Settings;
        ui.pane = Pane::Meetings;
        super::meeting_notes::open_prompt(ui);
    }),
    // Summaries' picker open: Off, On this Mac, OpenCode, each saying what
    // it does; then with Apple Intelligence off, On this Mac kept, disabled,
    // with the fix.
    ("meetings-summaries", |ui| {
        *ui = mac_fixture();
        ui.meetings.view = meetings::View::Settings;
        ui.pane = Pane::Meetings;
        ui.open = Some(Menu::Pick("meeting-summaries"));
    }),
    ("meetings-summaries-unavailable", |ui| {
        *ui = mac_fixture();
        ui.platform.notes = platform::NotesAvailability::NotEnabled;
        ui.meetings.view = meetings::View::Settings;
        ui.pane = Pane::Meetings;
        ui.open = Some(Menu::Pick("meeting-summaries"));
    }),
    // Summaries set to OpenCode: its model nested under it, then with
    // OpenCode not running, the saved model kept.
    ("meetings-summary-model", |ui| {
        summary_model_scene(ui, models::Models::fixture())
    }),
    ("meetings-summary-model-not-running", |ui| {
        summary_model_scene(ui, models::Models::fixture_not_running())
    }),
    // System Audio not yet allowed: tap Allow to wait, again to grant.
    ("meetings-allow", |ui| {
        *ui = mac_fixture();
        ui.platform.system_audio = false;
        ui.meetings.view = meetings::View::Settings;
        ui.pane = Pane::Meetings;
    }),
    ("meetings-calendar", |ui| {
        *ui = mac_fixture();
        ui.settings.meetings.calendar.connected = true;
        ui.settings.meetings.calendar.excluded_calendars = vec!["birthdays".into()];
        ui.platform.calendar = platform::CalendarView::preview();
        ui.meetings.view = meetings::View::Settings;
        ui.pane = Pane::Meetings;
    }),
    ("meetings-calendar-denied", |ui| {
        *ui = mac_fixture();
        ui.platform.calendar.access = crate::calendar::CalendarAccess::Denied;
        ui.meetings.view = meetings::View::Settings;
        ui.pane = Pane::Meetings;
    }),
    ("files", |ui| files_scene(ui, files::FilesPane::fixture())),
    ("assistant", assistant::fixture::conversation),
    ("assistant-answering", assistant::fixture::answering),
    ("assistant-places", assistant::fixture::places),
    ("assistant-place-opened", assistant::fixture::place_opened),
    ("assistant-lab-opened", assistant::fixture::lab_opened),
    ("assistant-start", assistant::fixture::start),
    ("assistant-start-russian", assistant::fixture::start_russian),
    ("assistant-start-broke", assistant::suggested::broke),
    ("assistant-start-meetings", assistant::suggested::meetings),
    ("assistant-new-for-you", assistant::new_for_you),
    ("assistant-new-for-you-more", assistant::new_for_you_more),
    ("assistant-connect", assistant::fixture::connect),
    ("assistant-setup-unreachable", assistant::connect::scene),
    ("assistant-settings", assistant::fixture::settings),
    ("assistant-consent", assistant::fixture::consent),
    ("assistant-steps", assistant::fixture::steps),
    ("assistant-agent-consent", assistant::fixture::agent_consent),
    ("assistant-recordings", assistant::fixture::recordings),
    ("assistant-steps-open", assistant::fixture::steps_open),
    ("assistant-knew", assistant::fixture::knew),
    ("assistant-web", assistant::fixture::web_answer),
    ("assistant-web-off", assistant::fixture::web_off),
    ("assistant-web-held", assistant::fixture::web_held),
    ("assistant-web-answering", assistant::fixture::web_answering),
    ("assistant-cards", assistant::fixture_cards::cards),
    ("assistant-cards-more", assistant::fixture_cards::cards_more),
    ("assistant-cards-held", assistant::fixture_cards::cards_held),
    (
        "assistant-cards-prompt",
        assistant::fixture_cards::cards_prompt,
    ),
    (
        "assistant-cards-prompt-edit",
        assistant::fixture_cards::cards_prompt_edit,
    ),
    ("assistant-applied", assistant::fixture_cards::applied),
    ("assistant-whats-new", assistant::fixture_cards::whats_new),
    ("assistant-updated", assistant::fixture_cards::updated),
    ("whats-new", whats_new::scene),
    ("whats-new-dot", whats_new::scene_dot),
    ("assistant-vocab-card", assistant::fixture_cards::vocab_card),
    (
        "assistant-vocab-applied",
        assistant::fixture_cards::vocab_applied,
    ),
    ("assistant-vocab-edit", assistant::fixture_cards::vocab_edit),
    (
        "assistant-change-both",
        assistant::fixture_cards::change_both,
    ),
    (
        "assistant-change-coming",
        assistant::fixture_cards::change_coming,
    ),
    ("assistant-setup-ask", assistant::setup_fixture::setup_ask),
    (
        "assistant-setup-follow",
        assistant::setup_fixture::setup_follow,
    ),
    (
        "assistant-setup-follow-ru",
        assistant::setup_fixture::setup_follow_ru,
    ),
    ("assistant-setup-plan", assistant::setup_fixture::setup_plan),
    (
        "assistant-setup-local-model",
        assistant::built_in_fixture::setup_local_model,
    ),
    (
        "assistant-setup-local-model-low",
        assistant::built_in_fixture::setup_local_model_low,
    ),
    (
        "assistant-setup-local-model-downloading",
        assistant::built_in_fixture::setup_local_model_downloading,
    ),
    (
        "assistant-card-local-model",
        assistant::built_in_fixture::card_local_model,
    ),
    ("assistant-setup-kept", assistant::setup_fixture::setup_kept),
    (
        "assistant-setup-result",
        assistant::setup_fixture::setup_result,
    ),
    (
        "assistant-setup-preset",
        assistant::setup_fixture::setup_preset,
    ),
    (
        "assistant-setup-preset-codex",
        assistant::setup_fixture::setup_preset_codex,
    ),
    (
        "assistant-setup-preset-shortcuts",
        assistant::setup_fixture::setup_preset_shortcuts,
    ),
    (
        "assistant-setup-preset-shortcuts-recording",
        assistant::keys::preset_recording,
    ),
    (
        "assistant-setup-preset-shortcuts-recorded",
        assistant::keys::preset_recorded,
    ),
    ("assistant-shortcuts-card", assistant::keys::answer),
    (
        "assistant-setup-preset-terms",
        assistant::terms_fixture::preset_terms_open,
    ),
    ("assistant-plan-terms", assistant::terms_fixture::plan_terms),
    (
        "assistant-plan-terms-open",
        assistant::terms_fixture::plan_terms_open,
    ),
    (
        "assistant-setup-returning",
        assistant::setup_fixture::setup_returning,
    ),
    (
        "assistant-setup-returning-plan",
        assistant::setup_fixture::setup_returning_plan,
    ),
    (
        "assistant-long-follow-german",
        assistant::long_fixture::follow_german,
    ),
    (
        "assistant-long-plan-russian",
        assistant::long_fixture::plan_russian,
    ),
    (
        "assistant-long-choice-russian",
        assistant::long_fixture::choice_russian,
    ),
    ("assistant-long-values", assistant::long_fixture::values),
    (
        "assistant-long-values-open",
        assistant::long_fixture::values_open,
    ),
    ("meetings-cited", assistant::fixture::meeting_cited),
    // Opened from a meeting's Requests: Back to Requests.
    ("meetings-cited-requests", |ui| {
        assistant::fixture::meeting_cited(ui);
        if let Some(from) = ui.came_from.as_mut() {
            from.origin = assistant::jump::Origin::Requests {
                kind: crate::assistant::recordings::Kind::Meeting,
                id: "preview-arcade".into(),
                session: 3,
            };
        }
    }),
    (
        "meetings-cited-notes",
        assistant::fixture::meeting_notes_cited,
    ),
    (
        "meetings-cited-long",
        assistant::fixture::meeting_cited_long,
    ),
    ("files-cited", assistant::fixture::file_cited),
    (
        "files-cited-listening",
        assistant::fixture::file_cited_listening,
    ),
    ("history-cited", assistant::fixture::history_cited),
    ("files-playback", |ui| files_playback(ui, true)),
    ("files-playback-folded", |ui| files_playback(ui, false)),
    ("files-playback-cleanup", |ui| {
        files_playback(ui, true);
        ui.files.tab = Some(files::Tab::Version(2));
    }),
    ("meetings-playback", |ui| meetings_playback(ui, true)),
    ("meetings-player", |ui| {
        meetings_playback(ui, false);
        ui.settings.labs.ai_cleanup_server = false;
    }),
    ("meetings-playback-folded", |ui| {
        meetings_playback(ui, false)
    }),
    ("sidebar-foldable", |ui| {
        files_scene(ui, files::FilesPane::fixture());
        ui.settings.labs.collapsible_sidebar = true;
        ui.sidebar_tip = Some("sidebar-close");
    }),
    ("sidebar-folded", |ui| {
        files_scene(ui, files::FilesPane::fixture());
        ui.settings.labs.collapsible_sidebar = true;
        ui.settings.labs.sidebar_collapsed = true;
        ui.sidebar_tip = Some("nav-meetings");
    }),
    ("files-working", |ui| {
        files_scene(ui, files::FilesPane::working_fixture())
    }),
    ("files-clean-up", |ui| {
        files_scene(ui, files::FilesPane::fixture());
        ui.files.tab = Some(files::Tab::Version(4));
    }),
    ("files-version-info", |ui| {
        files_scene(ui, files::FilesPane::fixture());
        ui.files.tab = Some(files::Tab::Version(5));
        ui.files.hover = Some("info");
    }),
    ("files-edit", |ui| {
        files_scene(ui, files::FilesPane::fixture());
        ui.files.tab = Some(files::Tab::Version(4));
        let record = ui.files.selected().cloned();
        let text = record.and_then(|record| Some(record.version(4)?.text.clone()));
        // Long enough to scroll inside the field.
        ui.files.edit = rune::TextEdit::new(vec![text.unwrap_or_default(); 3].join("\n\n"));
        ui.files.edit.focused = true;
        ui.files.editing = Some(4);
    }),
    ("files-original", |ui| {
        files_scene(ui, files::FilesPane::fixture());
        ui.files.tab = Some(files::Tab::Version(1));
    }),
    ("files-summary", |ui| {
        files_scene(ui, files::FilesPane::fixture());
        ui.files.tab = Some(files::Tab::Version(3));
    }),
    ("files-session", |ui| {
        files_scene(ui, files::FilesPane::session_fixture());
        let server = &mut ui.settings.dictation_processing.server;
        server.runs_on = crate::app_settings::CleanupRunsOn::Codex;
        server.codex_model = "gpt-6-luna".into();
        ui.files.tab = Some(files::Tab::Version(3));
    }),
    ("files-model-menu", |ui| {
        files_scene(ui, files::FilesPane::session_fixture());
        let server = &mut ui.settings.dictation_processing.server;
        server.runs_on = crate::app_settings::CleanupRunsOn::Codex;
        server.codex_model = "gpt-6-luna".into();
        ui.files.tab = Some(files::Tab::Version(3));
        ui.open = Some(Menu::Pick("files-composer-model"));
    }),
    ("files-versions", |ui| {
        files_scene(ui, files::FilesPane::fixture());
        ui.files.tab = Some(files::Tab::Version(3));
        ui.open = Some(Menu::Pick("files-versions"));
    }),
    ("files-more", |ui| {
        files_scene(ui, files::FilesPane::fixture());
        ui.files.opener = Some("QuickTime Player".into());
        ui.open = Some(Menu::Pick("files-more"));
    }),
    ("files-again", |ui| {
        files_scene(ui, files::FilesPane::fixture());
        ui.files.tab = Some(files::Tab::Version(1));
        ui.files.again = Some(files::Again {
            record: "preview-interview".into(),
            model: crate::transcription::models::TranscriptionModelId::WhisperLargeV3Turbo,
            name: "Whisper Large v3 Turbo".into(),
            language: "ru".into(),
        });
    }),
    ("files-empty", |ui| {
        files_scene(ui, files::FilesPane::empty_fixture())
    }),
    ("files-settings", |ui| {
        files_scene(ui, files::FilesPane::fixture());
        ui.settings.transcription = crate::transcription::models::TranscriptionSelection {
            model: crate::transcription::models::TranscriptionModelId::WhisperLargeV3Turbo,
            language: "ru".into(),
        };
        ui.settings.labs.ai_cleanup_server = true;
        ui.settings.dictation_processing.server.runs_on = crate::app_settings::CleanupRunsOn::Local;
        ui.files.view = files::View::Settings;
    }),
    ("files-engine-menu", |ui| {
        files_scene(ui, files::FilesPane::fixture());
        ui.settings.labs.ai_cleanup_server = true;
        let server = &mut ui.settings.dictation_processing.server;
        server.runs_on = crate::app_settings::CleanupRunsOn::Codex;
        server.codex_model = "gpt-6-luna".into();
        server.openrouter_model = "google/gemma-3-4b-it".into();
        server.url = "http://127.0.0.1:1234/v1".into();
        server.custom_model = "gemma-4-e4b-it-mlx-4bit".into();
        ui.files.codex_models = files::FilesPane::fixture_codex_models();
        ui.files.view = files::View::Settings;
        ui.open = Some(Menu::Pick("files-request-engine"));
    }),
    // Cleanup on dictation's Codex, its Reasoning following dictation's.
    ("files-settings-codex", |ui| {
        files_scene(ui, files::FilesPane::fixture());
        ui.settings.labs.ai_cleanup_server = true;
        let server = &mut ui.settings.dictation_processing.server;
        server.runs_on = crate::app_settings::CleanupRunsOn::Codex;
        server.codex_model = "gpt-6-luna".into();
        server.codex_effort = "high".into();
        ui.files.codex_models = files::FilesPane::fixture_codex_models();
        ui.files.view = files::View::Settings;
    }),
    ("files-settings-prompt", |ui| {
        files_scene(ui, files::FilesPane::fixture());
        ui.settings.files.use_default_prompt = false;
        ui.files.view = files::View::Settings;
    }),
    ("files-quick", |ui| {
        files_scene(ui, files::FilesPane::fixture());
        ui.settings.transcription = crate::transcription::models::TranscriptionSelection {
            model: crate::transcription::models::TranscriptionModelId::WhisperLargeV3Turbo,
            language: "ru".into(),
        };
        ui.settings.files.quick_prompts[2].prompt = "Only my own tasks, as a checklist.".into();
        ui.files.view = files::View::Settings;
        files::open_quick(ui, 0);
    }),
    // Setup before anything is chosen: System audio to allow, Ask each
    // time, and Calendar to connect.
    ("meetings-off", |ui| {
        *ui = mac_fixture();
        ui.settings.meetings.enabled = false;
        ui.platform.system_audio = false;
        ui.pane = Pane::Meetings;
    }),
    // Setup with System audio allowed and Calendar connected, its
    // reminder offered beneath.
    ("meetings-setup-ready", |ui| {
        *ui = mac_fixture();
        ui.settings.meetings.enabled = false;
        ui.settings.meetings.calendar.connected = true;
        ui.platform.calendar = platform::CalendarView::preview();
        ui.pane = Pane::Meetings;
    }),
    ("meetings-recording", |ui| {
        *ui = mac_fixture();
        ui.meetings.select("preview-live".into());
        ui.pane = Pane::Meetings;
    }),
    ("meetings-actions", |ui| {
        *ui = mac_fixture();
        ui.open = Some(Menu::MeetingActions);
        ui.pane = Pane::Meetings;
    }),
    ("meetings-delete", |ui| {
        *ui = mac_fixture();
        ui.meetings.delete_armed = Some("preview-notes".into());
        ui.pane = Pane::Meetings;
    }),
    // Delete transcript lines: two saved turns checked, the bar asking,
    // then its one confirmation.
    ("meetings-select", |ui| {
        *ui = mac_fixture();
        ui.meetings.selection.select_lines(&[
            crate::meeting::TranscriptEntryKey {
                source: crate::meeting::MeetingSource::System,
                start_ms: 1_000,
                end_ms: 2_000,
            },
            crate::meeting::TranscriptEntryKey {
                source: crate::meeting::MeetingSource::Microphone,
                start_ms: 9_000,
                end_ms: 10_000,
            },
        ]);
        ui.pane = Pane::Meetings;
    }),
    ("meetings-select-confirm", |ui| {
        *ui = mac_fixture();
        ui.meetings.selection.select_lines(&[
            crate::meeting::TranscriptEntryKey {
                source: crate::meeting::MeetingSource::System,
                start_ms: 1_000,
                end_ms: 2_000,
            },
            crate::meeting::TranscriptEntryKey {
                source: crate::meeting::MeetingSource::Microphone,
                start_ms: 9_000,
                end_ms: 10_000,
            },
        ]);
        ui.meetings.selection.delete_armed = true;
        ui.pane = Pane::Meetings;
    }),
    ("meetings-rename", |ui| {
        *ui = mac_fixture();
        ui.meetings.renaming = Some("preview-notes".into());
        ui.meetings.rename = TextEdit::new("Arcade launch plan");
        ui.pane = Pane::Meetings;
    }),
    // Labs › Meeting tags: the list filtered to one tag, and the selected
    // recording's tag editor suggesting a tag from another recording.
    ("meetings-tags", |ui| {
        *ui = mac_fixture();
        ui.settings.labs.meeting_tags = true;
        ui.meetings.tag_filter = Some("Anomaly Arcade".into());
        ui.meetings.tagging = Some("preview-notes".into());
        ui.meetings.tag_draft = TextEdit::new("De");
        ui.pane = Pane::Meetings;
    }),
    ("meetings-failed", |ui| {
        *ui = mac_fixture();
        ui.meetings.select("preview-failed".into());
        ui.pane = Pane::Meetings;
    }),
    ("meetings-chapters", |ui| {
        *ui = mac_fixture();
        ui.meetings = meetings::MeetingsPane::chapters_fixture();
        ui.pane = Pane::Meetings;
    }),
    ("meetings-audio-off", |ui| {
        *ui = mac_fixture();
        ui.platform.system_audio = false;
        ui.pane = Pane::Meetings;
    }),
    ("meetings-off-sidebar", |ui| {
        *ui = mac_fixture();
        ui.settings.meetings.enabled = false;
        ui.pane = Pane::Meetings;
    }),
    ("meetings-empty", |ui| {
        *ui = mac_fixture();
        ui.meetings = meetings::MeetingsPane::default();
        ui.pane = Pane::Meetings;
    }),
    #[cfg(hex_capture)]
    ("mac-scrawl-off", |ui| scrawl_fixture(ui, false, |_| {})),
    #[cfg(hex_capture)]
    ("mac-scrawl", |ui| scrawl_fixture(ui, true, |_| {})),
    #[cfg(hex_capture)]
    ("mac-routing-rules", |ui| {
        scrawl_fixture(ui, true, |_| {});
        scrawl::routing_rules::fixture(ui, true, false);
    }),
    #[cfg(hex_capture)]
    ("mac-routing-add", |ui| {
        scrawl_fixture(ui, true, |_| {});
        scrawl::routing_rules::fixture(ui, true, true);
    }),
    #[cfg(hex_capture)]
    ("mac-scrawl-open", |ui| {
        scrawl_fixture(ui, true, |_| {});
        ui.capture_folds.how_it_works = true;
        ui.settings.labs.annotate_replay = true;
    }),
    #[cfg(hex_capture)]
    ("mac-scrawl-running", |ui| {
        scrawl_fixture(ui, true, |view| view.scrawl_running = true)
    }),
    #[cfg(hex_capture)]
    ("mac-scrawl-permission", |ui| {
        scrawl_fixture(ui, true, |view| view.screen_recording = false)
    }),
    #[cfg(hex_capture)]
    ("mac-scrawl-restart", |ui| {
        scrawl_fixture(ui, true, |view| {
            view.screen_recording = false;
            view.screen_needs_restart = true;
        })
    }),
    // Labs › Install agent skill from Annotate: every agent state, the
    // copyable skills command, and the Command-line tool.
    #[cfg(hex_capture)]
    ("mac-scrawl-agents", |ui| {
        scrawl_fixture(ui, true, |_| {});
        ui.settings.labs.annotate_agent_install = true;
        ui.agents = scrawl::Agents::fixture();
    }),
    ("mac-voice-filter", |ui| {
        *ui = mac_fixture();
        ui.pane = Pane::VoiceFilter;
    }),
    ("mac-voice-filter-muted", |ui| {
        *ui = mac_fixture();
        ui.platform.tuning.mode = crate::audio::voice_filter::VoiceFilterMode::Muted;
        ui.platform.demo = Some(fun::preview_demo(
            false,
            Some(crate::audio::hex_microphone::DemoPlaybackTrack::Effect(
                crate::audio::voice_filter::VoiceFilterMode::Robot,
            )),
        ));
        ui.pane = Pane::VoiceFilter;
    }),
    ("mac-voice-filter-driver-missing", |ui| {
        *ui = mac_fixture();
        if let Some(driver) = &mut ui.platform.hex_microphone {
            driver.driver_bundle_installed = false;
            driver.driver_loaded = false;
            driver.mic_in_use = false;
            driver.sink_streaming = false;
            driver.installed_version = None;
            driver.active_apps.clear();
        }
        if let Some(demo) = &mut ui.platform.demo {
            demo.has_recording = false;
        }
        ui.pane = Pane::VoiceFilter;
    }),
    ("voice-filter", |ui| {
        *ui = fixture(DesktopShortcuts::Commands);
        ui.platform = platform::PlatformState::preview(platform::Capabilities::LINUX);
        ui.host = platform::PlatformHost::Fixture(Vec::new());
        ui.settings.experimental.hex_microphone = true;
        ui.pane = Pane::VoiceFilter;
    }),
    ("voice-filter-unavailable", |ui| {
        *ui = fixture(DesktopShortcuts::Commands);
        ui.platform = platform::PlatformState::preview(platform::Capabilities::LINUX);
        ui.host = platform::PlatformHost::Fixture(Vec::new());
        if let Some(source) = &mut ui.platform.hex_microphone {
            source.driver_loaded = false;
            source.action_state = crate::audio::hex_microphone::DriverActionState::Failed(
                "pw-cat was not found; Hex Microphone needs PipeWire".into(),
            );
        }
        ui.settings.experimental.hex_microphone = true;
        ui.pane = Pane::VoiceFilter;
    }),
    ("mac-hud-lab", |ui| {
        *ui = mac_fixture();
        ui.platform.developer = true;
        ui.pane = Pane::HudLab;
    }),
    ("mac-labs", labs_with_some_on),
    ("mac-labs-fits", labs::fits::scene),
    // Where hex://labs/live-text lands: its group's chip.
    ("mac-labs-link", |ui| {
        *ui = mac_fixture();
        ui.labs_open = true;
        ui.lab_store.group = Some(crate::labs::Feature::LiveText.group());
    }),
    ("mac-labs-on", |ui| {
        labs_with_some_on(ui);
        ui.lab_store.tab = labs::Tab::On;
    }),
    ("mac-labs-category", |ui| {
        labs_with_some_on(ui);
        ui.lab_store.group = Some(crate::labs::Group::Shortcuts);
    }),
    ("mac-labs-search", |ui| {
        labs_with_some_on(ui);
        ui.lab_store.search = rune::TextEdit::new("paste".to_string());
    }),
    // A lab's own settings on its card while it's on.
    ("mac-labs-settings", |ui| {
        labs_with_some_on(ui);
        ui.settings.labs.unload_idle = true;
        ui.lab_store.group = Some(crate::labs::Feature::UnloadIdle.group());
    }),
    #[cfg(all(target_os = "macos", hex_capture))]
    ("mac-screenshots", labs::screenshots::scene),
    #[cfg(all(target_os = "macos", hex_capture))]
    ("mac-capture-annotate", labs::screenshots::annotate_scene),
    // Unified Capture settings with every fold resting closed, then open.
    #[cfg(all(target_os = "macos", hex_capture))]
    ("mac-capture", |ui| capture_fixture(ui, false)),
    #[cfg(all(target_os = "macos", hex_capture))]
    ("mac-capture-expanded", |ui| capture_fixture(ui, true)),
    ("mac-labs-screenshots", |ui| {
        labs_with_some_on(ui);
        ui.settings.labs.screenshots = true;
        ui.lab_store.group = Some(crate::labs::Feature::Screenshots.group());
    }),
    ("mac-translate-missing", |ui| {
        *ui = mac_fixture();
        ui.translation_preview = Some(crate::translate::ResultView {
            source: "English".into(),
            target: "Japanese".into(),
            original: "Where is the train station?".into(),
            message: "Download both languages in System Settings → General → Language & Region → Translation Languages.".into(),
            ..Default::default()
        });
    }),
    ("mac-translate-result", |ui| {
        *ui = mac_fixture();
        ui.translation_preview = Some(crate::translate::ResultView {
            source: "English".into(),
            target: "Spanish".into(),
            original: "Where is the train station?".into(),
            translation: "¿Dónde está la estación de tren?".into(),
            ..Default::default()
        });
    }),
    // Labs › Translate's card while on: its shortcut, target language, and
    // spoken translation.
    ("mac-labs-translate", |ui| {
        labs_with_some_on(ui);
        ui.settings.labs.translate = true;
        ui.lab_store.search = rune::TextEdit::new("Translate".to_owned());
    }),
    // Labs › YOLO mode's card while on, limited to two apps.
    ("mac-labs-yolo-mode", |ui| {
        labs_with_some_on(ui);
        ui.settings.labs.yolo_mode = true;
        ui.settings.labs.yolo_mode_apps = vec!["Messages".into(), "Slack".into()];
        crate::labs::apply(&ui.settings.labs);
        ui.lab_store.search = rune::TextEdit::new("YOLO".to_owned());
    }),
    // Labs › Backup microphone's card while on, with a backup chosen, and
    // again with its menu open.
    ("mac-labs-backup-microphone", backup_microphone_lab),
    ("mac-labs-backup-microphone-picker", |ui| {
        backup_microphone_lab(ui);
        ui.open = Some(Menu::Pick("backup-microphone"));
    }),
    // The same card with its Only in picker open over the cards below.
    ("mac-labs-yolo-mode-picker", |ui| {
        labs_with_some_on(ui);
        ui.settings.labs.yolo_mode = true;
        ui.settings.labs.yolo_mode_apps = vec!["Slack".into()];
        crate::labs::apply(&ui.settings.labs);
        ui.lab_store.group = Some(crate::labs::Feature::YoloMode.group());
        modes::fixture_catalog(ui);
        ui.modes.picker_target = modes::PickerTarget::YoloMode;
        ui.modes.application_picker_open = true;
    }),
    // Labs › Transcribe dropped audio: a file Hex reads held over the window,
    // and one file at 42% with two behind it.
    ("drop-hover", |ui| {
        *ui = portal_fixture();
        ui.settings.labs.drop_transcribe = true;
        crate::labs::apply(&ui.settings.labs);
        ui.drop =
            drop_transcribe::DropTranscribe::fixture_dragging(drop_transcribe::Drag::Accepted);
    }),
    ("drop-running", |ui| {
        *ui = portal_fixture();
        ui.settings.labs.drop_transcribe = true;
        crate::labs::apply(&ui.settings.labs);
        ui.drop = drop_transcribe::DropTranscribe::fixture_running();
    }),
    // Its own card while on: the button that opens the file dialog, for the
    // desktops that report no file drags.
    ("mac-labs-drop-transcribe", |ui| {
        labs_with_some_on(ui);
        ui.settings.labs.drop_transcribe = true;
        ui.lab_store.group = Some(crate::labs::Feature::DropTranscribe.group());
    }),
    // Labs on Windows and Linux: only their OS's labs, groups holding a
    // lab that's on open.
    #[cfg(hex_capture)]
    ("windows-labs-recording", |ui| {
        recording_fixture(ui, platform::Capabilities::WINDOWS)
    }),
    #[cfg(hex_capture)]
    ("linux-labs-recording", |ui| {
        recording_fixture(ui, platform::Capabilities::LINUX)
    }),
    ("windows-labs", |ui| {
        *ui = fixture(DesktopShortcuts::Registered);
        ui.platform = platform::PlatformState::preview(platform::Capabilities::WINDOWS);
        ui.host = platform::PlatformHost::Fixture(Vec::new());
        ui.settings.paste_with_shift = true;
        ui.labs_open = true;
    }),
    ("linux-labs", |ui| {
        *ui = portal_fixture();
        ui.platform.caps = platform::Capabilities::LINUX;
        ui.settings.labs.skip_pauses = true;
        ui.settings.labs.typed_text = true;
        ui.labs_open = true;
    }),
    ("mac-production", |ui| {
        *ui = mac_fixture();
        ui.settings.meetings.enabled = false;
    }),
    ("mac-activity", |ui| {
        *ui = mac_fixture();
        ui.platform.developer = true;
        ui.activity = activity::ActivityPane::fixture();
        ui.pane = Pane::Activity;
    }),
    // Toggle's cancel shortcut under the shortcut mode, on its default
    // (Escape), and on Wayland, where the desktop binds it.
    ("toggle-cancel", |ui| {
        *ui = mac_fixture();
        ui.settings.shortcut_mode = crate::dictation::ShortcutMode::Toggle;
    }),
    ("portal-toggle-cancel", |ui| {
        *ui = portal_fixture();
        ui.settings.shortcut_mode = crate::dictation::ShortcutMode::Toggle;
    }),
    // Labs › Cancel in any mode: Hold shows the cancel row too, on the key
    // the person saved (issue 3399).
    ("hold-cancel", |ui| {
        *ui = mac_fixture();
        ui.settings.cancel_hotkey = HotkeyBinding {
            modifiers: HotkeyModifiers::default(),
            key: Some(HotkeyKey {
                code: 105,
                label: "F13".into(),
            }),
        };
        ui.settings.labs.cancel_any_mode = true;
    }),
    ("mac-settings-sides", |ui| {
        *ui = mac_fixture();
        ui.advanced = vec![Pane::General];
        ui.settings.dictation_hotkey = HotkeyBinding {
            modifiers: HotkeyModifiers {
                option: Some(crate::app_settings::ModifierSide::Left),
                ..HotkeyModifiers::default()
            },
            key: None,
        };
    }),
    // The first run on macOS: setting up Hex, each permission state, the
    // practice game, and Hex is ready.
    ("mac-onboarding", |ui| {
        mac_first_run(ui, onboarding::MacStep::Model, Page::Download)
    }),
    ("mac-onboarding-permissions", |ui| {
        mac_first_run(ui, onboarding::MacStep::Setup, Page::Permissions)
    }),
    ("mac-onboarding-denied", |ui| {
        mac_first_run(ui, onboarding::MacStep::SetupDenied, Page::Permissions)
    }),
    ("mac-onboarding-stale", |ui| {
        mac_first_run(ui, onboarding::MacStep::SetupStale, Page::Permissions)
    }),
    ("mac-onboarding-restart", |ui| {
        mac_first_run(ui, onboarding::MacStep::SetupRestart, Page::Permissions)
    }),
    ("mac-onboarding-waiting", |ui| {
        mac_first_run(ui, onboarding::MacStep::SetupWaiting, Page::Waiting)
    }),
    ("mac-onboarding-sketch", |ui| {
        mac_first_run(ui, onboarding::MacStep::SetupWaiting, Page::Waiting);
        onboarding_kit::sketch_fixture(ui, 11.0);
    }),
    ("mac-onboarding-try", |ui| {
        mac_first_run(ui, onboarding::MacStep::TryIt, Page::Try)
    }),
    ("mac-onboarding-reopen", |ui| {
        mac_first_run(ui, onboarding::MacStep::TryItReopen, Page::Try)
    }),
    ("mac-onboarding-ready", |ui| {
        mac_first_run(ui, onboarding::MacStep::Done, Page::Ready)
    }),
    // Its three buttons in a Russian window, the longest of their words.
    ("mac-onboarding-ready-russian", |ui| {
        mac_first_run(ui, onboarding::MacStep::Done, Page::Ready);
        ui.settings.ui_language = Some("ru".into());
        crate::desktop::i18n::apply(Some("ru"));
    }),
    // After the practice's "Use tap to start".
    ("mac-onboarding-ready-tap", |ui| {
        *ui = mac_fixture();
        ui.settings.shortcut_mode = crate::dictation::ShortcutMode::Toggle;
        onboarding::mac_fixture(ui, onboarding::MacStep::Done);
        onboarding_kit::live::fixture(ui, Page::Ready);
    }),
];
