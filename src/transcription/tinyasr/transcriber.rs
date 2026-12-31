//! TinyASR as macOS's transcriber holds it.

use std::io::Read as _;

use color_eyre::eyre::{Result, WrapErr as _, eyre};
use tinyasr::{DEFAULT_BEAM, Files, Models, Transcription, Word, lid};

use super::{AUTO, chosen, engine_language, speaks};
use crate::dictation::vocabulary;
use crate::transcription::cjk_spacing;
use crate::transcription::models::{
    AUTO_LANGUAGE, TranscriptionSelection, is_installed, model_path, validate,
};
use crate::transcription::transcript::{Heard, Transcript, TranscriptSegment};

/// Silero VAD, which the engine cuts sentences with. It is not the speech
/// detector VibeHex downloads (a GGUF file this engine can't read), and is
/// small enough to ship, so a downloaded pack always runs.
const SILERO_VAD: &[u8] = include_bytes!("../../../resources/tinyasr/silero_vad.onnx.gz");

/// tinylid, the engine's spoken language detector, for Auto.
const TINYLID: &[u8] = include_bytes!("../../../resources/tinyasr/tinylid.bin.gz");

/// The fastest count on an M4 Pro; more threads were slower.
const THREADS: usize = 4;

pub struct TinyAsr {
    models: Models,
    selection: TranscriptionSelection,
    /// Loaded only for Auto.
    detector: Option<lid::Model>,
    /// The language the last Auto run was in.
    last_heard: Option<&'static str>,
}

impl TinyAsr {
    pub fn load(selection: &TranscriptionSelection) -> Result<Self> {
        let definition = validate(selection)?;
        if !is_installed(&definition, &selection.language) {
            return Err(eyre!("{} is not installed", definition.name));
        }
        let path = model_path(&definition)?;
        let packed =
            std::fs::read(&path).wrap_err_with(|| format!("could not read {}", path.display()))?;
        let vad = unzip(SILERO_VAD)?;
        let mut models = Models::load(Files {
            asr: &unzip(&packed)?,
            vad: &vad,
        })
        .map_err(|error| eyre!("could not load {}: {error}", definition.name))?;
        models.set_threads(THREADS);
        let detector = (selection.language == AUTO_LANGUAGE)
            .then(|| detector(&vad))
            .transpose()?;
        Ok(Self {
            models,
            selection: selection.clone(),
            detector,
            last_heard: None,
        })
    }

    pub fn selection(&self) -> &TranscriptionSelection {
        &self.selection
    }

    /// `samples` (16 kHz mono, any length) with each sentence and word timed.
    pub fn transcribe(&mut self, samples: &[f32]) -> Result<Transcript> {
        let language = self.language(samples);
        self.run(samples, &language)
    }

    /// [`Self::transcribe`]'s text, with the language Auto picked.
    pub fn transcribe_with_language(&mut self, samples: &[f32]) -> Result<Heard> {
        let language = self.language(samples);
        let text = self.run(samples, &language)?.text;
        let picked = self.selection.language == AUTO_LANGUAGE;
        Ok(Heard::new(text, picked.then_some(language)))
    }

    /// [`Self::transcribe`] in `language` for this run only. A language the
    /// loaded file lacks loads its own for the run.
    pub fn transcribe_in(&mut self, samples: &[f32], language: &str) -> Result<Transcript> {
        if language == self.selection.language {
            return self.transcribe(samples);
        }
        if language != AUTO_LANGUAGE && speaks(&self.selection.language, language) {
            return self.run(samples, language);
        }
        Self::load(&TranscriptionSelection {
            model: self.selection.model,
            language: language.to_owned(),
        })?
        .transcribe(samples)
    }

    /// The language a run of `samples` is in: the chosen one, or on Auto the
    /// one the detector hears. A dictation under Labs › Only my languages
    /// picks among those of [`AUTO`] the person chose.
    fn language(&mut self, samples: &[f32]) -> String {
        let Some(detector) = &self.detector else {
            return self.selection.language.clone();
        };
        let mine = vocabulary::dictating()
            .then(crate::labs::auto_languages)
            .flatten()
            .unwrap_or_default();
        let mut allowed: Vec<&'static str> = AUTO
            .iter()
            .copied()
            .filter(|code| mine.iter().any(|language| language == code))
            .collect();
        if allowed.is_empty() {
            allowed = AUTO.to_vec();
        }
        let guess = detector.detect(samples, &allowed);
        let language = chosen(
            guess
                .as_ref()
                .map(|(language, sure)| (language.as_str(), *sure)),
            &allowed,
            self.last_heard,
            &crate::desktop::i18n::preferred_language(),
        );
        tracing::info!(
            language,
            guess = guess.as_ref().map(|(language, _)| language.as_str()),
            sure = guess.as_ref().map(|(_, sure)| *sure),
            "TinyASR picked the language"
        );
        self.last_heard = Some(language);
        language.to_owned()
    }

    fn run(&self, samples: &[f32], language: &str) -> Result<Transcript> {
        let mut run = Transcription::new(&self.models, engine_language(language), DEFAULT_BEAM)
            .map_err(|error| eyre!("{error}"))?;
        if let Some((phrases, score)) = vocabulary::tinyasr_phrases() {
            let phrases: Vec<&str> = phrases.iter().map(String::as_str).collect();
            run.set_context_phrases(&phrases, score);
        }
        run.push(samples);
        run.finish();
        let mut transcript = Transcript::default();
        loop {
            if crate::transcription::gguf_session::job_cancel()
                .is_some_and(|cancel| cancel.is_cancelled())
            {
                return Err(eyre!("transcription was cancelled"));
            }
            let Some(sentence) = run.next() else { break };
            append(&mut transcript, &sentence);
        }
        settle_end(&mut transcript);
        vocabulary::correct_heard(&mut transcript, language);
        Ok(transcript)
    }
}

/// Adds one decoded sentence: a segment, its words, and its text.
fn append(transcript: &mut Transcript, sentence: &[Word]) {
    let (Some(first), Some(last)) = (sentence.first(), sentence.last()) else {
        return;
    };
    let text = cjk_spacing::tidy(&joined(sentence));
    if text.is_empty() {
        return;
    }
    transcript.text = if transcript.text.is_empty() {
        text.clone()
    } else {
        cjk_spacing::join_pieces([transcript.text.as_str(), text.as_str()])
    };
    transcript.segments.push(TranscriptSegment {
        start_ms: milliseconds(first.start),
        end_ms: milliseconds(last.end),
        text,
    });
    transcript
        .words
        .extend(sentence.iter().map(|word| TranscriptSegment {
            start_ms: milliseconds(word.start),
            end_ms: milliseconds(word.end),
            text: word.text.clone(),
        }));
}

/// Writes a full stop for the dots at the very end. The engine closes a clip
/// that stops right after its last word with "...", which in a dictation is
/// where the shortcut was let go, not a thought left open.
fn settle_end(transcript: &mut Transcript) {
    let ends = [
        Some(&mut transcript.text),
        transcript.segments.last_mut().map(|last| &mut last.text),
        transcript.words.last_mut().map(|last| &mut last.text),
    ];
    for text in ends.into_iter().flatten() {
        let said = text
            .strip_suffix("...")
            .or_else(|| text.strip_suffix('…'))
            .filter(|said| said.ends_with(char::is_alphanumeric));
        if let Some(said) = said {
            *text = format!("{said}.");
        }
    }
}

/// The words with a space before each that takes one: Chinese characters and
/// Khmer syllables come one by one and join.
fn joined(words: &[Word]) -> String {
    let mut text = String::new();
    for word in words {
        if !word.join && !text.is_empty() {
            text.push(' ');
        }
        text.push_str(&word.text);
    }
    text
}

fn milliseconds(seconds: f32) -> i64 {
    (f64::from(seconds.max(0.0)) * 1000.0).round() as i64
}

fn detector(vad: &[u8]) -> Result<lid::Model> {
    let mut model = lid::Model::from_bytes(&unzip(TINYLID)?)
        .map_err(|error| eyre!("could not load the language detector: {error}"))?;
    model
        .set_vad(vad)
        .map_err(|error| eyre!("could not load the language detector: {error}"))?;
    Ok(model)
}

fn unzip(packed: &[u8]) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    flate2::read::GzDecoder::new(packed)
        .read_to_end(&mut bytes)
        .wrap_err("could not unpack the model file")?;
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn word(text: &str, start: f32, end: f32, join: bool) -> Word {
        Word {
            text: text.into(),
            start,
            end,
            join,
        }
    }

    #[test]
    fn sentences_become_text_segments_and_timed_words() {
        let mut transcript = Transcript::default();
        append(
            &mut transcript,
            &[
                word("Привет,", 0.1, 0.5, false),
                word("мир.", 0.52, 0.9, false),
            ],
        );
        append(&mut transcript, &[]);
        append(&mut transcript, &[word("Да.", 2.0, 2.25, false)]);
        assert_eq!(transcript.text, "Привет, мир. Да.");
        let times: Vec<_> = transcript
            .segments
            .iter()
            .map(|segment| (segment.start_ms, segment.end_ms, segment.text.as_str()))
            .collect();
        assert_eq!(times, [(100, 900, "Привет, мир."), (2000, 2250, "Да.")]);
        assert_eq!(transcript.words.len(), 3);
        assert_eq!(transcript.words[1].text, "мир.");
    }

    #[test]
    fn dots_at_the_very_end_become_a_full_stop() {
        let mut transcript = Transcript::default();
        append(&mut transcript, &[word("Ну...", 0.0, 0.3, false)]);
        append(
            &mut transcript,
            &[
                word("запусти", 1.0, 1.4, false),
                word("тесты...", 1.5, 2.0, false),
            ],
        );
        settle_end(&mut transcript);
        assert_eq!(transcript.text, "Ну... запусти тесты.");
        assert_eq!(transcript.segments[1].text, "запусти тесты.");
        assert_eq!(transcript.words[2].text, "тесты.");
        settle_end(&mut transcript);
        assert_eq!(transcript.text, "Ну... запусти тесты.");
        settle_end(&mut Transcript::default());
    }

    #[test]
    fn characters_that_join_get_no_spaces() {
        let mut transcript = Transcript::default();
        append(
            &mut transcript,
            &[word("你", 0.0, 0.2, false), word("好。", 0.2, 0.4, true)],
        );
        append(&mut transcript, &[word("是。", 1.0, 1.2, false)]);
        assert_eq!(transcript.text, "你好。是。");
    }

    #[test]
    fn the_shipped_detectors_load() {
        let vad = unzip(SILERO_VAD).unwrap();
        let model = detector(&vad).unwrap();
        // A second of silence holds no speech to judge.
        assert_eq!(model.detect(&[0.0; 16_000], AUTO), None);
    }
}
