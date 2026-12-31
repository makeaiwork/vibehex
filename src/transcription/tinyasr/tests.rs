use std::collections::HashSet;

use super::*;
use crate::transcription::models::{
    self, LANGUAGES as LISTED, TranscriptionSelection, VocabularyUse, definition, language_name,
};

fn tinyasr() -> ModelRef {
    definition(TranscriptionModelId::TinyAsr)
}

fn file(model: &ModelDefinition) -> String {
    model.runtime.artifact().unwrap().filename.to_string()
}

#[test]
fn every_language_has_one_file_and_a_name() {
    let packed: Vec<&str> = PACKS
        .iter()
        .flat_map(|pack| pack.languages.iter().copied())
        .collect();
    assert_eq!(packed, LANGUAGES);
    assert_eq!(packed.iter().collect::<HashSet<_>>().len(), packed.len());
    for language in packed {
        assert!(models::is_known_language(language), "{language}");
        assert_ne!(language_name(language), language, "a name in Settings");
    }
    let stored: HashSet<&str> = PACKS
        .iter()
        .map(|pack| pack.artifact.local_name())
        .collect();
    assert_eq!(stored.len(), PACKS.len(), "the models folder is flat");
}

#[test]
fn the_language_picks_the_file_and_its_size() {
    for (language, file_name) in [
        ("auto", "en-ru-uk.tzf.gz"),
        ("ru", "en-ru-uk.tzf.gz"),
        ("en", "models/en-ru-uk.tzf.gz"),
        ("uk", "models/en-ru-uk.tzf.gz"),
        ("es", "models/en-es-it-pt.tzf.gz"),
        ("ja", "models/ja.tzf.gz"),
    ] {
        let selection = TranscriptionSelection {
            model: TranscriptionModelId::TinyAsr,
            language: language.into(),
        };
        assert_eq!(file(&models::validate(&selection).unwrap()), file_name);
        assert_eq!(file(&models::definition_for(&selection)), file_name);
        let listed = models::picker_models(language)
            .into_iter()
            .find(|(model, _)| model.id == TranscriptionModelId::TinyAsr)
            .unwrap();
        assert_eq!(file(&listed.0), file_name);
    }
    assert_eq!(for_language(tinyasr(), "ru").size_label(), "33 MB");
    assert_eq!(for_language(tinyasr(), "ja").size_label(), "38 MB");
    // Other models are handed back as they are.
    let whisper = definition(TranscriptionModelId::WhisperLargeV3Turbo);
    assert_eq!(
        for_language(whisper, "ja").id,
        TranscriptionModelId::WhisperLargeV3Turbo
    );
}

#[test]
fn one_languages_file_does_not_make_another_ready_and_delete_takes_all() {
    let folder = std::env::temp_dir().join(format!("hex-tinyasr-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    models::set_test_models_dir(Some(folder.clone()));
    let model = tinyasr();
    let russian = for_language(tinyasr(), "ru");
    let path = models::model_path(&russian).unwrap();
    // The installed check compares sizes: a sparse file is enough.
    std::fs::File::create(&path)
        .unwrap()
        .set_len(russian.download_bytes().unwrap())
        .unwrap();
    for language in ["ru", "auto"] {
        assert!(models::is_installed(&model, language), "{language}");
        assert!(!models::is_ready(&model, language), "not checked yet");
    }
    models::write_verification_receipt(&path, &russian).unwrap();
    assert!(models::is_ready(&model, "auto"));
    for language in ["en", "uk", "ja"] {
        assert!(!models::is_installed(&model, language), "{language}");
        assert!(!models::is_ready(&model, language), "{language}");
    }
    let japanese = models::model_path(&for_language(tinyasr(), "ja")).unwrap();
    std::fs::write(&japanese, b"x").unwrap();
    let paths: Vec<_> = every_pack()
        .iter()
        .map(|pack| models::model_path(pack).unwrap())
        .filter(|path| path.exists())
        .collect();
    assert_eq!(paths.len(), 2, "both are among what Delete goes through");
    models::set_test_models_dir(None);
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn auto_picks_among_one_files_languages() {
    let model = tinyasr();
    assert!(AUTO.iter().all(|language| speaks("auto", language)));
    assert!(speaks("en", "ru") && speaks("es", "it") && !speaks("ru", "ja"));
    assert_eq!(model.auto_language_choices(), AUTO);
    assert!(model.supports_language("auto") && model.reports_language());
    assert_eq!(model.vocabulary_use(), VocabularyUse::Bias);
    assert!(
        LISTED
            .iter()
            .filter(|(code, _)| model.supports_language(code))
            .count()
            > 35
    );
}

#[test]
fn a_doubtful_ukrainian_guess_is_russian_until_ukrainian_was_heard() {
    assert_eq!(chosen(Some(("uk", 0.6)), AUTO, None, "en"), "ru");
    assert_eq!(chosen(Some(("uk", 0.9)), AUTO, None, "en"), "uk");
    assert_eq!(chosen(Some(("uk", 0.6)), AUTO, Some("uk"), "en"), "uk");
    assert_eq!(chosen(Some(("en", 0.4)), AUTO, Some("ru"), "ru"), "en");
    // Without Russian among them there is nothing to doubt.
    assert_eq!(chosen(Some(("uk", 0.5)), &["en", "uk"], None, "en"), "uk");
}

#[test]
fn too_little_speech_keeps_the_last_language_then_the_computers() {
    assert_eq!(chosen(None, AUTO, Some("ru"), "en"), "ru");
    assert_eq!(chosen(None, AUTO, None, "uk"), "uk");
    assert_eq!(chosen(None, AUTO, None, "de"), "en");
    assert_eq!(chosen(None, &["ru"], Some("en"), "en"), "ru");
}

#[test]
fn variants_the_engine_would_not_pick_by_a_plain_code_are_named() {
    assert_eq!(engine_language("nn"), "no-Nynorsk");
    assert_eq!(engine_language("ru"), "ru");
}

#[test]
fn the_notices_name_the_pinned_files() {
    let notices = include_str!("../../../THIRD_PARTY_NOTICES.md");
    for pack in PACKS {
        let (repository, revision) = (pack.artifact.repository, pack.artifact.revision);
        assert!(notices.contains(&format!(
            "https://huggingface.co/{repository}/tree/{revision}"
        )));
    }
}

#[test]
fn a_full_vocabulary_is_read_with_a_spelling_each() {
    use crate::dictation::vocabulary::{MAX_ENTRIES, VocabularyEntry};
    let list = |spellings: usize| -> Vec<VocabularyEntry> {
        (0..MAX_ENTRIES)
            .map(|n| VocabularyEntry {
                term: format!("Term {n}"),
                sounds_like: vec!["turm".into(); spellings],
            })
            .collect()
    };
    let model = tinyasr();
    assert_eq!(model.vocabulary_terms_read(&list(1)), MAX_ENTRIES);
    assert_eq!(model.vocabulary_terms_read(&list(3)), 250);
}
