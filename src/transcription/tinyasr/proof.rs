//! TinyASR through the app's own download, engine, and vocabulary, on real
//! clips. `HEX_TINYASR_PROOF` is `language=path.wav;…` (16 kHz mono); the files
//! are downloaded into `HEX_APPLICATION_SUPPORT_DIR`.

use std::sync::atomic::{AtomicBool, AtomicU64};

use super::*;
use crate::dictation::vocabulary::{self, VocabularyBoost, VocabularyEntry};
use crate::transcription::Transcriber;
use crate::transcription::models::{self, TranscriptionSelection, is_ready};

#[test]
#[ignore = "downloads TinyASR; set HEX_TINYASR_PROOF and HEX_APPLICATION_SUPPORT_DIR"]
fn downloaded_packs_transcribe_with_and_without_the_vocabulary() {
    let cases = std::env::var("HEX_TINYASR_PROOF").unwrap();
    assert!(std::env::var_os("HEX_APPLICATION_SUPPORT_DIR").is_some());
    for case in cases.split(';').filter(|case| !case.is_empty()) {
        let (language, path) = case.split_once('=').unwrap();
        let selection = TranscriptionSelection {
            model: TranscriptionModelId::TinyAsr,
            language: language.into(),
        };
        let model = models::definition(selection.model);
        if !is_ready(&model, language) {
            let pack = models::validate(&selection).unwrap();
            models::download_with_progress(&pack, &AtomicBool::new(false), &AtomicU64::new(0))
                .unwrap();
        }
        assert!(is_ready(&model, language));
        let samples: Vec<f32> = hound::WavReader::open(path)
            .unwrap()
            .samples::<i16>()
            .map(|sample| f32::from(sample.unwrap()) / 32_768.0)
            .collect();
        let mut transcriber = Transcriber::load_selection(&selection).unwrap();
        for terms in [&[][..], &["Production", "pull request", "GitHub"][..]] {
            let entries: Vec<_> = terms
                .iter()
                .map(|term| VocabularyEntry {
                    term: (*term).into(),
                    sounds_like: Vec::new(),
                })
                .collect();
            vocabulary::apply(&entries, VocabularyBoost::Normal);
            let started = std::time::Instant::now();
            let heard = vocabulary::for_capture(&[], || {
                transcriber.transcribe_with_language(samples.clone())
            })
            .unwrap();
            println!(
                "{language} {path} {} terms {:?}: {heard:?}",
                terms.len(),
                started.elapsed()
            );
        }
        let timed = transcriber.transcribe_segments(samples).unwrap();
        println!("  timed: {:?}", timed.segments);
        assert!(!timed.text.is_empty());
    }
}
