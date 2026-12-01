//! VibeHex: `hex settings` keys for the cloud speech model (OpenAI
//! gpt-transcribe, `transcription::cloud`) and AI cleanup on OpenAI. Their
//! shared API key is `openai_api_key` (`API_KEYS`), which shows only set or
//! unset.

use super::{Key, Kind, key};

pub(super) const CLOUD_KEYS: &[Key] = &[
    key(
        "cloud_speech.prompt_on",
        Kind::Bool,
        "With the cloud speech model (transcription.model openai_gpt_transcribe), send cloud_speech.prompt to OpenAI with the audio",
    ),
    key(
        "cloud_speech.prompt",
        Kind::Text,
        "The recognition prompt: a short hint about what you talk about and how names are spelled, not instructions, sent with the audio while cloud_speech.prompt_on is on",
    ),
    key(
        "dictation_processing.server.openai_model",
        Kind::Text,
        "The OpenAI model dictation cleanup uses (runs_on openai), such as gpt-6-luna; empty for gpt-6-luna",
    ),
];

#[cfg(test)]
mod tests {
    use crate::app_settings::{AppSettings, CleanupRunsOn};
    use crate::control::settings::{ShortcutRules, apply, get, list, set_api_key};

    fn rules() -> ShortcutRules {
        ShortcutRules {
            key_named: |name| Err(format!("no key {name}")),
            rule: |_, _| Ok(()),
        }
    }

    #[test]
    fn the_recognition_prompt_and_the_openai_model_are_settings() {
        let settings = AppSettings::default();
        assert!(!settings.cloud_speech.prompt_on);
        assert!(settings.cloud_speech.prompt.contains("Claude Code"));
        let on = apply(&settings, "cloud_speech.prompt_on", "true", &rules()).unwrap();
        assert!(on.settings.cloud_speech.prompt_on);
        let prompt = apply(
            &on.settings,
            "cloud_speech.prompt",
            "Calls about invoices",
            &rules(),
        )
        .unwrap();
        assert_eq!(prompt.settings.cloud_speech.prompt, "Calls about invoices");
        let mut lab = prompt.settings.clone();
        lab.labs.ai_cleanup_server = true;
        let openai = apply(
            &lab,
            "dictation_processing.server.runs_on",
            "openai",
            &rules(),
        )
        .unwrap();
        assert_eq!(
            openai.settings.dictation_processing.server.runs_on,
            CleanupRunsOn::Openai
        );
        let model = apply(
            &openai.settings,
            "dictation_processing.server.openai_model",
            "gpt-6.1-terra",
            &rules(),
        )
        .unwrap();
        assert_eq!(
            model.settings.dictation_processing.server.openai_model,
            "gpt-6.1-terra"
        );
    }

    #[test]
    fn the_openai_key_is_saved_apart_and_only_said_to_be_set() {
        let key = "sk-proj-cloud-key-never-shown-0123456789";
        let settings = AppSettings::default();
        let unset = get(&settings, "openai_api_key").unwrap();
        assert_eq!(unset[0].value, "unset");
        assert!(set_api_key("openai_api_key", key).unwrap().is_ok());
        let set = get(&settings, "openai_api_key").unwrap();
        assert_eq!(set[0].value, "set");
        assert!(crate::transcription::cloud::key_saved());
        let listed = serde_json::to_string(&list(&settings)).unwrap();
        assert!(!listed.contains(key));
        assert!(!serde_json::to_string(&settings).unwrap().contains(key));
        assert!(!format!("{settings:?}").contains(key));
        assert!(set_api_key("openai_api_key", "none").unwrap().is_ok());
        assert_eq!(get(&settings, "openai_api_key").unwrap()[0].value, "unset");
    }
}
