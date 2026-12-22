//! VibeHex: the cloud model as macOS's transcriber holds it, and the local
//! model a failed request falls back on.

use color_eyre::eyre::Result;

use super::{FellBack, Hints, hints, key, or_local, transcribe};
use crate::dictation::cleanup_server::OPENAI_URL;
use crate::transcription::Transcriber;
use crate::transcription::models::{
    TranscriptionModelId, TranscriptionSelection, definition, is_ready, picker_models, validate,
};
use crate::transcription::transcript::Transcript;

/// OpenAI's gpt-transcribe for one selection. It holds no weights; after a
/// failed request it holds the local model that stood in, until a request
/// works again.
pub struct CloudTranscriber {
    selection: TranscriptionSelection,
    /// Where requests go: OpenAI's API, or a test's server.
    base: String,
    fallback: Option<(TranscriptionSelection, Box<Transcriber>)>,
    /// Why the last clip fell back, until it is taken.
    fell_back: Option<FellBack>,
}

impl CloudTranscriber {
    /// Never fails for want of a key: a run without one falls back as any
    /// failed request does, and says the key is missing.
    pub fn load(selection: &TranscriptionSelection) -> Result<Self> {
        validate(selection)?;
        Ok(Self {
            selection: selection.clone(),
            base: OPENAI_URL.into(),
            fallback: None,
            fell_back: None,
        })
    }

    pub fn matches_selection(&self, selection: &TranscriptionSelection) -> bool {
        self.selection == *selection
    }

    pub fn transcribe(&mut self, samples: Vec<f32>) -> Result<String> {
        let hints = hints(&self.selection);
        let cloud = self.cloud(&samples, &hints);
        self.settle(cloud, |model| model.transcribe(samples))
    }

    /// The clip's text as one untimed transcript: OpenAI gives no times
    /// here, so a meeting or Files keeps each chunk's text over the chunk.
    pub fn transcribe_segments(&mut self, samples: Vec<f32>) -> Result<Transcript> {
        let hints = hints(&self.selection);
        let cloud = self.cloud(&samples, &hints).map(|text| Transcript {
            text,
            ..Default::default()
        });
        self.settle(cloud, |model| model.transcribe_segments(samples))
    }

    /// [`Self::transcribe_segments`] in `language` for this run only; the
    /// local model standing in is asked for it too.
    pub fn transcribe_segments_in(
        &mut self,
        samples: Vec<f32>,
        language: &str,
    ) -> Result<Transcript> {
        let saved = std::mem::replace(&mut self.selection.language, language.to_owned());
        let hints = hints(&self.selection);
        let cloud = self.cloud(&samples, &hints).map(|text| Transcript {
            text,
            ..Default::default()
        });
        let result = self.settle(cloud, |model| {
            model.transcribe_segments_in(samples, language)
        });
        self.selection.language = saved;
        result
    }

    /// Why the last clip was transcribed by a local model, once.
    pub fn take_fell_back(&mut self) -> Option<FellBack> {
        self.fell_back.take()
    }

    fn cloud(&self, samples: &[f32], hints: &Hints) -> Result<String> {
        key().and_then(|key| transcribe(&self.base, &key, samples, hints))
    }

    fn settle<T>(
        &mut self,
        cloud: Result<T>,
        local: impl FnOnce(&mut Transcriber) -> Result<T>,
    ) -> Result<T> {
        if cloud.is_ok() {
            // Working again: the stand-in's memory goes back.
            self.fallback = None;
        }
        let language = self.selection.language.clone();
        let (result, fell_back) = or_local(cloud, || self.local(&language, local))?;
        self.fell_back = fell_back;
        Ok(result)
    }

    /// `run` on the local model standing in, loaded first if it isn't, with
    /// its name; `None` when no local model is downloaded.
    fn local<T>(
        &mut self,
        language: &str,
        run: impl FnOnce(&mut Transcriber) -> Result<T>,
    ) -> Option<Result<(T, String)>> {
        if self.fallback.is_none() {
            let selection = local_selection(language)?;
            match Transcriber::load_selection(&selection) {
                Ok(model) => self.fallback = Some((selection, Box::new(model))),
                Err(error) => return Some(Err(error)),
            }
        }
        let (selection, model) = self.fallback.as_mut()?;
        let name = definition(selection.model).name.to_string();
        Some(run(model).map(|result| (result, name)))
    }
}

/// The downloaded local model to stand in for the cloud: a recent choice
/// first, then the picker's order for `language`; one that speaks
/// `language` before one that doesn't.
fn local_selection(language: &str) -> Option<TranscriptionSelection> {
    let recents = crate::app_settings::AppSettings::read()
        .map(|settings| settings.transcription_recents)
        .unwrap_or_default();
    let candidates = candidates(
        &recents,
        picker_models(language).iter().map(|(model, _)| model.id),
    );
    for speaks in [true, false] {
        for &id in &candidates {
            let model = definition(id);
            if !model.runtime.is_gguf()
                || !model.available()
                || (speaks && !model.supports_language(language))
            {
                continue;
            }
            let selection = TranscriptionSelection {
                model: id,
                language: model.language_for(language).to_owned(),
            };
            if is_ready(&model, &selection.language) {
                return Some(selection);
            }
        }
    }
    None
}

/// The models to try, in order: the recent choices newest first (the saved
/// list runs oldest to newest), then `picked`, the picker's order.
fn candidates(
    recents: &[TranscriptionSelection],
    picked: impl Iterator<Item = TranscriptionModelId>,
) -> Vec<TranscriptionModelId> {
    recents
        .iter()
        .rev()
        .map(|recent| recent.model)
        .chain(picked)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_newest_recent_choice_stands_in_first() {
        let recent = |model| TranscriptionSelection {
            model,
            language: "ru".into(),
        };
        let recents = [
            recent(TranscriptionModelId::GigaAmV3),
            recent(TranscriptionModelId::ParakeetV3),
            recent(TranscriptionModelId::OpenAiTranscribe),
        ];
        let order = candidates(
            &recents,
            [TranscriptionModelId::WhisperLargeV3Turbo].into_iter(),
        );
        assert_eq!(
            order,
            [
                TranscriptionModelId::OpenAiTranscribe,
                TranscriptionModelId::ParakeetV3,
                TranscriptionModelId::GigaAmV3,
                TranscriptionModelId::WhisperLargeV3Turbo,
            ]
        );
    }

    #[test]
    fn with_no_model_downloaded_nothing_stands_in() {
        // Tests see an empty support folder: no model is downloaded.
        assert_eq!(local_selection("en"), None);
        assert_eq!(local_selection("ru"), None);
    }

    #[test]
    fn the_cloud_model_loads_without_a_key_and_matches_its_selection() {
        let selection = TranscriptionSelection {
            model: crate::transcription::models::TranscriptionModelId::OpenAiTranscribe,
            language: "ru".into(),
        };
        let mut model = CloudTranscriber::load(&selection).unwrap();
        assert!(model.matches_selection(&selection));
        assert!(!model.matches_selection(&TranscriptionSelection {
            language: "en".into(),
            ..selection.clone()
        }));
        // No key and no local model: the run fails and says why.
        let error = model.transcribe(vec![0.0; 16_000]).unwrap_err().to_string();
        assert!(error.contains("add your OpenAI API key"), "{error}");
        assert!(error.contains("no speech model is downloaded"), "{error}");
        assert_eq!(model.take_fell_back(), None);
    }
}
