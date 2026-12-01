//! The `hex settings` registry: one key per persisted setting, named by its
//! dotted path in `settings.json`, with the same rules and side effects the
//! window applies when you change it there.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::ControlError;
use crate::app_settings::{
    AppSettings, HotkeyBinding, HotkeyKey, HotkeySlot, MAX_EXTRA_DICTATION_SHORTCUTS,
};

mod access;
mod assistant_keys;
mod check;
#[cfg(test)]
mod choice_tests;
mod cloud_keys; // VibeHex
mod codex_keys;
mod files_keys;
mod hotkeys;
mod meeting_notes_keys;
mod registry;
mod requires;
mod sidebar_keys;
mod tones;
mod vibehex_keys;

pub use check::{bounds, check, check_one, diff, kinds, values};
use hotkeys::check_shortcut;
pub use hotkeys::{format_hotkey, parse_hotkey};
use registry::{CAPTURE_KEYS, KEYS, Key, Kind, RETIRED, key, optional};
#[cfg(test)]
pub use requires::companions;
pub use requires::{missing, requires};

/// One setting as `hex settings get` reports it.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct SettingValue {
    pub key: String,
    pub value: Value,
    /// bool, number, integer, text, choice, shortcut, path, or json.
    pub kind: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<String>,
    pub writable: bool,
    pub about: String,
    /// False where this OS or build lacks what the setting needs:
    /// it is kept, but does nothing here and `set` refuses it.
    #[serde(default = "available")]
    pub available: bool,
}

fn available() -> bool {
    true
}

/// Why `hex settings set` refuses `name` on this OS, if it does.
pub fn unavailable(name: &str) -> Option<ControlError> {
    unavailable_under(name, crate::policy::Policy::current())
}

/// VibeHex: why Assistant's cards may not change `name`: as [`unavailable`],
/// except that the speech model and its language, read only for `hex
/// settings set`, change through [`apply_all`]'s model path, as `hex
/// settings apply` changes them.
pub fn unavailable_to_cards(name: &str) -> Option<ControlError> {
    let policy = crate::policy::Policy::current();
    if check::MODEL_KEYS.contains(&name) {
        return policy.setting_lock(name).map(|lock| managed(name, lock));
    }
    unavailable_under(name, policy)
}

fn unavailable_under(name: &str, policy: crate::policy::Policy) -> Option<ControlError> {
    let environment = access::Environment {
        policy,
        ..access::Environment::current()
    };
    keys()
        .find(|key| key.key == name)
        .and_then(|key| access::check_write(key, &environment).err())
}

fn managed(name: &str, lock: crate::policy::Lock) -> ControlError {
    ControlError::new(
        "managed",
        format!("`{name}` can't be changed: {}", lock.refusal()),
    )
}

/// Every key, in registry order.
fn keys() -> impl Iterator<Item = &'static Key> {
    KEYS.iter()
        .chain(CAPTURE_KEYS)
        .chain(vibehex_keys::VIBEHEX_KEYS)
        .chain(codex_keys::CODEX_KEYS)
        .chain(cloud_keys::CLOUD_KEYS)
        .chain(meeting_notes_keys::MEETING_NOTES_KEYS)
        .chain(files_keys::FILES_KEYS)
        .chain(assistant_keys::ASSISTANT_KEYS)
        .chain(sidebar_keys::SIDEBAR_KEYS)
}

/// Settings `hex settings` never shows: Hex's own bookkeeping.
#[cfg(test)]
const INTERNAL: &[&str] = &["migrations", "mouse_shortcut_notice", "labs.groups"];

/// Settings another `hex` command edits instead (`hex vocabulary`).
#[cfg(test)]
const OWN_COMMAND: &[&str] = &["vocabulary"];

/// What the OS knows about shortcuts: how a key name resolves on the
/// active layout, and the rules recording one in Settings applies.
pub struct ShortcutRules {
    pub key_named: fn(&str) -> Result<HotkeyKey, String>,
    pub rule: fn(HotkeySlot, &HotkeyBinding) -> Result<(), String>,
}

/// Something the host does beyond saving `settings.json`.
#[derive(Clone, Debug, PartialEq)]
pub enum Effect {
    DockIcon,
    /// Check the newly chosen channel now rather than within the hour.
    CheckForUpdates,
}

/// A validated change, ready to save.
#[derive(Debug)]
pub struct Change {
    pub settings: AppSettings,
    pub effects: Vec<Effect>,
    pub message: String,
}

impl Change {
    pub fn changed(&self, before: &AppSettings) -> bool {
        self.settings != *before
    }
}

/// Deprecated: recognition hints merged into the vocabulary. `get` reads
/// the vocabulary's terms, comma-separated, and `set` adds names to it;
/// `list` leaves it out.
const RECOGNITION_HINTS: &str = "transcription.recognition_hints";

fn recognition_hints(settings: &AppSettings) -> SettingValue {
    SettingValue {
        key: RECOGNITION_HINTS.into(),
        value: Value::String(
            settings
                .vocabulary
                .iter()
                .map(|entry| entry.term.as_str())
                .collect::<Vec<_>>()
                .join(", "),
        ),
        kind: Kind::Text.name().into(),
        choices: Vec::new(),
        writable: true,
        about: "Deprecated: the vocabulary's terms; setting it adds names to the vocabulary                 (use `hex vocabulary`)"
            .into(),
        available: true,
    }
}

/// Labs › Clean up on your own server's API keys. They live in the OS
/// credential store, never in settings.json: `set` saves one (`none`
/// removes it) and `get` says only whether one is saved.
const API_KEYS: [(&str, crate::dictation::cleanup_server::Provider); 3] = [
    (
        "dictation_processing.server.openrouter_api_key",
        crate::dictation::cleanup_server::Provider::OpenRouter,
    ),
    (
        "dictation_processing.server.custom_api_key",
        crate::dictation::cleanup_server::Provider::Custom,
    ),
    // VibeHex: the cloud speech model's, which AI cleanup on OpenAI shares.
    (
        "openai_api_key",
        crate::dictation::cleanup_server::Provider::OpenAi,
    ),
];

fn api_key_value(name: &str, provider: crate::dictation::cleanup_server::Provider) -> SettingValue {
    let saved = crate::dictation::cleanup_server::keys::has(provider);
    SettingValue {
        key: name.into(),
        value: Value::String(if saved { "set" } else { "unset" }.into()),
        kind: Kind::Text.name().into(),
        choices: Vec::new(),
        writable: true,
        about: match provider {
            crate::dictation::cleanup_server::Provider::OpenAi => {
                "OpenAI API key for the cloud speech model and AI cleanup on OpenAI, kept in the \
                 keychain; shows only set or unset"
            }
            _ => {
                "API key for dictation cleanup, kept in the keychain (Credential Manager on \
                 Windows, an owner-only file on Linux); shows only set or unset"
            }
        }
        .into(),
        available: true,
    }
}

/// Saves or removes an API key (`hex settings set`), or `None` when `name`
/// isn't one. The reply never repeats the key.
pub fn set_api_key(name: &str, raw: &str) -> Option<Result<super::ControlReply, ControlError>> {
    let &(_, provider) = API_KEYS.iter().find(|(key, _)| *key == name)?;
    let raw = raw.trim();
    let clear = raw.is_empty() || raw.eq_ignore_ascii_case("none");
    let label = match provider {
        crate::dictation::cleanup_server::Provider::OpenRouter => "OpenRouter",
        crate::dictation::cleanup_server::Provider::Custom => "your server's",
        crate::dictation::cleanup_server::Provider::Local => "the built-in model's",
        crate::dictation::cleanup_server::Provider::Codex => "Codex's",
        crate::dictation::cleanup_server::Provider::OpenAi => "OpenAI",
    };
    Some(
        crate::dictation::cleanup_server::keys::set(provider, if clear { "" } else { raw })
            .map(|()| {
                super::ControlReply::done(if clear {
                    format!("Removed {label} API key")
                } else {
                    format!("Saved {label} API key")
                })
            })
            .map_err(|error| ControlError::new("internal", error)),
    )
}

/// Every setting, in registry order.
pub fn list(settings: &AppSettings) -> Vec<SettingValue> {
    let json = serde_json::to_value(settings).unwrap_or(Value::Null);
    keys()
        .map(|key| value_of(key, &json))
        .chain(
            API_KEYS
                .iter()
                .map(|&(name, provider)| api_key_value(name, provider)),
        )
        .collect()
}

/// One setting, or every setting under a prefix such as `meetings`.
pub fn get(settings: &AppSettings, name: &str) -> Result<Vec<SettingValue>, ControlError> {
    if name == RECOGNITION_HINTS {
        return Ok(vec![recognition_hints(settings)]);
    }
    let json = serde_json::to_value(settings).unwrap_or(Value::Null);
    let prefix = format!("{name}.");
    let found: Vec<_> = keys()
        .filter(|key| key.key == name || key.key.starts_with(&prefix))
        .map(|key| value_of(key, &json))
        .chain(
            API_KEYS
                .iter()
                .filter(|(key, _)| *key == name || key.starts_with(&prefix))
                .map(|&(key, provider)| api_key_value(key, provider)),
        )
        .collect();
    if found.is_empty() {
        return Err(unknown(name));
    }
    Ok(found)
}

fn unknown(name: &str) -> ControlError {
    if name == "labs.settings_search" {
        return ControlError::new(
            "unknown-setting",
            "Settings search no longer needs a lab. Use Cmd+K (Ctrl+K off macOS) in the Hex window.",
        );
    }
    if let Some((_, replacement)) = RETIRED.iter().find(|(retired, _)| *retired == name) {
        return ControlError::new(
            "unknown-setting",
            format!("`{name}` was replaced: use `hex settings set {replacement}`"),
        );
    }
    let near = keys()
        .map(|key| key.key)
        .find(|key| {
            key.ends_with(name)
                || name.ends_with(key)
                || key.replace('_', "") == name.replace(['_', '-'], "")
        })
        .map(|key| format!(" Did you mean `{key}`?"))
        .unwrap_or_default();
    ControlError::new(
        "unknown-setting",
        format!("unknown setting `{name}`.{near} Run `hex settings list` for every key."),
    )
}

fn value_of(key: &Key, json: &Value) -> SettingValue {
    describe(key, json, &access::Environment::current())
}

fn describe(key: &Key, json: &Value, environment: &access::Environment<'_>) -> SettingValue {
    let access = access::setting_access(key, environment);
    let raw = json
        .pointer(&pointer(key.key))
        .cloned()
        .unwrap_or(Value::Null);
    let value = match key.kind {
        Kind::Shortcut(_) => match serde_json::from_value::<Option<HotkeyBinding>>(raw) {
            Ok(Some(binding)) => Value::String(format_hotkey(&binding)),
            _ => Value::Null,
        },
        Kind::NumberChoice(_) => Value::String(raw.to_string()),
        _ => raw,
    };
    SettingValue {
        key: key.key.into(),
        value,
        kind: key.kind.name().into(),
        choices: match key.kind {
            Kind::Choice(choices) | Kind::NumberChoice(choices) => {
                choices.iter().map(|&choice| choice.into()).collect()
            }
            _ => Vec::new(),
        },
        writable: access.writable,
        about: key.about.into(),
        available: access.supported,
    }
}

fn pointer(key: &str) -> String {
    format!("/{}", key.replace('.', "/"))
}

/// Validates `raw` for `name` against `settings` and returns the settings
/// to save, applying the rules the window applies for the same change.
pub fn apply(
    settings: &AppSettings,
    name: &str,
    raw: &str,
    shortcuts: &ShortcutRules,
) -> Result<Change, ControlError> {
    if name == RECOGNITION_HINTS {
        let mut candidate = settings.clone();
        crate::dictation::vocabulary::fold_hints(&mut candidate.vocabulary, raw);
        return Ok(Change {
            settings: candidate,
            effects: Vec::new(),
            message: "Added the names to the vocabulary (transcription.recognition_hints is \
                      deprecated; use `hex vocabulary`)"
                .into(),
        });
    }
    let key = keys()
        .find(|key| key.key == name)
        .ok_or_else(|| unknown(name))?;
    if let Some(why) = key.read_only {
        return Err(ControlError::new(
            "read-only",
            format!("`{name}` can't be set here: {why}"),
        ));
    }
    let value = parse(key, raw, shortcuts)?;
    if let Some(patch) = tones::TonePatch::single(name, &value) {
        let mut candidate = settings.clone();
        patch.resolve(settings)?.apply(&mut candidate);
        return Ok(Change {
            settings: candidate,
            effects: Vec::new(),
            message: format!("Set {name}"),
        });
    }
    let mut json = serde_json::to_value(settings)
        .map_err(|error| ControlError::new("internal", error.to_string()))?;
    // An unset optional setting is left out of the file, so give it a slot.
    let path = pointer(key.key);
    if json.pointer(&path).is_none()
        && let Some((parent, leaf)) = path.rsplit_once('/')
        && let Some(Value::Object(object)) = json.pointer_mut(parent)
    {
        object.insert(leaf.to_owned(), Value::Null);
    }
    let slot = json
        .pointer_mut(&path)
        .ok_or_else(|| ControlError::new("internal", format!("`{name}` is missing")))?;
    *slot = value;
    let mut candidate: AppSettings =
        serde_json::from_value(json).map_err(|error| invalid(name, &format!("{error}")))?;
    let mut effects = Vec::new();
    let message = format!("Set {name}");
    match key.key {
        "meetings.summaries"
            if candidate.meetings.summaries == crate::app_settings::MeetingSummaries::OpenCode
                && crate::policy::Policy::current()
                    .locks(crate::policy::Lock::OpenCodeProcessing) =>
        {
            return Err(managed(name, crate::policy::Lock::OpenCodeProcessing));
        }
        "double_tap_lock" if !candidate.double_tap_lock => candidate.double_tap_only = false,
        "double_tap_only" if candidate.double_tap_only => {
            if !candidate.double_tap_lock
                || (candidate.dictation_hotkey.key.is_none()
                    && !candidate.double_tap_modifiers_allowed())
            {
                let modifier_only = if cfg!(target_os = "macos") {
                    ", or with Labs › Double-tap Option, Command, or Globe on, a shortcut without a key"
                } else {
                    ""
                };
                return Err(invalid(
                    name,
                    &format!(
                        "a double-tap-only start needs double_tap_lock on and a dictation \
                         shortcut with a key, such as option+space{modifier_only}"
                    ),
                ));
            }
        }
        _ if matches!(key.kind, Kind::Shortcut(_)) => {
            let Kind::Shortcut(slot) = key.kind else {
                unreachable!("shortcut keys have the shortcut kind");
            };
            if let Some(binding) = slot.get(&candidate) {
                check_shortcut(settings, &candidate, name, slot, binding, shortcuts)?;
            }
            if candidate.dictation_hotkey.key.is_none() && !candidate.double_tap_modifiers_allowed()
            {
                candidate.double_tap_only = false;
            }
        }
        "extra_dictation_hotkeys" => {
            if candidate.extra_dictation_hotkeys.len() > MAX_EXTRA_DICTATION_SHORTCUTS {
                return Err(invalid(
                    name,
                    &format!("at most {MAX_EXTRA_DICTATION_SHORTCUTS} extra dictation shortcuts"),
                ));
            }
            for (index, row) in candidate.extra_dictation_hotkeys.iter().enumerate() {
                if let Some(binding) = &row.binding {
                    check_shortcut(
                        &candidate,
                        &candidate,
                        name,
                        HotkeySlot::ExtraDictation(index),
                        binding,
                        shortcuts,
                    )?;
                }
            }
            // A row can't be double-tap only without a key, or with Labs ›
            // Double-tap Option, Command, or Globe, without a key but modifiers.
            let modifiers_allowed = candidate.double_tap_modifiers_allowed();
            for row in &mut candidate.extra_dictation_hotkeys {
                row.mode = row
                    .mode
                    .for_binding(row.binding.as_ref(), modifiers_allowed);
            }
        }
        "keyboard_model_switching.mappings" => {
            for choice in candidate.keyboard_model_switching.mappings.values() {
                choice
                    .validate()
                    .map_err(|error| invalid(name, &error.to_string()))?;
            }
        }
        "model_switch_other" => {
            if let Some(choice) = &candidate.model_switch_other {
                choice
                    .validate()
                    .map_err(|error| invalid(name, &error.to_string()))?;
            }
        }
        "dictation_processing.default_mode" => {
            candidate.dictation_processing.default_mode.name = "Global".into();
            validate_mode_speech(name, &candidate.dictation_processing.default_mode)?;
        }
        "dictation_processing.server.url" => {
            let url = candidate.dictation_processing.server.url.trim().to_owned();
            if !url.is_empty()
                && !url::Url::parse(&url).is_ok_and(|url| matches!(url.scheme(), "http" | "https"))
            {
                return Err(invalid(name, "the URL must start with http:// or https://"));
            }
            candidate.dictation_processing.server.url = url;
        }
        "dictation_processing.server.local_model" => {
            let id = candidate.dictation_processing.server.local_model.trim();
            if !id.is_empty() && crate::dictation::cleanup_server::local_models::find(id).is_none()
            {
                let known: Vec<_> = crate::dictation::cleanup_server::local_models::MODELS
                    .iter()
                    .map(|model| model.id)
                    .collect();
                return Err(invalid(name, &format!("Hex offers {}", known.join(", "))));
            }
            candidate.dictation_processing.server.local_model = id.to_owned();
        }
        "dictation_processing.modes" => {
            let mut names = std::collections::HashSet::new();
            for mode in &candidate.dictation_processing.modes {
                let mode_name = mode.name.trim();
                if mode_name.is_empty() || !names.insert(mode_name.to_lowercase()) {
                    return Err(invalid(name, "every mode needs a unique, non-empty name"));
                }
                validate_mode_speech(name, mode)?;
            }
        }
        #[cfg(hex_capture)]
        "capture.enabled"
            if candidate.capture.enabled
                && candidate.hotkey_in_use(HotkeySlot::Capture, &candidate.capture.hotkey) =>
        {
            return Err(ControlError::new(
                "shortcut-in-use",
                "The capture shortcut is already in use; set capture.hotkey to another \
                 shortcut first",
            ));
        }
        "labs.screenshots"
            if candidate.labs.screenshots
                && candidate
                    .hotkey_in_use(HotkeySlot::Screenshot, &candidate.screenshots.hotkey) =>
        {
            return Err(ControlError::new(
                "shortcut-in-use",
                "The screenshot shortcut is already in use; set screenshots.hotkey to another \
                 shortcut first",
            ));
        }
        // VibeHex: the Russian vibe coding preset writes into the settings
        // once, on the edge.
        "labs.russian_vibe_coding"
            if candidate.labs.russian_vibe_coding != settings.labs.russian_vibe_coding =>
        {
            let on = candidate.labs.russian_vibe_coding;
            crate::dictation::presets::russian_vibe_coding(&mut candidate, on);
        }
        "labs.parakeet_ultra" if !candidate.labs.parakeet_ultra => {
            if let Some(why) = crate::labs::Feature::ParakeetUltra.off_refusal(settings) {
                return Err(invalid(name, why));
            }
        }
        "show_dock_icon" => effects.push(Effect::DockIcon),
        "updates.channel" => effects.push(Effect::CheckForUpdates),
        _ => {}
    }
    if let Some(feature) = crate::labs::Feature::for_settings_key(key.key)
        && feature.settings_key() == key.key
    {
        feature.apply_side_effects(&mut candidate);
    }
    Ok(Change {
        settings: candidate,
        effects,
        message,
    })
}

/// Validates every `key: value` in `values` against `settings` and returns
/// the settings to save, all or none (`hex settings apply`, the Home Manager
/// module). Values are JSON: booleans, numbers, `null` for `none`, objects
/// and arrays for json settings, text for the rest. `transcription.model`
/// and `transcription.language` select a model, as `hex model use` would,
/// without needing it installed. Keys that depend on each other (a
/// double-tap-only start and its shortcut) apply in any order.
pub fn apply_all(
    settings: &AppSettings,
    values: &serde_json::Map<String, Value>,
    shortcuts: &ShortcutRules,
) -> Result<Change, ControlError> {
    let mut candidate = settings.clone();
    tones::TonePatch::parse(values, shortcuts)?
        .resolve(settings)?
        .apply(&mut candidate);
    let model = values.get("transcription.model");
    let language = values.get("transcription.language");
    if model.is_some() || language.is_some() {
        let text = |name: &str, value: Option<&Value>| match value {
            None => Ok(None),
            Some(Value::String(text)) => Ok(Some(text.clone())),
            Some(_) => Err(invalid(name, "expected text")),
        };
        let model = text("transcription.model", model)?
            .unwrap_or_else(|| candidate.transcription.model.as_str().to_owned());
        let language = text("transcription.language", language)?;
        candidate.transcription = super::model_selection(&candidate, &model, language.as_deref())?;
    }
    let mut pending = Vec::new();
    for (name, value) in values {
        if matches!(
            name.as_str(),
            "transcription.model"
                | "transcription.language"
                | "sound_effects"
                | "sound_effect_volume"
        ) {
            continue;
        }
        if let Some(error) = unavailable(name) {
            return Err(error);
        }
        if name == RECOGNITION_HINTS {
            let Value::String(text) = value else {
                return Err(invalid(name, "expected text"));
            };
            pending.push((name.as_str(), text.clone()));
            continue;
        }
        let key = keys()
            .find(|key| key.key == name)
            .ok_or_else(|| unknown(name))?;
        let raw = match (key.kind, value) {
            (Kind::Json, value) => value.to_string(),
            (_, Value::String(text)) => text.clone(),
            (_, Value::Null) => "none".into(),
            (_, value) => value.to_string(),
        };
        pending.push((name.as_str(), raw));
    }
    let mut effects = Vec::new();
    while !pending.is_empty() {
        let tried = pending.len();
        let mut failed = Vec::new();
        let mut first_error = None;
        for (name, raw) in pending.drain(..) {
            match apply(&candidate, name, &raw, shortcuts) {
                Ok(change) => {
                    candidate = change.settings;
                    effects.extend(change.effects);
                }
                Err(error) => {
                    first_error.get_or_insert(error);
                    failed.push((name, raw));
                }
            }
        }
        if let Some(error) = first_error
            && failed.len() == tried
        {
            return Err(error);
        }
        pending = failed;
    }
    Ok(Change {
        settings: candidate,
        effects,
        message: format!("Applied {} settings", values.len()),
    })
}

fn invalid(name: &str, why: &str) -> ControlError {
    ControlError::new(
        "invalid-value",
        format!("invalid value for `{name}`: {why}"),
    )
}

/// A mode's speech choice must name a model and a language it supports.
fn validate_mode_speech(
    name: &str,
    mode: &crate::app_settings::DictationMode,
) -> Result<(), ControlError> {
    if let Some(choice) = &mode.speech {
        choice
            .validate()
            .map_err(|error| invalid(name, &error.to_string()))?;
    }
    Ok(())
}

fn parse(key: &Key, raw: &str, shortcuts: &ShortcutRules) -> Result<Value, ControlError> {
    let name = key.key;
    let trimmed = raw.trim();
    if key.optional && matches!(trimmed.to_ascii_lowercase().as_str(), "none" | "null" | "") {
        return Ok(Value::Null);
    }
    if name == "microphone" && trimmed.eq_ignore_ascii_case("system-default") {
        return Ok(Value::Null);
    }
    match key.kind {
        Kind::Bool => match trimmed.to_ascii_lowercase().as_str() {
            "on" | "true" | "yes" | "1" => Ok(Value::Bool(true)),
            "off" | "false" | "no" | "0" => Ok(Value::Bool(false)),
            _ => Err(invalid(name, "expected on or off")),
        },
        Kind::Number { min, max } => trimmed
            .parse::<f64>()
            .ok()
            .filter(|value| value.is_finite() && (min..=max).contains(value))
            .and_then(serde_json::Number::from_f64)
            .map(Value::Number)
            .ok_or_else(|| invalid(name, &format!("expected a number from {min} to {max}"))),
        Kind::Integer { min, max } => trimmed
            .parse::<u64>()
            .ok()
            .filter(|value| (min..=max).contains(value))
            .map(Value::from)
            .ok_or_else(|| {
                invalid(
                    name,
                    &format!("expected a whole number from {min} to {max}"),
                )
            }),
        Kind::Choice(choices) | Kind::NumberChoice(choices) => {
            let normalized = trimmed.to_ascii_lowercase().replace('-', "_");
            let choice = choices
                .iter()
                .find(|choice| choice.to_ascii_lowercase().replace('-', "_") == normalized)
                .ok_or_else(|| invalid(name, &format!("expected one of {}", choices.join(", "))))?;
            Ok(match key.kind {
                Kind::NumberChoice(_) => {
                    Value::from(choice.parse::<u32>().expect("number choices are numbers"))
                }
                _ => Value::String((*choice).into()),
            })
        }
        Kind::Text => Ok(Value::String(raw.into())),
        Kind::Path => {
            let path = match trimmed.strip_prefix("~/") {
                Some(rest) => crate::app_paths::home_dir()
                    .ok_or_else(|| invalid(name, "no home folder to expand ~ in"))?
                    .join(rest),
                None => std::path::PathBuf::from(trimmed),
            };
            if !path.is_absolute() {
                return Err(invalid(name, "expected an absolute path"));
            }
            Ok(Value::String(path.to_string_lossy().into_owned()))
        }
        Kind::Json => serde_json::from_str(raw).map_err(|error| invalid(name, &error.to_string())),
        Kind::Shortcut(_) => {
            let binding =
                parse_hotkey(trimmed, shortcuts.key_named).map_err(|why| invalid(name, &why))?;
            serde_json::to_value(binding)
                .map_err(|error| ControlError::new("internal", error.to_string()))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_settings::ModifierSide;

    use super::registry::NEEDS;

    /// Keys VibeHex's released notes name that later builds retired.
    const RETIRED_IN_NOTES: &[&str] = &["labs.yolo_mode_seconds"];

    /// Assistant proposes changes by the keys docs/guide and VibeHex's
    /// release notes (docs/releases) name, so every key in their front
    /// matter is one `hex settings` knows.
    #[test]
    fn every_key_the_guide_names_is_a_setting() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs");
        let known: Vec<&str> = keys()
            .map(|key| key.key)
            .chain(OWN_COMMAND.iter().copied())
            .collect();
        let mut unknown = Vec::new();
        for folder in ["guide/labs", "guide/topics", "releases"] {
            for entry in std::fs::read_dir(root.join(folder)).unwrap() {
                let path = entry.unwrap().path();
                let name = path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .unwrap_or("");
                if folder == "releases" && !(name == "next.md" || name.contains("-vibe.")) {
                    continue;
                }
                let text = std::fs::read_to_string(&path).unwrap();
                let named = text
                    .lines()
                    .take_while(|line| !line.starts_with("# "))
                    .flat_map(|line| {
                        let list = line
                            .strip_prefix("key:")
                            .or_else(|| line.strip_prefix("keys:"))
                            .unwrap_or("");
                        list.trim_matches(|c: char| c.is_whitespace() || c == '[' || c == ']')
                            .split(',')
                            .map(str::trim)
                            .filter(|key| !key.is_empty())
                            .map(str::to_owned)
                            .collect::<Vec<_>>()
                    });
                for key in named {
                    // A released note may name a key retired since (YOLO
                    // mode's seconds, gone in Hex 3.5); the guide may not.
                    let retired = folder == "releases"
                        && name != "next.md"
                        && RETIRED_IN_NOTES.contains(&key.as_str());
                    if !known.contains(&key.as_str()) && !retired {
                        unknown.push(format!("{}: {key}", path.display()));
                    }
                }
            }
        }
        assert!(
            unknown.is_empty(),
            "not `hex settings` keys:\n{}",
            unknown.join("\n")
        );
    }

    #[test]
    fn a_managed_setting_is_refused() {
        use crate::policy::{Lock, Policy};
        let policy = Policy::default()
            .with(Lock::Meetings)
            .with(Lock::Annotate)
            .with(Lock::OpenCodeProcessing);
        for name in ["meetings.enabled", "capture.enabled"] {
            let error = unavailable_under(name, policy).expect(name);
            assert_eq!(error.code, "managed");
            assert!(error.message.contains("managed by your organization"));
        }
        assert!(unavailable_under("sound_effects", policy).is_none());
        assert!(unavailable_under("labs.live_text", policy).is_none());
        let labs = Policy::default().with(Lock::Labs);
        assert_eq!(
            unavailable_under("labs.live_text", labs).map(|error| error.code),
            Some("managed")
        );
        assert!(unavailable_under("labs.live_text", Policy::default()).is_none());
    }

    /// VibeHex: Screen vocabulary's terms for AI cleanup read and write as
    /// their own key, off by default, and need the lab.
    #[test]
    fn screen_vocabulary_cleanup_reads_and_writes() {
        use serde_json::json;
        let key = "labs.screen_vocabulary_cleanup";
        let read = |settings: &AppSettings| get(settings, key).unwrap()[0].value.clone();
        assert_eq!(read(&AppSettings::default()), json!(false));
        let on = apply(&AppSettings::default(), key, "on", &rules()).unwrap();
        assert!(on.settings.labs.screen_vocabulary_cleanup);
        assert_eq!(read(&on.settings), json!(true));
        let off = apply(&on.settings, key, "off", &rules()).unwrap();
        assert!(!off.settings.labs.screen_vocabulary_cleanup);
        assert_eq!(
            requires(key, &json!(true)),
            [("labs.screen_vocabulary", json!(true))]
        );
        assert!(requires(key, &json!(false)).is_empty());
        let refused = unavailable_under(key, crate::policy::Policy::default());
        assert_eq!(
            refused.map(|error| error.code),
            (!cfg!(target_os = "macos")).then_some("unsupported")
        );
    }

    /// VibeHex: Rewrite reads nearby text's cloud switch was removed before
    /// any release (the lab works with any cleanup engine), so `hex
    /// settings` doesn't know it.
    #[test]
    fn the_nearby_texts_removed_cloud_switch_is_no_key() {
        let key = "labs.cursor_context_cloud";
        assert!(get(&AppSettings::default(), key).is_err());
        assert!(apply(&AppSettings::default(), key, "on", &rules()).is_err());
    }

    #[test]
    fn a_labs_switch_for_another_os_is_refused() {
        let refused = unavailable_under("labs.notch_indicator", crate::policy::Policy::default())
            .map(|error| error.code);
        if cfg!(target_os = "macos") {
            assert_eq!(refused, None);
        } else {
            assert_eq!(refused, Some("unsupported"));
        }
        // Stop every call recording ships on all three OSes.
        assert!(
            unavailable_under(
                "labs.stop_any_call_recording",
                crate::policy::Policy::default()
            )
            .is_none(),
            "the lab is refused on this OS"
        );
    }

    /// A saved record shortcut and Annotate's shortcut can't share a chord
    /// with either off. The reported sequence: Annotate off with the Lab on
    /// and a record shortcut saved. Setting Annotate's shortcut to the
    /// record chord is refused, and so is setting the record shortcut to
    /// Annotate's chord. The old code allowed both, and Annotate then won
    /// the key at runtime, recording the whole screen.
    #[cfg(target_os = "macos")]
    #[test]
    fn the_screenshot_lab_and_annotate_never_share_a_shortcut() {
        let chord = |code: u16, label: &str, modifiers: crate::app_settings::HotkeyModifiers| {
            HotkeyBinding {
                modifiers,
                key: Some(HotkeyKey {
                    code,
                    label: label.into(),
                }),
            }
        };
        let mut settings = AppSettings {
            capture: crate::app_settings::CaptureSettings {
                enabled: false,
                ..Default::default()
            },
            ..AppSettings::default()
        };
        settings.labs.screenshots = true;
        settings.capture.hotkey = chord(
            u16::from(b's'),
            "S",
            crate::app_settings::HotkeyModifiers {
                option: Some(ModifierSide::Either),
                shift: Some(ModifierSide::Either),
                ..Default::default()
            },
        );
        let record = chord(
            u16::from(b'r'),
            "R",
            crate::app_settings::HotkeyModifiers {
                command: Some(ModifierSide::Either),
                shift: Some(ModifierSide::Either),
                ..Default::default()
            },
        );
        settings.screenshots.record_hotkey = Some(record.clone());

        let error = apply(
            &settings,
            "capture.hotkey",
            &format_hotkey(&record),
            &rules(),
        )
        .unwrap_err();
        assert_eq!(error.code, "shortcut-in-use");

        let annotate = settings.capture.hotkey.clone();
        let error = apply(
            &settings,
            "screenshots.record_hotkey",
            &format_hotkey(&annotate),
            &rules(),
        )
        .unwrap_err();
        assert_eq!(error.code, "shortcut-in-use");
    }

    fn rules() -> ShortcutRules {
        ShortcutRules {
            key_named: |name| match name.to_ascii_lowercase().as_str() {
                "space" => Ok(HotkeyKey {
                    code: 49,
                    label: "Space".into(),
                }),
                "f5" => Ok(HotkeyKey {
                    code: 96,
                    label: "F5".into(),
                }),
                "left" => Ok(HotkeyKey {
                    code: 123,
                    label: "Left".into(),
                }),
                "microphone" => Ok(HotkeyKey {
                    code: 176,
                    label: "Mic".into(),
                }),
                "menu" => Ok(HotkeyKey {
                    code: 0,
                    label: "Menu".into(),
                }),
                name if name.chars().count() == 1 => Ok(HotkeyKey {
                    code: u16::from(name.as_bytes()[0]),
                    label: name.to_uppercase(),
                }),
                _ => Err("Unsupported key".into()),
            },
            rule: |_, _| Ok(()),
        }
    }

    fn leaves(value: &Value, path: String, out: &mut Vec<String>) {
        match value {
            Value::Object(map) if !map.is_empty() => {
                for (name, value) in map {
                    let path = if path.is_empty() {
                        name.clone()
                    } else {
                        format!("{path}.{name}")
                    };
                    leaves(value, path, out);
                }
            }
            _ => out.push(path),
        }
    }

    /// Fails when a persisted setting has no `hex settings` key: add one to
    /// `KEYS` (or to `INTERNAL` if it is Hex's own bookkeeping, or to
    /// `OWN_COMMAND` if another `hex` command edits it).
    #[test]
    fn every_persisted_setting_has_a_cli_key() {
        // Lists left empty and unchosen options are left out of the file;
        // fill them so they count.
        let settings = AppSettings {
            vocabulary: vec![crate::dictation::vocabulary::VocabularyEntry {
                term: "Rune".into(),
                sounds_like: vec!["roon".into()],
            }],
            meetings: crate::app_settings::MeetingSettings {
                retention: Some(crate::app_settings::MeetingRetention::Day),
                audio_retention: Some(crate::app_settings::MeetingRetention::Day),
                opencode_model: Some("anthropic/claude-haiku".into()),
                recording_indicator_display: Some(r"\\.\DISPLAY2".into()),
                notes: crate::app_settings::notes_settings::MeetingNotesSettings {
                    writer: Some("codex:gpt-6.1-sol".into()),
                    effort: "medium".into(),
                    prompts: [("ru".to_string(), "Только задачи.".to_string())].into(),
                },
                questions: crate::app_settings::notes_settings::MeetingQuestionsSettings {
                    enabled: true,
                    engine: Some("codex:gpt-6.1-sol".into()),
                    effort: "medium".into(),
                },
                ..Default::default()
            },
            files: crate::app_settings::FilesSettings {
                transcription: Some(Default::default()),
                language: Some("ru".into()),
                cleanup_engine: Some("opencode".into()),
                cleanup_effort: "low".into(),
                request_engine: Some("openrouter".into()),
                request_effort: "high".into(),
                last_folder: Some("/tmp".into()),
                ..Default::default()
            },
            whats_new: crate::app_settings::WhatsNewSettings {
                seen: Some("3.4.0-vibe.8".into()),
            },
            assistant: crate::app_settings::AssistantSettings {
                engine: Some("codex".into()),
                effort: "high".into(),
                agent: "codex".into(),
                read_recordings: Some(true),
                ..Default::default()
            },
            ..Default::default()
        };
        let json = serde_json::to_value(settings).unwrap();
        let mut paths = Vec::new();
        leaves(&json, String::new(), &mut paths);
        for path in &paths {
            let covered = keys()
                .map(|key| key.key)
                .chain(INTERNAL.iter().copied())
                .chain(OWN_COMMAND.iter().copied())
                .any(|key| path == key || path.starts_with(&format!("{key}.")));
            assert!(
                covered,
                "settings.json has `{path}`, which `hex settings` can't name"
            );
        }
        for key in keys() {
            assert!(
                json.pointer(&pointer(key.key)).is_some(),
                "`{}` names no setting",
                key.key
            );
        }
        let mut names: Vec<_> = keys().map(|key| key.key).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), keys().count(), "a key is listed twice");
    }

    /// Fails when a Labs feature's `settings_key()` is missing from `keys()`,
    /// is not a boolean key, or points to a different `AppSettings` field than
    /// `Feature::on` / `Feature::set`.
    #[test]
    fn every_labs_feature_has_a_matching_bool_cli_key() {
        for feature in crate::labs::Feature::ALL {
            let name = feature.settings_key();
            let key = keys().find(|key| key.key == name).unwrap_or_else(|| {
                panic!(
                    "Labs feature `{}` names no `hex settings` key `{name}`",
                    feature.name()
                )
            });
            assert!(
                matches!(key.kind, Kind::Bool),
                "Labs feature `{}` key `{name}` is {:?}, expected Bool",
                feature.name(),
                key.kind
            );

            let default = AppSettings::default();
            assert!(!feature.on(&default), "{} defaults on", feature.name());
            assert_eq!(
                get(&default, name).unwrap()[0].value,
                Value::Bool(false),
                "`{name}` did not read false for default {}",
                feature.name()
            );

            let mut via_feature = default.clone();
            feature.set(&mut via_feature, true);
            assert!(feature.on(&via_feature), "{}", feature.name());
            assert_eq!(
                get(&via_feature, name).unwrap()[0].value,
                Value::Bool(true),
                "`{name}` does not read the bool `Feature::set` wrote for {}",
                feature.name()
            );

            let via_cli = apply(&default, name, "true", &rules()).unwrap().settings;
            assert!(
                feature.on(&via_cli),
                "applying `{name} true` did not turn on `Feature::on` for {}",
                feature.name()
            );
            assert_eq!(
                via_cli,
                via_feature,
                "applying `{name} true` diverged from `Feature::set(true)` for {}",
                feature.name()
            );

            let mut off_via_feature = via_feature.clone();
            feature.set(&mut off_via_feature, false);
            let off_via_cli = apply(&via_feature, name, "false", &rules())
                .unwrap()
                .settings;
            assert!(!feature.on(&off_via_cli), "{}", feature.name());
            assert_eq!(
                off_via_cli,
                off_via_feature,
                "applying `{name} false` diverged from `Feature::set(false)` for {}",
                feature.name()
            );

            for extra in feature.extra_settings_keys() {
                assert!(
                    keys().any(|key| key.key == *extra),
                    "Labs feature `{}` companion key `{extra}` is missing from `keys()`",
                    feature.name()
                );
                assert_eq!(
                    crate::labs::Feature::for_settings_key(extra),
                    Some(feature),
                    "companion key `{extra}` did not map back to `{}`",
                    feature.name()
                );
            }
        }
    }

    #[test]
    fn ui_language_accepts_traditional_chinese_in_any_case() {
        for raw in ["zh-Hant", "zh-hant", "ZH_HANT"] {
            let change = apply(&AppSettings::default(), "ui_language", raw, &rules()).unwrap();
            let shown = get(&change.settings, "ui_language").unwrap();
            assert_eq!(shown[0].value, Value::String("zh-Hant".into()), "{raw}");
        }
        let change = apply(&AppSettings::default(), "ui_language", "zh", &rules()).unwrap();
        let shown = get(&change.settings, "ui_language").unwrap();
        assert_eq!(shown[0].value, Value::String("zh".into()));
    }

    #[test]
    fn the_hud_height_gap_is_whole_points_in_range() {
        let change = apply(
            &AppSettings::default(),
            "labs.hud_bottom_gap",
            "120",
            &rules(),
        )
        .unwrap();
        assert_eq!(change.settings.labs.hud_bottom_gap, 120);
        assert_eq!(
            apply(
                &AppSettings::default(),
                "labs.hud_bottom_gap",
                "401",
                &rules()
            )
            .unwrap_err()
            .code,
            "invalid-value"
        );
        assert_eq!(
            apply(
                &AppSettings::default(),
                "labs.hud_bottom_gap",
                "-1",
                &rules()
            )
            .unwrap_err()
            .code,
            "invalid-value"
        );
    }

    #[test]
    fn a_microphone_linger_window_is_seconds_in_settings_json() {
        let settings = apply(
            &AppSettings::default(),
            "labs.keep_microphone_open",
            "on",
            &rules(),
        )
        .unwrap()
        .settings;
        assert!(settings.labs.keep_microphone_open);
        assert_eq!(
            settings.labs.keep_microphone_open_for(),
            Some(std::time::Duration::from_secs(60)),
            "the default window"
        );
        let change = apply(
            &settings,
            "labs.keep_microphone_open_seconds",
            "180",
            &rules(),
        )
        .unwrap();
        assert_eq!(change.settings.labs.keep_microphone_open_seconds, 180);
        assert_eq!(
            get(&change.settings, "labs.keep_microphone_open_seconds").unwrap()[0].value,
            Value::String("180".into()),
            "shown as its choice"
        );
        assert_eq!(
            apply(
                &settings,
                "labs.keep_microphone_open_seconds",
                "45",
                &rules()
            )
            .unwrap_err()
            .code,
            "invalid-value"
        );
    }

    #[test]
    fn a_voice_prompt_phrase_needs_two_words_and_six_letters() {
        let change = apply(&AppSettings::default(), "labs.voice_prompt", "on", &rules()).unwrap();
        assert!(change.settings.labs.voice_prompt);
        assert_eq!(
            change.settings.labs.voice_prompt_phrase,
            crate::dictation::voice_prompt::DEFAULT_PHRASE
        );
        let change = apply(
            &change.settings,
            "labs.voice_prompt_phrase",
            "  say it better ",
            &rules(),
        )
        .unwrap();
        assert_eq!(
            change.settings.labs.voice_prompt_phrase, "say it better",
            "a saved phrase is trimmed"
        );
        for (raw, reason) in [
            ("rewrite", "two words"),
            ("a b c", "six letters"),
            ("", "two words"),
        ] {
            let error =
                apply(&change.settings, "labs.voice_prompt_phrase", raw, &rules()).unwrap_err();
            assert_eq!(error.code, "invalid-value", "{raw}");
            assert!(error.message.contains(reason), "{raw}: {}", error.message);
        }
        assert_eq!(
            change.settings.labs.voice_prompt_phrase, "say it better",
            "a refused draft leaves the saved phrase"
        );
    }

    #[test]
    fn a_clipboard_phrase_needs_two_words_and_six_letters() {
        let change = apply(
            &AppSettings::default(),
            "labs.clipboard_phrase",
            "on",
            &rules(),
        )
        .unwrap();
        assert!(change.settings.labs.clipboard_phrase);
        assert_eq!(
            change.settings.labs.clipboard_phrase_text,
            crate::dictation::clipboard_phrase::DEFAULT_PHRASE
        );
        let change = apply(
            &change.settings,
            "labs.clipboard_phrase_text",
            "  what I copied ",
            &rules(),
        )
        .unwrap();
        assert_eq!(
            change.settings.labs.clipboard_phrase_text, "what I copied",
            "a saved phrase is trimmed"
        );
        for (raw, reason) in [
            ("clipboard", "two words"),
            ("a clip", "six letters"),
            ("", "two words"),
        ] {
            let error = apply(
                &change.settings,
                "labs.clipboard_phrase_text",
                raw,
                &rules(),
            )
            .unwrap_err();
            assert_eq!(error.code, "invalid-value", "{raw}");
            assert!(error.message.contains(reason), "{raw}: {}", error.message);
        }
        assert_eq!(
            change.settings.labs.clipboard_phrase_text, "what I copied",
            "a refused draft leaves the saved phrase"
        );
    }

    #[test]
    fn a_stop_phrase_needs_two_words_and_six_letters() {
        let change = apply(&AppSettings::default(), "labs.stop_phrase", "on", &rules()).unwrap();
        assert!(change.settings.labs.stop_phrase);
        assert_eq!(
            change.settings.labs.stop_phrase_text,
            crate::dictation::stop_phrase::DEFAULT_PHRASE
        );
        let change = apply(
            &change.settings,
            "labs.stop_phrase_text",
            "  that's all ",
            &rules(),
        )
        .unwrap();
        assert_eq!(
            change.settings.labs.stop_phrase_text, "that's all",
            "a saved phrase is trimmed"
        );
        for (raw, reason) in [
            ("stop", "two words"),
            ("a b c", "six letters"),
            ("", "two words"),
        ] {
            let error =
                apply(&change.settings, "labs.stop_phrase_text", raw, &rules()).unwrap_err();
            assert_eq!(error.code, "invalid-value", "{raw}");
            assert!(error.message.contains(reason), "{raw}: {}", error.message);
        }
        assert_eq!(
            change.settings.labs.stop_phrase_text, "that's all",
            "a refused draft leaves the saved phrase"
        );
        assert_eq!(
            get(&change.settings, "labs.stop_phrase_text").unwrap()[0].value,
            Value::String("that's all".into())
        );
    }

    #[test]
    fn a_signature_is_trimmed_and_must_be_one_line() {
        let change = apply(&AppSettings::default(), "labs.signature", "on", &rules()).unwrap();
        assert!(change.settings.labs.signature);
        assert_eq!(
            change.settings.labs.signature_text,
            crate::dictation::signature::DEFAULT_TEXT
        );
        let change = apply(
            &change.settings,
            "labs.signature_text",
            "  Dax, from Hex ",
            &rules(),
        )
        .unwrap();
        assert_eq!(
            change.settings.labs.signature_text, "Dax, from Hex",
            "a saved signature is trimmed"
        );
        let error = apply(
            &change.settings,
            "labs.signature_text",
            "two\nlines",
            &rules(),
        )
        .unwrap_err();
        assert_eq!(error.code, "invalid-value");
        assert!(error.message.contains("one line"), "{}", error.message);
        assert_eq!(
            change.settings.labs.signature_text, "Dax, from Hex",
            "a refused draft leaves the saved signature"
        );
        let change = apply(&change.settings, "labs.signature_text", "", &rules()).unwrap();
        assert!(
            change.settings.labs.signature_text.is_empty(),
            "empty is allowed and appends nothing"
        );
        assert_eq!(
            get(&change.settings, "labs.signature_text").unwrap()[0].value,
            Value::String(String::new())
        );
    }

    #[test]
    fn settings_name_real_capabilities_and_keys() {
        let capabilities = crate::rune_ui::capabilities();
        for (prefix, capability) in NEEDS {
            assert!(
                capabilities.contains_key(*capability),
                "`{prefix}` needs `{capability}`, which is no capability"
            );
            assert!(
                keys().any(|key| key.key == *prefix || key.key.starts_with(prefix)),
                "`{prefix}` names no setting"
            );
        }
    }

    #[cfg(hex_capture)]
    #[test]
    fn capture_routing_is_set_as_one_object_without_a_jev_key() {
        let settings = AppSettings::default();
        let value = concat!(
            r#"{"smartRouting": true, "sites": {"https://example.com": "ses_a"}, "#,
            r#""jevApiKey": "not-a-real-key"}"#
        );
        let change = apply(&settings, "capture.routing", value, &rules()).unwrap();
        let config = change.settings.capture.routing.config();
        assert!(config.smart_routing);
        assert_eq!(config.sites.len(), 1);
        assert_eq!(config.jev_api_key, None);
        let shown = get(&change.settings, "capture.routing").unwrap();
        assert!(!shown[0].value.to_string().contains("not-a-real-key"));
        assert_eq!(
            apply(&settings, "capture.routing", "[", &rules())
                .unwrap_err()
                .code,
            "invalid-value"
        );
    }

    #[test]
    fn app_model_switching_is_named_and_modes_validate_their_speech_choice() {
        let settings = apply(
            &AppSettings::default(),
            "labs.app_model_switching",
            "on",
            &rules(),
        )
        .unwrap()
        .settings;
        assert!(settings.labs.app_model_switching);
        let modes = r#"[{"name":"Spanish","applications":["Notes"],"speech":{"model":"parakeet_v3","language":"es"}}]"#;
        let change = apply(&settings, "dictation_processing.modes", modes, &rules()).unwrap();
        assert_eq!(
            change.settings.dictation_processing.modes[0].speech,
            Some(crate::app_settings::KeyboardModelChoice {
                model: crate::transcription::models::TranscriptionModelId::ParakeetV3,
                language: "es".into(),
            })
        );
        let invalid =
            r#"[{"name":"Japanese","speech":{"model":"parakeet_unified_en","language":"ja"}}]"#;
        assert!(
            apply(&settings, "dictation_processing.modes", invalid, &rules()).is_err(),
            "a language the model lacks was accepted"
        );
    }

    #[test]
    fn the_russian_vibe_coding_lab_writes_its_preset_once_and_takes_it_back() {
        let fresh = AppSettings::default();
        let on = apply(&fresh, "labs.russian_vibe_coding", "true", &rules()).unwrap();
        let mode = &on.settings.dictation_processing.default_mode;
        assert!(on.settings.labs.russian_vibe_coding);
        assert!(mode.post_processing.enabled);
        assert!(!mode.replacements.is_empty());
        assert!(crate::dictation::vocabulary::contains(
            &on.settings.vocabulary,
            "Claude Code"
        ));
        // Setting it on again changes nothing.
        let again = apply(&on.settings, "labs.russian_vibe_coding", "true", &rules()).unwrap();
        assert_eq!(again.settings, on.settings);
        let off = apply(&on.settings, "labs.russian_vibe_coding", "false", &rules()).unwrap();
        assert!(on.settings.labs.ai_cleanup_server && on.settings.labs.vocabulary_paste_list);
        let mut off = off.settings;
        off.labs = fresh.labs.clone();
        assert_eq!(off, fresh);
    }

    #[test]
    fn keyboard_model_switching_settings_map_sources_to_a_model_and_its_language() {
        let settings = apply(
            &AppSettings::default(),
            "keyboard_model_switching.enabled",
            "on",
            &rules(),
        )
        .unwrap()
        .settings;
        assert!(settings.keyboard_model_switching.enabled);
        let change = apply(
            &settings,
            "keyboard_model_switching.mappings",
            r#"{"com.apple.keylayout.Spanish":{"model":"parakeet_v3","language":"es"}}"#,
            &rules(),
        )
        .unwrap();
        assert_eq!(
            change
                .settings
                .keyboard_model_switching
                .mappings
                .get("com.apple.keylayout.Spanish"),
            Some(&crate::app_settings::KeyboardModelChoice {
                model: crate::transcription::models::TranscriptionModelId::ParakeetV3,
                language: "es".into(),
            })
        );
        for invalid in [
            r#"{"Spanish":"parakeet_v3"}"#,
            r#"{"Spanish":{"model":"unknown-model","language":"es"}}"#,
            r#"{"Japanese":{"model":"parakeet_unified_en","language":"ja"}}"#,
            r#"{"ABC":{"model":"apple_speech","language":"en"}}"#,
        ] {
            assert!(
                apply(
                    &settings,
                    "keyboard_model_switching.mappings",
                    invalid,
                    &rules()
                )
                .is_err(),
                "{invalid} was accepted"
            );
        }
    }

    /// Labs › Clean up on your own server: the server's choices are
    /// settings, and its API keys are write-only names outside settings.json.
    #[test]
    fn cleanup_server_settings_validate_and_keys_never_show() {
        let settings = AppSettings::default();
        let change = apply(
            &settings,
            "dictation_processing.server.runs_on",
            "custom",
            &rules(),
        )
        .unwrap();
        let change = apply(
            &change.settings,
            "dictation_processing.server.url",
            " http://127.0.0.1:1234/v1 ",
            &rules(),
        )
        .unwrap();
        let server = &change.settings.dictation_processing.server;
        assert_eq!(server.runs_on, crate::app_settings::CleanupRunsOn::Custom);
        assert_eq!(server.url, "http://127.0.0.1:1234/v1");
        assert!(
            apply(
                &settings,
                "dictation_processing.server.url",
                "127.0.0.1:1234",
                &rules()
            )
            .is_err()
        );
        assert!(
            apply(
                &settings,
                "dictation_processing.server.runs_on",
                "lmstudio",
                &rules()
            )
            .is_err()
        );

        let server = get(&settings, "dictation_processing.server").unwrap();
        let keys: Vec<_> = server
            .iter()
            .filter(|value| value.key.ends_with("_api_key"))
            .collect();
        assert_eq!(keys.len(), 2);
        for key in keys {
            assert!(
                matches!(key.value.as_str(), Some("set" | "unset")),
                "{key:?}"
            );
        }
        assert!(set_api_key("dictation_processing.server.url", "x").is_none());
        assert!(
            serde_json::to_string(&settings)
                .unwrap()
                .contains("\"server\":{\"runs_on\":\"opencode\""),
            "the server's choice is saved; no key is"
        );
        assert!(
            !serde_json::to_string(&settings)
                .unwrap()
                .contains("api_key")
        );
    }

    #[test]
    fn settings_read_by_key_and_prefix() {
        let settings = AppSettings::default();
        let all = list(&settings);
        assert_eq!(all.len(), keys().count() + API_KEYS.len());
        let calendar = get(&settings, "meetings.calendar").unwrap();
        assert_eq!(calendar.len(), 4);
        let lead = get(&settings, "meetings.calendar.lead_minutes").unwrap();
        assert_eq!(lead[0].value, Value::String("1".into()));
        assert_eq!(get(&settings, "nope").unwrap_err().code, "unknown-setting");
        let retention = get(&settings, "history_retention").unwrap();
        assert_eq!(retention[0].value, Value::String("week".into()));
        assert_eq!(retention[0].choices.len(), 5);
    }

    #[test]
    fn recognition_hints_alias_the_vocabulary() {
        let settings = AppSettings {
            vocabulary: vec![crate::dictation::vocabulary::VocabularyEntry {
                term: "Rune".into(),
                sounds_like: Vec::new(),
            }],
            ..Default::default()
        };
        let change = apply(&settings, RECOGNITION_HINTS, "rune, Kaffar", &rules()).unwrap();
        let terms: Vec<_> = change
            .settings
            .vocabulary
            .iter()
            .map(|entry| entry.term.as_str())
            .collect();
        assert_eq!(terms, ["Rune", "Kaffar"]);
        let read = get(&change.settings, RECOGNITION_HINTS).unwrap();
        assert_eq!(read[0].value, Value::String("Rune, Kaffar".into()));
        assert!(
            list(&settings)
                .iter()
                .all(|value| value.key != RECOGNITION_HINTS)
        );
        let values = serde_json::json!({ RECOGNITION_HINTS: "Rodolfo" });
        let applied = apply_all(&settings, values.as_object().unwrap(), &rules()).unwrap();
        assert_eq!(applied.settings.vocabulary.len(), 2);
    }

    #[test]
    fn values_are_parsed_and_checked() {
        let settings = AppSettings::default();
        let change = apply(&settings, "sound_effects", "off", &rules()).unwrap();
        assert!(!change.settings.sound_effects);
        assert!(change.changed(&settings));
        for (key, value) in [
            ("sound_effects", "maybe"),
            ("sound_effect_volume", "2"),
            ("shortcut_mode", "tap"),
            ("meetings.calendar.lead_minutes", "3"),
            ("meetings.output_folder", "relative/path"),
            ("labs.caps_lock_light", "fast"),
            ("labs.appearance_theme", "sepia"),
            ("dictation_processing.modes", "[{"),
        ] {
            assert_eq!(
                apply(&settings, key, value, &rules()).unwrap_err().code,
                "invalid-value",
                "{key}={value}"
            );
        }
        assert_eq!(
            apply(&settings, "transcription.model", "parakeet_v2", &rules())
                .unwrap_err()
                .code,
            "read-only"
        );
        assert_eq!(
            apply(&settings, "bogus", "1", &rules()).unwrap_err().code,
            "unknown-setting"
        );
        let change = apply(&settings, "shortcut_mode", "Toggle", &rules()).unwrap();
        assert_eq!(
            change.settings.shortcut_mode,
            crate::dictation::ShortcutMode::Toggle
        );
        let change = apply(&settings, "meetings.calendar.lead_minutes", "5", &rules()).unwrap();
        assert_eq!(change.settings.meetings.calendar.lead_minutes, 5);
        let change = apply(&settings, "labs.caps_lock_light", "slow_blink", &rules()).unwrap();
        assert_eq!(
            change.settings.labs.caps_lock_light,
            crate::app_settings::CapsLockLight::SlowBlink
        );
        assert_eq!(
            get(&change.settings, "labs.caps_lock_light").unwrap()[0].value,
            Value::String("slow_blink".into())
        );
        let change = apply(&settings, "labs.appearance_theme", "dark", &rules()).unwrap();
        assert_eq!(
            change.settings.labs.appearance_theme,
            crate::app_settings::AppearanceTheme::Dark
        );
        assert_eq!(
            get(&change.settings, "labs.appearance_theme").unwrap()[0].value,
            Value::String("dark".into())
        );
        let change = apply(&settings, "labs.dictation_style", "on", &rules()).unwrap();
        assert!(change.settings.labs.dictation_style);
        assert_eq!(
            change.settings.labs.dictation_style_choice,
            crate::app_settings::DictationStyle::Polished,
            "polished is the default"
        );
        let change = apply(
            &change.settings,
            "labs.dictation_style_choice",
            "notes",
            &rules(),
        )
        .unwrap();
        assert_eq!(
            change.settings.labs.dictation_style_choice,
            crate::app_settings::DictationStyle::Notes
        );
        assert_eq!(
            get(&change.settings, "labs.dictation_style_choice").unwrap()[0].value,
            Value::String("notes".into())
        );
        assert_eq!(
            apply(
                &change.settings,
                "labs.dictation_style_choice",
                "song",
                &rules()
            )
            .unwrap_err()
            .code,
            "invalid-value"
        );
        let change = apply(&settings, "ui_language", "none", &rules()).unwrap();
        assert_eq!(change.settings.ui_language, None);
        let change = apply(
            &settings,
            "meetings.opencode_model",
            "anthropic/claude-haiku",
            &rules(),
        )
        .unwrap();
        assert_eq!(
            change.settings.meetings.opencode_model.as_deref(),
            Some("anthropic/claude-haiku")
        );
        assert_eq!(
            get(&change.settings, "meetings.opencode_model").unwrap()[0].value,
            "anthropic/claude-haiku"
        );
        let cleared = apply(
            &change.settings,
            "meetings.opencode_model",
            "none",
            &rules(),
        )
        .unwrap();
        assert_eq!(cleared.settings.meetings.opencode_model, None);
        assert!(
            get(&cleared.settings, "meetings.opencode_model").unwrap()[0]
                .value
                .is_null()
        );
        let change = apply(&settings, "meetings.summaries", "opencode", &rules()).unwrap();
        assert_eq!(
            change.settings.meetings.summaries,
            crate::app_settings::MeetingSummaries::OpenCode
        );
        assert_eq!(
            get(&change.settings, "meetings.summaries").unwrap()[0].value,
            "opencode"
        );
        let retired = apply(
            &settings,
            "meetings.summarize_with_opencode",
            "on",
            &rules(),
        )
        .unwrap_err();
        assert!(retired.message.contains("meetings.summaries opencode"));
        let mut saved = settings.clone();
        saved.microphone = Some("USB Mic".into());
        let change = apply(&saved, "microphone", "system-default", &rules()).unwrap();
        assert_eq!(change.settings.microphone, None);
        let history = apply(&settings, "history_retention", "month", &rules()).unwrap();
        let change = apply(&settings, "meetings.audio_retention", "week", &rules()).unwrap();
        assert_eq!(
            change.settings.meetings.audio_retention,
            Some(crate::app_settings::MeetingRetention::Week)
        );
        let cleared = apply(
            &change.settings,
            "meetings.audio_retention",
            "none",
            &rules(),
        )
        .unwrap();
        assert_eq!(cleared.settings.meetings.audio_retention, None);
        assert_eq!(
            history.settings.history_retention,
            crate::history::HistoryRetention::Month
        );
        assert!(history.effects.is_empty());
    }

    /// Issue 767: Menu alone (Caps Lock remapped to it) is a Linux
    /// shortcut only with Labs › Special keys alone on, and turning the
    /// toggle off puts it back to the default. Windows takes it alone
    /// without the toggle (#794).
    #[test]
    fn menu_alone_needs_its_labs_toggle() {
        assert!(parse_hotkey("menu", rules().key_named).is_ok());
        assert!(parse_hotkey("space", rules().key_named).is_err());
        let settings = AppSettings::default();
        let without_toggle = apply(&settings, "dictation_hotkey", "menu", &rules());
        if cfg!(target_os = "windows") {
            let change = without_toggle.unwrap();
            assert_eq!(format_hotkey(&change.settings.dictation_hotkey), "menu");
            return;
        }
        assert_eq!(without_toggle.unwrap_err().code, "invalid-value");
        let on = apply(&settings, "labs.standalone_special_keys", "on", &rules())
            .unwrap()
            .settings;
        let change = apply(&on, "dictation_hotkey", "menu", &rules());
        if cfg!(target_os = "linux") {
            let change = change.unwrap();
            assert_eq!(format_hotkey(&change.settings.dictation_hotkey), "menu");
            let off = apply(
                &change.settings,
                "labs.standalone_special_keys",
                "off",
                &rules(),
            )
            .unwrap();
            assert_eq!(off.settings.dictation_hotkey, HotkeyBinding::default());
        } else {
            assert!(change.is_err(), "only Linux has the toggle");
        }
    }

    #[test]
    fn caps_lock_alone_needs_no_lab_on_windows_but_navigation_still_does() {
        let rules = ShortcutRules {
            key_named: |name| Ok(HotkeyKey::named(name)),
            rule: |_, _| Ok(()),
        };
        let settings = AppSettings::default();
        assert!(!settings.labs.standalone_special_keys);
        for name in ["capslock", "caps_lock", "Caps Lock"] {
            let result = apply(&settings, "dictation_hotkey", name, &rules);
            if cfg!(target_os = "windows") {
                let saved = result.unwrap().settings;
                assert_eq!(format_hotkey(&saved.dictation_hotkey), "capslock");
                let on = apply(&saved, "labs.standalone_special_keys", "on", &rules)
                    .unwrap()
                    .settings;
                let off = apply(&on, "labs.standalone_special_keys", "off", &rules)
                    .unwrap()
                    .settings;
                assert_eq!(off.dictation_hotkey, saved.dictation_hotkey);
            } else {
                assert_eq!(result.unwrap_err().code, "invalid-value");
            }
        }
        for name in ["insert", "home", "end", "pageup", "pagedown"] {
            let error = apply(&settings, "dictation_hotkey", name, &rules).unwrap_err();
            assert_eq!(error.code, "invalid-value", "{name}");
            if cfg!(target_os = "windows") {
                assert!(error.message.contains("Special keys alone"), "{name}");
                let on = apply(&settings, "labs.standalone_special_keys", "on", &rules)
                    .unwrap()
                    .settings;
                let saved = apply(&on, "dictation_hotkey", name, &rules)
                    .unwrap()
                    .settings;
                let off = apply(&saved, "labs.standalone_special_keys", "off", &rules)
                    .unwrap()
                    .settings;
                assert_eq!(off.dictation_hotkey, HotkeyBinding::default(), "{name}");
            }
        }
    }

    /// Issue 1050: § alone is a Linux shortcut only with Labs › Section key
    /// alone on, and turning the toggle off puts it back to the default.
    #[test]
    fn section_alone_needs_its_labs_toggle() {
        let settings = AppSettings::default();
        let without_toggle = apply(&settings, "dictation_hotkey", "§", &rules());
        assert_eq!(without_toggle.unwrap_err().code, "invalid-value");
        if !cfg!(any(target_os = "linux", target_os = "macos")) {
            return;
        }
        let on = apply(&settings, "labs.section_key_alone", "on", &rules())
            .unwrap()
            .settings;
        let change = apply(&on, "dictation_hotkey", "§", &rules()).unwrap();
        assert!(change.settings.dictation_hotkey.is_lone_section_key());
        assert_eq!(format_hotkey(&change.settings.dictation_hotkey), "§");
        let off = apply(&change.settings, "labs.section_key_alone", "off", &rules()).unwrap();
        assert_eq!(off.settings.dictation_hotkey, HotkeyBinding::default());
    }

    /// Issue 181: any shortcut on the microphone (dictation) key needs Labs ›
    /// Microphone key alone on macOS, with or without a modifier. Off, both
    /// are refused pointing at the lab, and turning the toggle off puts a
    /// saved one back to its default.
    #[test]
    fn the_microphone_key_needs_its_labs_toggle() {
        let settings = AppSettings::default();
        let without_toggle = apply(&settings, "dictation_hotkey", "microphone", &rules());
        assert_eq!(without_toggle.unwrap_err().code, "invalid-value");
        if !cfg!(target_os = "macos") {
            return;
        }
        let with_modifier = apply(&settings, "dictation_hotkey", "option+microphone", &rules());
        let error = with_modifier.unwrap_err();
        assert_eq!(error.code, "invalid-value");
        assert!(error.message.contains("mic key"), "{}", error.message);
        assert!(
            error.message.contains("microphone-key"),
            "{}",
            error.message
        );
        for name in ["cancel_hotkey", "screenshots.hotkey"] {
            let error = apply(&settings, name, "microphone", &rules()).unwrap_err();
            assert_eq!(error.code, "invalid-value", "{name}");
            assert!(error.message.contains("mic key"), "{}", error.message);
        }
        let on = apply(&settings, "labs.microphone_key", "on", &rules())
            .unwrap()
            .settings;
        assert!(on.labs.microphone_key);
        let change = apply(&on, "dictation_hotkey", "option+microphone", &rules()).unwrap();
        assert!(change.settings.dictation_hotkey.uses_microphone_key());
        assert_eq!(
            format_hotkey(&change.settings.dictation_hotkey),
            "option+mic"
        );
        // Screenshots never take it: their keys are read after Hex's session
        // tap has taken the press.
        let error = apply(&on, "screenshots.hotkey", "microphone", &rules()).unwrap_err();
        assert_eq!(error.code, "invalid-value");
        assert!(
            error.message.contains("mic key") && error.message.contains("screenshot"),
            "{}",
            error.message
        );
        let off = apply(&change.settings, "labs.microphone_key", "off", &rules()).unwrap();
        assert_eq!(off.settings.dictation_hotkey, HotkeyBinding::default());
    }

    #[test]
    fn interface_language_offers_every_translation() {
        let key = keys().find(|key| key.key == "ui_language").unwrap();
        let Kind::Choice(choices) = key.kind else {
            panic!("ui_language is a choice");
        };
        let languages: Vec<&str> = crate::desktop::i18n::LANGUAGE_CHOICES
            .iter()
            .filter_map(|(code, _)| *code)
            .collect();
        assert_eq!(languages, choices);
        let change = apply(&AppSettings::default(), "ui_language", "fr", &rules()).unwrap();
        assert_eq!(change.settings.ui_language.as_deref(), Some("fr"));
    }

    #[test]
    fn enabling_tones_restores_a_nonzero_level() {
        let settings = AppSettings {
            sound_effects: false,
            sound_effect_volume: 0.0,
            ..Default::default()
        };
        let change = apply(&settings, "sound_effects", "true", &rules()).unwrap();
        assert!(change.settings.sound_effects);
        assert!(change.settings.sound_effect_volume > 0.0);
    }

    #[test]
    fn zero_volume_turns_tones_off_and_keeps_the_level() {
        let settings = AppSettings::default();
        let change = apply(&settings, "sound_effect_volume", "0", &rules()).unwrap();
        assert!(!change.settings.sound_effects);
        assert_eq!(
            change.settings.sound_effect_volume,
            settings.sound_effect_volume
        );
        let change = apply(&change.settings, "sound_effect_volume", "0.25", &rules()).unwrap();
        assert!(change.settings.sound_effects);
        assert_eq!(change.settings.sound_effect_volume, 0.25);
    }

    /// The key's help is a constant, so it can't be formatted from the
    /// grace; this keeps it saying it.
    #[test]
    fn stop_when_call_ends_copy_names_the_grace() {
        let grace = format!(
            " {} s ",
            crate::meeting::detection::AUTO_STOP_GRACE.as_secs()
        );
        let key = keys()
            .find(|key| key.key == "meetings.stop_when_call_ends")
            .unwrap();
        assert!(key.about.contains(&grace), "{}", key.about);
    }

    #[test]
    fn number_choices_offer_exactly_what_settings_accept() {
        let choices = |name: &str| {
            let key = keys().find(|key| key.key == name).unwrap();
            let Kind::NumberChoice(choices) = key.kind else {
                panic!("{name} is a number choice");
            };
            choices
                .iter()
                .map(|choice| choice.parse::<u32>().unwrap())
                .collect::<Vec<_>>()
        };
        assert_eq!(
            choices("meetings.calendar.lead_minutes"),
            crate::app_settings::CALENDAR_LEAD_MINUTES.map(u32::from)
        );
        assert_eq!(
            choices("labs.unload_idle_minutes"),
            crate::app_settings::UNLOAD_IDLE_MINUTES
        );
        assert_eq!(
            choices("labs.keep_microphone_open_seconds"),
            crate::app_settings::KEEP_MICROPHONE_OPEN_SECONDS
        );
    }

    #[test]
    fn sound_set_offers_every_set() {
        let key = keys().find(|key| key.key == "sound_theme").unwrap();
        let Kind::Choice(choices) = key.kind else {
            panic!("sound_theme is a choice");
        };
        let sets: Vec<String> = crate::feedback::SoundSet::ALL
            .iter()
            .map(|set| serde_json::to_value(set).unwrap().as_str().unwrap().into())
            .collect();
        assert_eq!(sets, choices);
        let change = apply(&AppSettings::default(), "sound_theme", "wood", &rules()).unwrap();
        assert_eq!(change.settings.sound_theme, crate::feedback::SoundSet::Wood);
    }

    #[test]
    fn shortcuts_round_trip_and_refuse_conflicts() {
        let rules = rules();
        for text in [
            "option",
            "right-command",
            "fn",
            "f5",
            "control+option+space",
            "option+shift+v",
            "left-option+left-shift",
            "left-option+right-shift",
            "left-option+right-option",
            "control+left-option+right-option",
        ] {
            let binding = parse_hotkey(text, rules.key_named).unwrap();
            assert_eq!(format_hotkey(&binding), text);
        }
        for text in [
            "",
            "v",
            "option+",
            "fn+v",
            "left-option+v",
            "option+v+b",
            "option+option",
            "left-option+left-option",
            "option+right-option",
            "left-option+right-option+v",
        ] {
            assert!(parse_hotkey(text, rules.key_named).is_err(), "{text}");
        }
        assert_eq!(
            parse_hotkey("right-option+left-option", rules.key_named)
                .unwrap()
                .modifiers
                .option,
            Some(ModifierSide::Both),
            "both Options in either order"
        );
        assert_eq!(
            parse_hotkey("control+left", rules.key_named)
                .unwrap()
                .key
                .unwrap()
                .label,
            "Left"
        );

        let settings = AppSettings::default();
        let dictation = format_hotkey(&settings.dictation_hotkey);
        assert_eq!(
            apply(&settings, "paste_last_hotkey", &dictation, &rules)
                .unwrap_err()
                .code,
            "shortcut-in-use"
        );
        let change = apply(&settings, "paste_last_hotkey", "none", &rules).unwrap();
        assert_eq!(change.settings.paste_last_hotkey, None);
        let refuse = ShortcutRules {
            key_named: rules.key_named,
            rule: |_, _| Err("Modifier-only shortcuts aren't supported here".into()),
        };
        assert_eq!(
            apply(&settings, "dictation_hotkey", "control+shift", &refuse)
                .unwrap_err()
                .code,
            "invalid-value"
        );
    }

    /// `extra_dictation_hotkeys` takes up to four rows, each binding meets a
    /// recorded shortcut's checks, a row's mode folds to one its binding can
    /// trigger, and the key only works on macOS.
    #[test]
    fn extra_dictation_hotkeys_takes_up_to_four_checked_rows() {
        use crate::app_settings::{
            ExtraDictationMode, HotkeyModifiers, MAX_EXTRA_DICTATION_SHORTCUTS,
        };
        let rules = rules();
        let binding = |name: &str| {
            serde_json::to_value(HotkeyBinding {
                modifiers: HotkeyModifiers::control_option(),
                key: Some(HotkeyKey::named(name)),
            })
            .unwrap()
        };
        let rows = |rows: Vec<Value>| Value::Array(rows).to_string();

        let change = apply(
            &AppSettings::default(),
            "extra_dictation_hotkeys",
            &rows(vec![
                serde_json::json!({"binding": binding("f5"), "mode": "tap"}),
            ]),
            &rules,
        )
        .unwrap();
        assert_eq!(change.settings.extra_dictation_hotkeys.len(), 1);
        assert_eq!(
            change.settings.extra_dictation_hotkeys[0].mode,
            ExtraDictationMode::Tap
        );

        // A row without a key can't be double-tap only.
        let change = apply(
            &AppSettings::default(),
            "extra_dictation_hotkeys",
            &rows(vec![serde_json::json!({"mode": "double_tap"})]),
            &rules,
        )
        .unwrap();
        assert_eq!(
            change.settings.extra_dictation_hotkeys[0].mode,
            ExtraDictationMode::HoldOrDoubleTap
        );

        // More than four rows are refused.
        let too_many = rows(
            (0..=MAX_EXTRA_DICTATION_SHORTCUTS)
                .map(|_| serde_json::json!({"mode": "hold"}))
                .collect(),
        );
        assert_eq!(
            apply(
                &AppSettings::default(),
                "extra_dictation_hotkeys",
                &too_many,
                &rules
            )
            .unwrap_err()
            .code,
            "invalid-value"
        );

        // Windows accepts Menu alone without the special-keys Lab.
        let menu = HotkeyBinding {
            modifiers: HotkeyModifiers::default(),
            key: Some(HotkeyKey::named("menu")),
        };
        let without_lab = apply(
            &AppSettings::default(),
            "extra_dictation_hotkeys",
            &rows(vec![serde_json::json!({"binding": menu})]),
            &rules,
        );
        if cfg!(target_os = "windows") {
            let change = without_lab.unwrap();
            assert_eq!(
                change.settings.extra_dictation_hotkeys[0].binding,
                Some(menu)
            );
        } else {
            assert_eq!(without_lab.unwrap_err().code, "invalid-value");
        }

        // The OS's own rule for a recorded shortcut applies to a row too.
        let refuse = ShortcutRules {
            key_named: rules.key_named,
            rule: |_, _| Err("Modifier-only shortcuts aren't supported here".into()),
        };
        assert_eq!(
            apply(
                &AppSettings::default(),
                "extra_dictation_hotkeys",
                &rows(vec![serde_json::json!({"binding": binding("f5")})]),
                &refuse
            )
            .unwrap_err()
            .code,
            "invalid-value"
        );

        // Two rows can't share a key while their Lab is on (macOS).
        #[cfg(target_os = "macos")]
        {
            let mut settings = AppSettings::default();
            settings.labs.more_dictation_shortcuts = true;
            assert_eq!(
                apply(
                    &settings,
                    "extra_dictation_hotkeys",
                    &rows(vec![
                        serde_json::json!({"binding": binding("f5")}),
                        serde_json::json!({"binding": binding("f5")}),
                    ]),
                    &rules
                )
                .unwrap_err()
                .code,
                "shortcut-in-use"
            );
        }

        // Off macOS the key is refused before it is read.
        if cfg!(target_os = "macos") {
            assert!(unavailable("extra_dictation_hotkeys").is_none());
        } else {
            assert_eq!(
                unavailable("extra_dictation_hotkeys").map(|error| error.code),
                Some("unsupported")
            );
        }
    }

    #[test]
    fn a_bare_left_click_is_refused_but_other_mouse_buttons_are_not() {
        let named: fn(&str) -> Result<HotkeyKey, String> = |name| Ok(HotkeyKey::named(name));
        assert!(parse_hotkey("mouse1", named).is_err());
        assert!(parse_hotkey("option+mouse1", named).is_ok());
        assert!(parse_hotkey("mouse2", named).is_ok());
        assert!(parse_hotkey("mouse4", named).is_ok());
    }

    #[test]
    fn double_tap_only_needs_a_key_chord() {
        let settings = AppSettings::default();
        let without_key = AppSettings {
            dictation_hotkey: parse_hotkey("option", rules().key_named).unwrap(),
            ..settings.clone()
        };
        assert_eq!(
            apply(&without_key, "double_tap_only", "on", &rules())
                .unwrap_err()
                .code,
            "invalid-value"
        );
        let with_key = apply(&without_key, "dictation_hotkey", "option+space", &rules())
            .unwrap()
            .settings;
        let change = apply(&with_key, "double_tap_only", "on", &rules()).unwrap();
        assert!(change.settings.double_tap_only);
        let change = apply(&change.settings, "double_tap_lock", "off", &rules()).unwrap();
        assert!(!change.settings.double_tap_only);
    }

    #[test]
    fn double_tap_only_takes_a_lone_modifier_with_the_lab() {
        let settings = AppSettings {
            dictation_hotkey: parse_hotkey("option", rules().key_named).unwrap(),
            ..AppSettings::default()
        };
        let refused = apply(&settings, "double_tap_only", "on", &rules()).unwrap_err();
        assert_eq!(refused.code, "invalid-value");
        // Only macOS has the lab, so only there does the refusal name it.
        assert_eq!(
            refused
                .message
                .contains("Labs › Double-tap Option, Command, or Globe"),
            cfg!(target_os = "macos"),
            "{}",
            refused.message
        );
        let mut with_lab = settings.clone();
        with_lab.labs.double_tap_modifiers = true;
        if with_lab.double_tap_modifiers_allowed() {
            let change = apply(&with_lab, "double_tap_only", "on", &rules()).unwrap();
            assert!(change.settings.double_tap_only);
        } else {
            assert!(apply(&with_lab, "double_tap_only", "on", &rules()).is_err());
        }
        // Turning the lab off clears a modifier-only double-tap-only start.
        with_lab.double_tap_only = true;
        let change = apply(&with_lab, "labs.double_tap_modifiers", "off", &rules()).unwrap();
        assert!(!change.settings.double_tap_only);
        assert!(change.settings.double_tap_lock);
    }

    #[test]
    fn many_settings_apply_together_or_not_at_all() {
        let settings = AppSettings {
            dictation_hotkey: parse_hotkey("option", rules().key_named).unwrap(),
            ..AppSettings::default()
        };
        let values = |json: &str| serde_json::from_str::<serde_json::Map<_, _>>(json).unwrap();
        let change = apply_all(
            &settings,
            &values(
                r#"{"double_tap_only": true, "double_tap_lock": true,
                    "dictation_hotkey": "option+space", "sound_effect_volume": 0.4,
                    "microphone": null, "transcription.model": "parakeet_v3",
                    "transcription.language": "de"}"#,
            ),
            &rules(),
        )
        .unwrap();
        assert!(change.settings.double_tap_only);
        assert_eq!(
            format_hotkey(&change.settings.dictation_hotkey),
            "option+space"
        );
        assert_eq!(change.settings.sound_effect_volume, 0.4);
        assert_eq!(change.settings.transcription.model.as_str(), "parakeet_v3");
        assert_eq!(change.settings.transcription.language, "de");

        for refused in [
            r#"{"sound_effects": false, "no_such_setting": 1}"#,
            r#"{"sound_effects": false, "sound_effect_volume": 7}"#,
            r#"{"transcription.model": "no_such_model"}"#,
        ] {
            assert!(apply_all(&settings, &values(refused), &rules()).is_err());
        }
    }
}
