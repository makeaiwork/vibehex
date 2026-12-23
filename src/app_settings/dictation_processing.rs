//! What happens to a dictation's text before it pastes: Global's steps and
//! the modes chosen by application or website.

use serde::{Deserialize, Serialize};

use super::{KeyboardModelChoice, TextReplacement};
use crate::dictation::vocabulary::{VocabularyEntry, serialize_saved};

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct DictationProcessingSettings {
    pub default_mode: DictationMode,
    pub modes: Vec<DictationMode>,
    /// Labs › Clean up on your own server: where every mode's rewrite runs.
    pub server: CleanupServerSettings,
}

/// Where dictation cleanup runs while Labs › Clean up on your own server is
/// on. API keys never live here: they sit in the OS credential store
/// (`dictation::cleanup_server::keys`).
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
pub struct CleanupServerSettings {
    pub runs_on: CleanupRunsOn,
    /// The OpenAI-compatible base URL for `custom`, such as LM Studio's
    /// `http://127.0.0.1:1234/v1`; empty until chosen.
    pub url: String,
    /// The OpenRouter model id, such as `google/gemini-2.5-flash-lite`.
    pub openrouter_model: String,
    /// VibeHex: the OpenAI model id, such as `gpt-6-luna`; empty means
    /// [`OPENAI_CLEANUP_MODEL`].
    pub openai_model: String,
    /// The model id the custom server serves, such as `gemma-4-e4b-it-mlx`.
    pub custom_model: String,
    /// The downloaded built-in model runs (`local_models::MODELS`); empty
    /// means the recommended one.
    pub local_model: String,
    /// The Codex model id, such as `gpt-6-luna`; empty means Codex's default.
    pub codex_model: String,
    /// How hard the Codex model thinks first: `low`, `medium`, or `high`;
    /// empty means the model's default.
    pub codex_effort: String,
    /// How long a dictation waits for Codex before it pastes as heard, in
    /// seconds, instead of the mode's deadline; 0 means
    /// [`CODEX_WAIT_SECONDS`].
    pub codex_wait_seconds: u64,
}

/// How long a dictation waits for Codex unless the person chose otherwise:
/// Codex answers a short dictation in 5 to 20 seconds.
pub const CODEX_WAIT_SECONDS: u64 = 60;

impl CleanupServerSettings {
    /// How long a dictation waits for Codex.
    pub fn codex_wait(&self) -> std::time::Duration {
        std::time::Duration::from_secs(match self.codex_wait_seconds {
            0 => CODEX_WAIT_SECONDS,
            seconds => seconds,
        })
    }
}

/// The service that rewrites dictations.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CleanupRunsOn {
    /// The running OpenCode service, as without the Labs feature.
    #[default]
    Opencode,
    Openrouter,
    /// Any OpenAI-compatible server: LM Studio, Ollama, Groq, Gemini, OpenAI.
    Custom,
    /// A model Hex downloads, on the bundled llama.cpp engine.
    Local,
    /// The Codex CLI on this computer, on the person's ChatGPT plan.
    Codex,
    /// VibeHex: OpenAI's API, with the key the cloud speech model uses too.
    Openai,
}

/// The OpenAI model cleanup asks unless the person chose another: OpenAI's
/// most efficient text model as of December 2026.
pub const OPENAI_CLEANUP_MODEL: &str = "gpt-6-luna";

/// VibeHex: the cloud speech model's settings (OpenAI gpt-transcribe,
/// `transcription::cloud`). Its API key is never here: it sits in the OS
/// credential store with AI cleanup's (`dictation::cleanup_server::keys`).
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
pub struct CloudSpeechSettings {
    /// Send [`Self::prompt`] with the audio.
    pub prompt_on: bool,
    /// The recognition prompt: a short hint about what is said and how
    /// names are written, never instructions.
    pub prompt: String,
}

/// The recognition prompt's starting text: Russian speech about software
/// whose English names are written in Latin letters. It is in Russian
/// because OpenAI asks for a prompt in the language spoken.
pub const DEFAULT_RECOGNITION_PROMPT: &str = "Разговор о разработке программ. Названия продуктов и \
     термины пишутся по-английски, латиницей: Claude Code, Codex, GitHub, MCP, API, pull request.";

impl Default for CloudSpeechSettings {
    fn default() -> Self {
        Self {
            prompt_on: false,
            prompt: DEFAULT_RECOGNITION_PROMPT.into(),
        }
    }
}

impl Default for DictationProcessingSettings {
    fn default() -> Self {
        Self {
            default_mode: DictationMode {
                name: "Global".into(),
                ..Default::default()
            },
            modes: Vec::new(),
            server: CleanupServerSettings::default(),
        }
    }
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct DictationMode {
    pub name: String,
    pub applications: Vec<String>,
    pub browser_hosts: Vec<String>,
    pub replacements: Vec<TextReplacement>,
    pub transformations: Vec<String>,
    pub post_processing: DictationPostProcessing,
    /// The speech model and language this mode selects while it matches the
    /// foreground app (Labs › Switch model with app). None means don't switch.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speech: Option<KeyboardModelChoice>,
    /// Names heard and spelled here ahead of the shared vocabulary.
    #[serde(
        skip_serializing_if = "Vec::is_empty",
        serialize_with = "serialize_saved"
    )]
    pub vocabulary: Vec<VocabularyEntry>,
    /// Rewrite this mode's dictations into plain, neutral wording on this Mac
    /// (Labs › Neutral voice, macOS). Off for every existing mode.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub neutral_voice: bool,
    /// Restructure this mode's dictations into a short prompt for a coding
    /// agent on this Mac (Labs › Rewrite as a prompt, macOS). Off for every
    /// existing mode.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub prompt_rewrite: bool,
}

/// Persisted OpenCode rewrite settings for one mode.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
pub struct DictationPostProcessing {
    pub enabled: bool,
    pub prompt: String,
    /// Optional `provider/model` key from the OpenCode catalog.
    pub model: Option<String>,
    pub variant: Option<String>,
    pub deadline_seconds: u64,
    /// Dictations under this many words paste without the rewrite (Labs ›
    /// Paste short dictations fast). 0, every existing mode's
    /// value, always rewrites.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub skip_under_words: u32,
}

fn is_zero(words: &u32) -> bool {
    *words == 0
}

impl Default for DictationPostProcessing {
    fn default() -> Self {
        Self {
            enabled: false,
            prompt: "Rewrite the transcript into clear, natural text while preserving the speaker's intended meaning.".into(),
            model: None,
            variant: None,
            deadline_seconds: 30,
            skip_under_words: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::DictationMode;

    /// A mode saved before Labs › Neutral voice has no field, and loads with
    /// the stage off.
    #[test]
    fn a_mode_without_neutral_voice_loads_it_off() {
        let mode: DictationMode = serde_json::from_str(
            r#"{"name":"Chat","applications":["Slack"],"replacements":[],"transformations":[]}"#,
        )
        .unwrap();
        assert!(!mode.neutral_voice);
        assert!(!mode.prompt_rewrite);
    }

    #[test]
    fn a_mode_keeps_its_short_dictation_cutoff() {
        let mode: DictationMode = serde_json::from_str(
            r#"{"name":"Terminal","post_processing":{"enabled":true,"skip_under_words":30}}"#,
        )
        .unwrap();
        assert_eq!(mode.post_processing.skip_under_words, 30);
        let saved = serde_json::to_value(&mode).unwrap();
        assert_eq!(saved["post_processing"]["skip_under_words"], 30);
        let off = serde_json::to_value(DictationMode::default()).unwrap();
        assert!(off["post_processing"].get("skip_under_words").is_none());
    }

    #[test]
    fn a_mode_keeps_its_prompt_rewrite_choice() {
        let mode: DictationMode =
            serde_json::from_str(r#"{"name":"Terminal","prompt_rewrite":true}"#).unwrap();
        assert!(mode.prompt_rewrite);
        let saved = serde_json::to_value(&mode).unwrap();
        assert_eq!(saved["prompt_rewrite"], true);
        let off = serde_json::to_value(DictationMode::default()).unwrap();
        assert!(off.get("prompt_rewrite").is_none());
    }

    #[test]
    fn a_mode_keeps_its_neutral_voice_choice() {
        let mode: DictationMode =
            serde_json::from_str(r#"{"name":"Chat","neutral_voice":true}"#).unwrap();
        assert!(mode.neutral_voice);
        let saved = serde_json::to_value(&mode).unwrap();
        assert_eq!(saved["neutral_voice"], true);
    }

    /// An off mode writes no key, so an existing settings file isn't
    /// rewritten with `"neutral_voice": false`.
    #[test]
    fn an_off_mode_serializes_without_neutral_voice() {
        let saved = serde_json::to_value(DictationMode::default()).unwrap();
        assert!(saved.get("neutral_voice").is_none());
    }
}
