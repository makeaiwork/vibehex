//! What a setting is called in the window, where it lives, and how its
//! values read: a card says "Labs › Smart spacing, Off → On", never
//! `labs.smart_spacing false → true`. Labs features take their Labs row's
//! title; everything else, the features that are part of VibeHex from the
//! start included, comes from [`WHERE`]. The words are English, as the window's own, and a card
//! shows them through `tr`.
//!
//! Reading a model's value goes the other way: `"OpenCode"`, `"on"`,
//! `"True"`, `"0.3"` become what the key stores.

use serde_json::Value;

use super::parts::{self, Part};
use crate::app_settings::AppSettings;
use crate::control::settings;

/// The pane a setting lives in, where Show in … goes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Home {
    General,
    Output,
    History,
    Meetings,
    /// A Labs feature's row, by its `hex labs` name.
    Labs(&'static str),
    Annotate,
    Files,
}

/// Where a setting is, and what it is called.
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    /// `General › Shortcut`, levels in English.
    pub path: &'static str,
    pub name: String,
    pub home: Home,
}

/// `(key, path, name, home)` for every setting that isn't a switch in Labs.
/// A key that ends in `.` covers the keys under it.
pub const WHERE: &[(&str, &str, &str, Home)] = &[
    (
        "sound_effects",
        "General › While dictating",
        "Dictation sounds",
        Home::General,
    ),
    (
        "sound_effect_volume",
        "General › While dictating › Dictation sounds",
        "Sound volume",
        Home::General,
    ),
    (
        "sound_theme",
        "General › While dictating › Dictation sounds",
        "Sound set",
        Home::General,
    ),
    (
        "release_microphone_while_idle",
        "General › Microphone › Keep the mic ready",
        "Turn off the mic when not dictating",
        Home::General,
    ),
    (
        "avoid_bluetooth_microphone",
        "General › Microphone",
        "Prefer the Mac's mic over AirPods",
        Home::General,
    ),
    (
        "recording_audio_behavior",
        "General › While dictating",
        "Other audio while dictating",
        Home::General,
    ),
    (
        "recording_duck_volume",
        "General › While dictating",
        "Volume while recording",
        Home::General,
    ),
    (
        "pause_browser_media",
        "General › While dictating",
        "Also pause the browser",
        Home::General,
    ),
    (
        "shortcut_mode",
        "General › Shortcut",
        "Shortcut behavior",
        Home::General,
    ),
    (
        "double_tap_lock",
        "General › Shortcut",
        "Double-tap",
        Home::General,
    ),
    (
        "double_tap_only",
        "General › Shortcut",
        "Double-tap only",
        Home::General,
    ),
    (
        "dictation_hotkey",
        "General › Shortcut",
        "Dictation shortcut",
        Home::General,
    ),
    (
        "paste_last_hotkey",
        "General › Shortcut",
        "Paste last dictation",
        Home::General,
    ),
    (
        "cancel_hotkey",
        "General › Shortcut",
        "Esc to cancel",
        Home::General,
    ),
    (
        "raw_dictation_hotkey",
        "Output › Without processing",
        "Dictate without processing",
        Home::Output,
    ),
    (
        "second_dictation_hotkey",
        "General › Shortcut",
        "Second dictation shortcut",
        Home::General,
    ),
    (
        "model_switch_hotkey",
        "General › Shortcut",
        "Model switch shortcut",
        Home::General,
    ),
    (
        "vocabulary_add_hotkey",
        "General › Spelling",
        "Add selection to vocabulary",
        Home::General,
    ),
    (
        "stop_hotkey",
        "General › Shortcut",
        "Stop shortcut",
        Home::General,
    ),
    (
        "typed_text_hotkey",
        "Output › Typed text",
        "Transform typed text",
        Home::Output,
    ),
    (
        "terminal_paste_hotkey",
        "General › Shortcut",
        "Terminal paste shortcut",
        Home::General,
    ),
    (
        "screenshots.hotkey",
        "Labs › Screenshots",
        "Shortcut",
        Home::Labs("screenshots"),
    ),
    (
        "screenshots.record_hotkey",
        "Labs › Screenshots",
        "Record shortcut",
        Home::Labs("screenshots"),
    ),
    (
        "show_dock_icon",
        "General › App",
        "Show in Dock",
        Home::General,
    ),
    (
        "transcription.model",
        "General › Transcription",
        "Speech model",
        Home::General,
    ),
    (
        "transcription.language",
        "General › Transcription",
        "Dictation language",
        Home::General,
    ),
    // VibeHex: the cloud speech model's rows, under the speech model.
    (
        "cloud_speech.prompt_on",
        "General › Transcription",
        "Recognition prompt",
        Home::General,
    ),
    (
        "cloud_speech.prompt",
        "General › Transcription",
        "Recognition prompt",
        Home::General,
    ),
    (
        "vocabulary_boost",
        "General › Spelling",
        "Vocabulary",
        Home::General,
    ),
    (
        parts::PROMPT,
        "Output › AI cleanup",
        "Instructions",
        Home::Output,
    ),
    (
        parts::CLEANUP,
        "Output › AI cleanup",
        "Clean up with AI",
        Home::Output,
    ),
    (
        super::vocab::KEY,
        "General › Spelling",
        "Vocabulary",
        Home::General,
    ),
    (
        super::vocab_edit::KEY,
        "General › Spelling",
        "Vocabulary",
        Home::General,
    ),
    (
        "dictation_processing.server.runs_on",
        "Output › AI cleanup",
        "Runs on",
        Home::Output,
    ),
    (
        "dictation_processing.server.url",
        "Output › AI cleanup › Your server",
        "URL",
        Home::Output,
    ),
    (
        "dictation_processing.server.openrouter_model",
        "Output › AI cleanup › OpenRouter",
        "Model",
        Home::Output,
    ),
    (
        "dictation_processing.server.custom_model",
        "Output › AI cleanup › Your server",
        "Model",
        Home::Output,
    ),
    (
        "dictation_processing.server.local_model",
        "Output › AI cleanup › Built in",
        "Model",
        Home::Output,
    ),
    (
        "dictation_processing.server.codex_model",
        "Output › AI cleanup › Codex",
        "Model",
        Home::Output,
    ),
    (
        "dictation_processing.server.openai_model",
        "Output › AI cleanup › OpenAI",
        "Model",
        Home::Output,
    ),
    (
        "dictation_processing.server.codex_effort",
        "Output › AI cleanup › Codex",
        "Reasoning",
        Home::Output,
    ),
    (
        "dictation_processing.server.codex_wait_seconds",
        "Output › AI cleanup › Codex",
        "Wait for Codex",
        Home::Output,
    ),
    (
        "typing_wpm",
        "History › Dictation stats",
        "Typing speed",
        Home::History,
    ),
    (
        "chinese_script",
        "General › Transcription",
        "Chinese script",
        Home::General,
    ),
    (
        "cjk_spacing",
        "Output",
        "Space between Chinese and English",
        Home::Output,
    ),
    (
        "screenshots.scale_to_1x",
        "Labs › Screenshots › Recording",
        "Scale Retina to 1x",
        Home::Labs("screenshots"),
    ),
    (
        "screenshots.max_resolution",
        "Labs › Screenshots › Recording",
        "Max resolution",
        Home::Labs("screenshots"),
    ),
    (
        "screenshots.frame_rate",
        "Labs › Screenshots › Recording",
        "Frame rate",
        Home::Labs("screenshots"),
    ),
    (
        "screenshots.quality",
        "Labs › Screenshots › Recording",
        "Quality",
        Home::Labs("screenshots"),
    ),
    (
        "screenshots.export_size",
        "Labs › Screenshots",
        "Export size",
        Home::Labs("screenshots"),
    ),
    (
        "screenshots.record_kind",
        "Labs › Screenshots › Recording toolbar",
        "What to record",
        Home::Labs("screenshots"),
    ),
    (
        "screenshots.record_microphone",
        "Labs › Screenshots › Recording toolbar",
        "Microphone",
        Home::Labs("screenshots"),
    ),
    (
        "screenshots.record_system_audio",
        "Labs › Screenshots › Recording toolbar",
        "Record computer audio",
        Home::Labs("screenshots"),
    ),
    (
        "screenshots.record_codec",
        "Labs › Screenshots › Recording",
        "Codec",
        Home::Labs("screen-recording"),
    ),
    (
        "screenshots.record_camera",
        "Labs › Screenshots › Recording toolbar",
        "Camera",
        Home::Labs("screen-recording"),
    ),
    (
        "screenshots.record_camera_frame",
        "Labs › Screenshots › Recording toolbar",
        "Camera frame",
        Home::Labs("screen-recording"),
    ),
    (
        "screenshots.show_clicks",
        "Labs › Screenshots › Recording toolbar",
        "Show the Click highlights tile",
        Home::Labs("screen-recording"),
    ),
    (
        "screenshots.show_shortcuts",
        "Labs › Screenshots › Recording toolbar",
        "Show the Keyboard shortcuts tile",
        Home::Labs("screen-recording"),
    ),
    (
        "screenshots.record_save_file",
        "Labs › Screenshots › After capture",
        "Save file",
        Home::Labs("screen-recording"),
    ),
    (
        "screenshots.record_quick_access",
        "Labs › Screenshots › After capture",
        "Show quick-access card",
        Home::Labs("screen-recording"),
    ),
    (
        "screenshots.record_copy_file",
        "Labs › Screenshots › After capture",
        "Copy file",
        Home::Labs("screen-recording"),
    ),
    (
        "screenshots.record_open_editor",
        "Labs › Screenshots › After capture",
        "Open video editor",
        Home::Labs("screen-recording"),
    ),
    ("meetings.hotkey", "Meetings", "Shortcut", Home::Meetings),
    (
        "history_retention",
        "General › History",
        "Keep history for",
        Home::General,
    ),
    // Meetings left Labs in Hex 3.5: the Meetings pane turns it on.
    (
        "meetings.enabled",
        "Meetings",
        "Turn on Meetings",
        Home::Meetings,
    ),
    (
        "meetings.default_policy",
        "Meetings › Settings › Calls",
        "When a call starts",
        Home::Meetings,
    ),
    (
        "meetings.summaries",
        "Meetings › Settings",
        "Summaries",
        Home::Meetings,
    ),
    (
        "meetings.opencode_model",
        "Meetings › Settings",
        "OpenCode model",
        Home::Meetings,
    ),
    (
        "meetings.show_recording_indicator",
        "Meetings › Settings",
        "Show recording indicator",
        Home::Meetings,
    ),
    (
        "meetings.recording_indicator_corner",
        "Meetings › Settings",
        "Indicator corner",
        Home::Meetings,
    ),
    (
        "meetings.retention",
        "Meetings › Settings",
        "Keep meetings",
        Home::Meetings,
    ),
    (
        "meetings.audio_retention",
        "Meetings › Settings",
        "Keep audio",
        Home::Meetings,
    ),
    (
        "meetings.stop_when_call_ends",
        "Meetings › Settings › Calls",
        "Stop when the call ends",
        Home::Meetings,
    ),
    (
        "meetings.export.descriptive_filenames",
        "Meetings › Settings",
        "Descriptive meeting file names",
        Home::Meetings,
    ),
    (
        "meetings.export.notes_file",
        "Meetings › Settings",
        "Separate notes file",
        Home::Meetings,
    ),
    (
        "meetings.calendar.remind",
        "Meetings › Calendar",
        "Remind me before meetings",
        Home::Meetings,
    ),
    (
        "meetings.calendar.lead_minutes",
        "Meetings › Calendar",
        "Remind me",
        Home::Meetings,
    ),
    (
        "meetings.notes.writer",
        "Meetings › Settings › Notes",
        "Written by",
        Home::Meetings,
    ),
    (
        "meetings.notes.effort",
        "Meetings › Settings › Notes",
        "Reasoning",
        Home::Meetings,
    ),
    (
        "meetings.questions.enabled",
        "Meetings › Settings › Questions",
        "Ask about a meeting",
        Home::Meetings,
    ),
    (
        "meetings.questions.engine",
        "Meetings › Settings › Questions",
        "Questions run on",
        Home::Meetings,
    ),
    (
        "meetings.questions.effort",
        "Meetings › Settings › Questions",
        "Reasoning",
        Home::Meetings,
    ),
    (
        "experimental.hex_microphone",
        "Labs",
        "Voice Filter",
        Home::Labs("voice-filter"),
    ),
    (
        "experimental.",
        "Labs › Voice Filter",
        "Voice Filter",
        Home::Labs("voice-filter"),
    ),
    (
        "enable_on_launch",
        "General › App",
        "Start listening when VibeHex opens",
        Home::General,
    ),
    (
        "paste_with_shift",
        "General › App",
        "Terminal paste",
        Home::General,
    ),
    (
        "gnome_keyboard_shortcuts",
        "General",
        "GNOME keyboard shortcuts",
        Home::General,
    ),
    (
        "share_dictation_shortcut",
        "General",
        "Desktop shortcuts",
        Home::General,
    ),
    (
        "ui_language",
        "General › App",
        "App language",
        Home::General,
    ),
    (
        "transcription_device",
        "General › Transcription",
        "Speech engine",
        Home::General,
    ),
    (
        "indicator_position",
        "General › While dictating",
        "Recording indicator",
        Home::General,
    ),
    (
        "keyboard_model_switching.enabled",
        "Labs",
        "Switch model with keyboard language",
        Home::Labs("keyboard-model-switching"),
    ),
    ("capture.", "Capture", "Annotate", Home::Annotate),
    (
        "files.cleanup_engine",
        "Files › Settings › Cleanup",
        "Runs on",
        Home::Files,
    ),
    (
        "files.transcription",
        "Files › Settings › Transcription",
        "Speech model",
        Home::Files,
    ),
    (
        "files.use_vocabulary",
        "Files › Settings › Transcription",
        "Use vocabulary",
        Home::Files,
    ),
    (
        "files.show_timestamps",
        "Files › Settings › Transcription",
        "Show timestamps",
        Home::Files,
    ),
    (
        "files.cleanup_after",
        "Files › Settings › Cleanup",
        "Clean up after transcription",
        Home::Files,
    ),
    (
        "files.use_default_prompt",
        "Files › Settings › Cleanup",
        "Use the Default mode's prompt",
        Home::Files,
    ),
    (
        "files.cleanup_effort",
        "Files › Settings › Cleanup",
        "Reasoning",
        Home::Files,
    ),
    (
        "files.request_engine",
        "Files › Settings › Requests",
        "Runs on",
        Home::Files,
    ),
    (
        "files.request_effort",
        "Files › Settings › Requests",
        "Reasoning",
        Home::Files,
    ),
    ("files.", "Files", "Files", Home::Files),
    // VibeHex: the features that are part of the app from the start, where
    // their switches or what they add are.
    (
        "labs.cancel_any_mode",
        "General › Shortcut",
        "Cancel in any mode",
        Home::General,
    ),
    (
        "labs.vocabulary_spellings",
        "General › Spelling",
        "Misheard as for every model",
        Home::General,
    ),
    (
        "labs.vocabulary_quick_add",
        "General › Spelling",
        "Add to vocabulary from a selection",
        Home::General,
    ),
    (
        "labs.vocabulary_paste_list",
        "General › Spelling",
        "Vocabulary text view",
        Home::General,
    ),
    (
        "screen_vocabulary",
        "General › Spelling",
        "Use names on screen",
        Home::General,
    ),
    (
        "labs.screen_vocabulary_cleanup",
        "General › Spelling",
        "Also give them to AI cleanup",
        Home::General,
    ),
    (
        "learn_from_corrections",
        "General › Spelling",
        "Learn from your fixes",
        Home::General,
    ),
    (
        "labs.lower_every_app",
        "General › While dictating",
        "Lower every app",
        Home::General,
    ),
    (
        "labs.recent_dictations",
        "General › History",
        "Copy recent dictations",
        Home::General,
    ),
    (
        "labs.collapsible_sidebar",
        "General",
        "Collapsible sidebar",
        Home::General,
    ),
    (
        "labs.filler_words",
        "Output › Text",
        "Remove filler words",
        Home::Output,
    ),
    (
        "labs.output_fixes",
        "Output › Text",
        "Fix results in Output",
        Home::Output,
    ),
    (
        "labs.smart_spacing",
        "Output › Text",
        "Smart spacing",
        Home::Output,
    ),
    (
        "labs.cursor_context",
        "Output › AI cleanup",
        "Enhanced cursor context",
        Home::Output,
    ),
    (
        "labs.cleanup_progress",
        "Output › AI cleanup",
        "Cleanup progress",
        Home::Output,
    ),
    (
        "labs.ai_cleanup_server",
        "Output › AI cleanup",
        "Clean up on your own server",
        Home::Output,
    ),
    (
        "labs.playback",
        "History",
        "Listen to the recording",
        Home::History,
    ),
    (
        "labs.history_stats",
        "General › History",
        "Dictation stats",
        Home::General,
    ),
    ("labs.files", "Files", "Files", Home::Files),
    (
        "labs.meeting_pause",
        "Meetings",
        "Pause meeting recordings",
        Home::Meetings,
    ),
    (
        "labs.meeting_exclude_dictation",
        "Meetings › Settings",
        "Leave dictation out of meetings",
        Home::Meetings,
    ),
    (
        "labs.meeting_retranscribe",
        "Meetings",
        "Transcribe meetings again",
        Home::Meetings,
    ),
    (
        "meetings.speaker_names",
        "Meetings › Settings",
        "Speaker names",
        Home::Meetings,
    ),
    (
        "meetings.live_chapters",
        "Meetings › Settings",
        "Live chapters",
        Home::Meetings,
    ),
];

/// Where `key` lives and what it is called, or `None` for a key no card
/// names.
pub fn place(key: &str, settings: &AppSettings) -> Option<Place> {
    if let Some(Part::Provider { label, .. }) = parts::part(key, settings) {
        return Some(Place {
            path: "Meetings › Settings › Calls",
            name: label,
            home: Home::Meetings,
        });
    }
    if let Some(&(_, path, name, home)) = WHERE.iter().find(|(known, ..)| *known == key) {
        return Some(Place {
            path,
            name: name.to_owned(),
            home,
        });
    }
    if key.starts_with("labs.")
        && let Some(feature) = crate::labs::Feature::for_settings_key(key)
    {
        let name = feature.title();
        // Unload when idle's minutes, Caps Lock's light: a row of a lab.
        if feature.settings_key() != key {
            let what = match key {
                "labs.unload_idle_minutes" => "Minutes",
                "labs.caps_lock_light" => "Light",
                _ => name,
            };
            return Some(Place {
                path: "Labs",
                name: format!("{name} › {what}"),
                home: Home::Labs(feature.name()),
            });
        }
        return Some(Place {
            path: "Labs",
            name: name.to_owned(),
            home: Home::Labs(feature.name()),
        });
    }
    let (_, path, name, home) = WHERE
        .iter()
        .find(|(known, ..)| known.ends_with('.') && key.starts_with(known))?;
    Some(Place {
        path,
        name: (*name).to_owned(),
        home: *home,
    })
}

/// The words a card shows for values, which the pane translates (brand
/// names aside): Assistant's own, so every language has them.
#[cfg(test)]
pub fn words() -> Vec<&'static str> {
    const BRANDS: [&str; 7] = [
        "OpenCode",
        "OpenRouter",
        "OpenAI API",
        "Codex",
        "Apple Intelligence",
        "CPU",
        "GPU",
    ];
    ["On", "Off", "Not set", "Empty", "Built in"]
        .into_iter()
        .chain(LABELS.iter().map(|(_, label)| *label))
        .filter(|label| !BRANDS.contains(label))
        .collect()
}

/// Choice ids and the words the window shows for them.
const LABELS: &[(&str, &str)] = &[
    ("opencode", "OpenCode"),
    ("openrouter", "OpenRouter"),
    ("openai", "OpenAI API"),
    ("custom", "Your server"),
    ("local", "Built in"),
    ("codex", "Codex"),
    ("mac", "Apple Intelligence"),
    ("off", "Off"),
    ("ask", "Ask each time"),
    ("always_record", "Always record"),
    ("never_offer", "Don't offer"),
    ("hold", "Hold"),
    ("toggle", "Toggle"),
    ("pause_media", "Pause media"),
    ("mute", "Mute"),
    ("duck", "Lower volume"),
    ("do_nothing", "Do nothing"),
    ("hidden", "Hidden"),
    ("day", "A day"),
    ("week", "A week"),
    ("month", "A month"),
    ("forever", "Forever"),
    ("low", "Low"),
    ("medium", "Medium"),
    ("high", "High"),
    ("auto", "Auto"),
    ("cpu", "CPU"),
    ("gpu", "GPU"),
];

/// How `value` of `key` reads on a card: `On`, `OpenCode`, `Parakeet v3`,
/// `30%`.
pub fn label(key: &str, value: &Value) -> String {
    if key == super::vocab::KEY {
        return super::vocab::label(value);
    }
    if key == super::vocab_edit::KEY {
        return super::vocab_edit::entry(value).unwrap_or_default().term;
    }
    match value {
        Value::Bool(true) => "On".into(),
        Value::Bool(false) => "Off".into(),
        Value::Null if key == "meetings.notes.writer" => label(key, &Value::String(String::new())),
        Value::Null => "Not set".into(),
        Value::Number(number) if key == "recording_duck_volume" || key == "sound_effect_volume" => {
            format!("{:.0}%", number.as_f64().unwrap_or(0.0) * 100.0)
        }
        Value::Number(number) => number.to_string(),
        // Meeting notes' writer, empty: as before Codex could write them.
        Value::String(text) if text.is_empty() && key == "meetings.notes.writer" => {
            if cfg!(target_os = "macos") {
                "Apple Intelligence".into()
            } else {
                "OpenCode".into()
            }
        }
        Value::String(text) if text.is_empty() => "Empty".into(),
        // A shortcut as `hex settings` writes it: `right-option` reads
        // Right Option, `option+shift+v` Option+Shift+V.
        Value::String(text) if key.ends_with("hotkey") => shortcut(text),
        // An engine with its model, as the window names both: `Codex
        // (GPT-6 Luna)`, `Built in (Qwen3 4B)`.
        Value::String(text) if text.starts_with("codex:") => engine_with(
            "Codex",
            &crate::dictation::cleanup_server::codex::model_name(&text[6..]),
        ),
        Value::String(text) if text.starts_with("local:") => engine_with(
            "Built in",
            crate::dictation::cleanup_server::local_models::chosen(&text[6..]).name,
        ),
        Value::String(text) => {
            if let Some(name) = model_name(key, text) {
                return name.to_owned();
            }
            if let Some((_, label)) = LABELS.iter().find(|(id, _)| id == text) {
                return (*label).to_owned();
            }
            text.clone()
        }
        other => other.to_string(),
    }
}

/// `Codex (GPT-6 Luna)`; `Codex` when the model has no name of its own.
pub fn engine_with(engine: &str, model: &str) -> String {
    match model.trim() {
        "" => engine.to_owned(),
        model if model == engine => engine.to_owned(),
        model => format!("{engine} ({model})"),
    }
}

/// A value an engine key stores, compared as the engine it runs: `codex`
/// alone is Codex on AI cleanup's model, so it equals `codex:<that model>`.
fn engine_id(settings: &AppSettings, value: &Value) -> String {
    let text = value
        .as_str()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    let model = settings.dictation_processing.server.codex_model.trim();
    match text.as_str() {
        "codex" if !model.is_empty() => format!("codex:{}", model.to_ascii_lowercase()),
        "codex:" => "codex".into(),
        _ => text,
    }
}

/// Whether a key that stores an engine (`meetings.notes.writer`,
/// `files.cleanup_engine`) names one: those values compare as engines.
pub fn is_engine(key: &str) -> bool {
    key.ends_with(".writer") || key.ends_with("_engine") || key.ends_with(".engine")
}

/// Whether `one` and `other`, as `key` stores them, are the same setting:
/// equal, or the same engine written two ways (`codex` and `codex:<the
/// model AI cleanup uses>`; empty and none).
pub fn same(settings: &AppSettings, key: &str, one: &Value, other: &Value) -> bool {
    if one == other {
        return true;
    }
    is_engine(key)
        && matches!(one, Value::String(_) | Value::Null)
        && matches!(other, Value::String(_) | Value::Null)
        && engine_id(settings, one) == engine_id(settings, other)
}

fn shortcut(text: &str) -> String {
    let word = |word: &str| {
        let mut chars = word.chars();
        chars.next().map_or_else(String::new, |first| {
            first.to_uppercase().chain(chars).collect::<String>()
        })
    };
    text.split('+')
        .map(|part| part.split('-').map(word).collect::<Vec<_>>().join(" "))
        .collect::<Vec<_>>()
        .join("+")
}

/// A speech or built-in cleanup model's name, by its id.
fn model_name(key: &str, id: &str) -> Option<&'static str> {
    match key {
        "transcription.model" => crate::transcription::models::MODELS
            .iter()
            .find(|model| model.id.as_str() == id)
            .map(|model| model.name.as_ref()),
        "dictation_processing.server.local_model" => {
            crate::dictation::cleanup_server::local_models::find(id).map(|model| model.name)
        }
        _ => None,
    }
}

/// `raw`, as a model wrote it for `key`, in the form `key` stores: a
/// switch's `"on"`, a number in a string, a choice's or a model's name.
/// What isn't recognized is passed on as written, for the save to refuse.
pub fn normalize(settings: &AppSettings, key: &str, raw: &Value) -> Value {
    let found = settings::get(settings, key)
        .ok()
        .and_then(|found| found.into_iter().find(|setting| setting.key == key));
    let Some(setting) = found else {
        return match (parts::part(key, settings), raw) {
            (Some(Part::Provider { .. }), Value::String(text)) => {
                Value::String(choice(text, &["ask", "always_record", "never_offer"]))
            }
            (Some(Part::Cleanup), Value::String(text)) => match switch(text) {
                Some(on) => Value::Bool(on),
                None => raw.clone(),
            },
            _ => raw.clone(),
        };
    };
    let text = match raw {
        Value::String(text) => text.trim(),
        _ => "",
    };
    match setting.kind.as_str() {
        "bool" => switch(text).map_or_else(|| raw.clone(), Value::Bool),
        "number" | "integer" => text
            .trim_end_matches('%')
            .parse::<f64>()
            .ok()
            .map(|number| match text.ends_with('%') {
                true => number / 100.0,
                false => number,
            })
            .and_then(|number| match setting.kind.as_str() {
                "integer" if number.fract() == 0.0 && number >= 0.0 => {
                    Some(Value::from(number as u64))
                }
                "integer" => None,
                _ => serde_json::Number::from_f64(number).map(Value::Number),
            })
            .unwrap_or_else(|| raw.clone()),
        "choice" if !text.is_empty() => {
            let choices: Vec<&str> = setting.choices.iter().map(String::as_str).collect();
            Value::String(choice(text, &choices))
        }
        "text" if key == "transcription.model" && !text.is_empty() => {
            let squash = |text: &str| -> String {
                text.chars()
                    .filter(|c| c.is_alphanumeric())
                    .flat_map(char::to_lowercase)
                    .collect()
            };
            crate::transcription::models::MODELS
                .iter()
                .find(|model| model.id.as_str() == text || squash(&model.name) == squash(text))
                .map_or_else(
                    || raw.clone(),
                    |model| Value::String(model.id.as_str().into()),
                )
        }
        _ => raw.clone(),
    }
}

/// A switch as a model wrote it: `on`, `True`, `yes`, `0`.
fn switch(text: &str) -> Option<bool> {
    match text.trim().to_ascii_lowercase().as_str() {
        "on" | "true" | "yes" | "1" => Some(true),
        "off" | "false" | "no" | "0" => Some(false),
        _ => None,
    }
}

/// The choice `text` names, by id or by its label; else `text`.
fn choice(text: &str, choices: &[&str]) -> String {
    let squash = |text: &str| text.to_ascii_lowercase().replace(['-', ' '], "_");
    let wanted = squash(text);
    choices
        .iter()
        .find(|choice| squash(choice) == wanted)
        .or_else(|| {
            choices.iter().find(|choice| {
                LABELS
                    .iter()
                    .any(|(id, label)| id == *choice && squash(label) == wanted)
            })
        })
        .map_or_else(|| text.to_owned(), |choice| (*choice).to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn keys() -> Vec<String> {
        settings::list(&AppSettings::default())
            .into_iter()
            .map(|setting| setting.key)
            .collect()
    }

    /// Every entry names a key this VibeHex has, or keys under a prefix.
    #[test]
    fn every_where_entry_is_a_real_key() {
        let keys = keys();
        for (key, ..) in WHERE {
            let real = if key.ends_with('.') {
                keys.iter().any(|known| known.starts_with(key))
            } else {
                keys.iter().any(|known| known == key)
                    || [
                        parts::PROMPT,
                        parts::CLEANUP,
                        super::super::vocab::KEY,
                        super::super::vocab_edit::KEY,
                    ]
                    .contains(key)
            };
            // Annotate's keys exist only in capture builds.
            assert!(real || key.starts_with("capture."), "{key} is no setting");
        }
    }

    /// Every key a card may change has a place to name it.
    #[test]
    fn every_changeable_key_has_a_place() {
        let settings = AppSettings::default();
        let placeless: Vec<String> = keys()
            .into_iter()
            .filter(|key| !super::super::catalog::never(key))
            .filter(|key| settings::in_stable(key))
            .filter(|key| place(key, &settings).is_none())
            .collect();
        assert!(placeless.is_empty(), "no place: {placeless:?}");
    }

    #[test]
    fn a_lab_takes_its_rows_title() {
        let settings = AppSettings::default();
        let place = place("labs.yolo_mode", &settings).unwrap();
        assert_eq!((place.path, place.name.as_str()), ("Labs", "YOLO mode"));
        assert_eq!(place.home, Home::Labs("yolo-mode"));
        let zoom = super::place("meetings.providers.zoom.policy", &settings).unwrap();
        assert_eq!(
            (zoom.path, zoom.name.as_str()),
            ("Meetings › Settings › Calls", "Zoom")
        );
    }

    /// VibeHex: a feature that is part of the app is where its switch is,
    /// under its own title, and never in Labs.
    #[test]
    fn the_base_is_named_outside_labs() {
        let settings = AppSettings::default();
        for feature in crate::labs::Feature::ALL {
            if feature.vibehex_base() {
                let place = place(feature.settings_key(), &settings).unwrap();
                assert!(!place.path.starts_with("Labs"), "{}", feature.name());
                assert!(!matches!(place.home, Home::Labs(_)), "{}", feature.name());
                assert_eq!(place.name, feature.title());
            }
        }
    }

    #[test]
    fn values_read_as_the_window_writes_them() {
        assert_eq!(label("labs.smart_spacing", &json!(true)), "On");
        assert_eq!(
            label("dictation_processing.server.runs_on", &json!("opencode")),
            "OpenCode"
        );
        assert_eq!(
            label("transcription.model", &json!("gigaam_v3")),
            "GigaAM v3"
        );
        assert_eq!(label("recording_duck_volume", &json!(0.3)), "30%");
    }

    #[test]
    fn a_models_words_become_what_the_key_stores() {
        let settings = AppSettings::default();
        let normal = |key: &str, raw: Value| normalize(&settings, key, &raw);
        assert_eq!(normal("labs.smart_spacing", json!("on")), json!(true));
        assert_eq!(normal("labs.smart_spacing", json!("True")), json!(true));
        assert_eq!(normal("labs.smart_spacing", json!(false)), json!(false));
        assert_eq!(normal("recording_duck_volume", json!("0.3")), json!(0.3));
        assert_eq!(normal("recording_duck_volume", json!("30%")), json!(0.3));
        assert_eq!(
            normal("dictation_processing.server.runs_on", json!("OpenCode")),
            json!("opencode")
        );
        assert_eq!(
            normal("dictation_processing.server.runs_on", json!("Your server")),
            json!("custom")
        );
        assert_eq!(
            normal("transcription.model", json!("GigaAM v3")),
            json!("gigaam_v3")
        );
        assert_eq!(
            normal("meetings.providers.zoom.policy", json!("Always record")),
            json!("always_record")
        );
        assert_eq!(normal("labs.smart_spacing", json!("maybe")), json!("maybe"));
        assert_eq!(normal(parts::CLEANUP, json!("on")), json!(true));
    }
}
