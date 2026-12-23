//! VibeHex: a dictation the cloud speech model couldn't transcribe, with no
//! local model to stand in, kept in History instead of lost (the owner's
//! decision of 2026-12-01).
//!
//! While the cloud model runs, the dictation holds its audio in memory
//! ([`Pending`]). When the run fails, its entry is recorded with no text,
//! the failure as its reason (`HistoryRead::untranscribed`), and its audio
//! in `history-audio/` whether or not Labs › Keep recordings is on; the HUD
//! notice says the recording is kept. That audio is written before the
//! notice shows, not queued for the history worker, since it may be the only
//! copy of what was said. History's Transcribe again runs it
//! through the speech model chosen then ([`transcribe`]) and fills in its
//! text ([`History::fill_in`]), never pasting it; from then on its audio
//! follows Keep recordings like any entry's. Until then the recordings'
//! size and count limits pass it by, Paste last and the stats skip it (no text), and
//! Assistant never reads it as something said ([`transcribed_snapshot`]).
//! It leaves History as any entry does: Delete, Clear all, or retention.
//! Only macOS's dictation runs the cloud model, so only it keeps one.

#![cfg_attr(not(target_os = "macos"), allow(dead_code))]

use std::io;
use std::path::Path;

use super::read::HistoryRead;
use super::{
    History, HistoryDraft, HistoryEntry, HistoryKind, HistoryStore, MAX_LABEL_BYTES,
    MAX_TEXT_BYTES, Recording, Transcript, now_ms, truncated,
};
use crate::transcription::models::{ModelRuntime, TranscriptionSelection, definition};

/// A cloud dictation's audio, and what its entry would need, held until its
/// run ends.
#[derive(Debug)]
pub struct Pending {
    recording: Recording,
    application: Option<String>,
    audio_ms: u64,
    /// The speech model that failed.
    model: String,
}

impl Pending {
    /// For a dictation of `selection`: `Some` only for the cloud model, the
    /// one whose failure leaves a dictation with no text.
    pub fn of(
        selection: &TranscriptionSelection,
        samples: &[f32],
        application: Option<String>,
        audio_ms: u64,
    ) -> Option<Self> {
        let model = definition(selection.model);
        (matches!(model.runtime, ModelRuntime::Cloud) && !samples.is_empty()).then(|| Self {
            recording: Recording::untranscribed(samples),
            application,
            audio_ms,
            model: model.name.to_string(),
        })
    }

    /// Keeps the dictation in History as a `kind` entry with no text when
    /// `error` is the cloud model's failure. Returns the message to show:
    /// `error`, saying the recording is kept when it was.
    pub fn keep(
        self,
        kind: Option<HistoryKind>,
        error: String,
        history: Option<&History>,
    ) -> String {
        if !error.contains(crate::transcription::cloud::FAILURE) {
            return error;
        }
        let (Some(kind), Some(history)) = (kind, history) else {
            return error;
        };
        let draft = HistoryDraft {
            kind,
            raw_text: String::new(),
            final_text: String::new(),
            ocr_prompt: None,
            application: self.application,
            processing: None,
            audio_ms: self.audio_ms,
            inference_ms: 0,
            total_ms: 0,
            recording: Some(self.recording),
            model: Some(self.model),
            read: Some(HistoryRead {
                untranscribed: Some(error.clone()),
                ..HistoryRead::default()
            }),
        };
        match history.record(draft) {
            Ok(Some(id)) => {
                // Its audio is on disk now; its entry goes there too, so a
                // crash before the history worker's next save loses neither.
                history.flush();
                if history.recording_path(id).is_some() {
                    kept(&error)
                } else {
                    error
                }
            }
            // History is off: nothing is kept.
            Ok(None) => error,
            Err(failed) => {
                tracing::warn!(error = %failed, "could not keep the untranscribed dictation");
                error
            }
        }
    }
}

/// `error`, saying the recording is kept in History.
pub fn kept(error: &str) -> String {
    format!(
        "{}. {}",
        error.trim_end().trim_end_matches('.'),
        crate::desktop::i18n::tr("The recording is kept in History.")
    )
}

/// Whether `draft` is a dictation kept with no text.
pub(super) fn is_draft(draft: &HistoryDraft) -> bool {
    draft
        .read
        .as_ref()
        .is_some_and(|read| read.untranscribed.is_some())
}

impl HistoryEntry {
    /// Why this dictation has no text yet, when it has none because its
    /// speech model failed.
    pub fn untranscribed(&self) -> Option<&str> {
        self.read.as_ref()?.untranscribed.as_deref()
    }

    pub fn is_untranscribed(&self) -> bool {
        self.untranscribed().is_some()
    }

    /// `transcript` becomes the text of a dictation kept with none. Its
    /// audio goes unless `keep_audio` (Labs › Keep recordings). False when
    /// it already had text.
    pub fn fill_in(&mut self, transcript: Transcript, keep_audio: bool, now_ms: u64) -> bool {
        let Some(read) = self.read.take() else {
            return false;
        };
        if read.untranscribed.is_none() {
            self.read = Some(read);
            return false;
        }
        self.read = HistoryRead {
            untranscribed: None,
            ..read
        }
        .kept();
        let text = truncated(transcript.text.trim(), MAX_TEXT_BYTES);
        self.raw_text = text.clone();
        self.final_text = text;
        let label = |label: Option<String>| label.map(|label| truncated(&label, MAX_LABEL_BYTES));
        self.model = label(transcript.model);
        self.language = label(transcript.language);
        self.text_ms = Some(now_ms);
        if !keep_audio {
            // The next save deletes the file (`recordings::sweep`).
            self.recording_bytes = 0;
        }
        true
    }
}

impl HistoryStore {
    /// Fills in entry `id`'s text, kept with none ([`HistoryEntry::fill_in`]).
    /// Returns whether it was such an entry.
    pub fn fill_in(
        &mut self,
        id: u64,
        transcript: Transcript,
        keep_audio: bool,
        now_ms: u64,
    ) -> io::Result<bool> {
        self.change(id, |entry| entry.fill_in(transcript, keep_audio, now_ms))
    }
}

impl History {
    /// Fills in entry `id`'s text, kept with none ([`HistoryStore::fill_in`]).
    pub fn fill_in(&self, id: u64, transcript: Transcript, keep_audio: bool) -> io::Result<bool> {
        self.synced().fill_in(id, transcript, keep_audio, now_ms())
    }
}

/// The retained entries at `path` that hold text: everything Assistant and
/// the dictation's own lookups read as something said.
pub fn transcribed_snapshot(path: &Path) -> io::Result<Vec<HistoryEntry>> {
    let mut entries = super::read_snapshot(path)?;
    entries.retain(|entry| !entry.is_untranscribed());
    Ok(entries)
}

/// The recording at `path` transcribed by `selection`, for Transcribe again
/// on a dictation kept with no text, with the model that made the text. The
/// cloud model runs as a dictation does: when it fails, a downloaded local
/// model stands in and the model line says so. Blocks; call it off the UI
/// thread.
pub fn transcribe(path: &Path, selection: TranscriptionSelection) -> Result<Transcript, String> {
    let name = definition(selection.model).name.to_string();
    #[cfg(target_os = "macos")]
    if matches!(definition(selection.model).runtime, ModelRuntime::Cloud) {
        let file = std::fs::File::open(path).map_err(|_| "The recording is gone.".to_string())?;
        let clip = crate::transcription::service::AudioClip::decode_wav(io::BufReader::new(file))
            .map_err(|_| "The recording could not be read.".to_string())?;
        let mut model = crate::transcription::cloud::CloudTranscriber::load(&selection)
            .map_err(|error| format!("{error:#}"))?;
        let text = model
            .transcribe(clip.samples)
            .map_err(|error| format!("{error:#}"))?;
        let model = model
            .take_fell_back()
            .map_or(name, |fell_back| fell_back.history_label());
        return Ok(Transcript {
            text: text.trim().to_owned(),
            model: Some(model),
            language: None,
        });
    }
    super::recordings::retranscribe(path, selection).map(|text| Transcript {
        text,
        model: Some(name),
        language: None,
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::history::{HistoryRetention, recordings};
    use crate::transcription::models::TranscriptionModelId;

    fn cloud() -> TranscriptionSelection {
        TranscriptionSelection {
            model: TranscriptionModelId::OpenAiTranscribe,
            language: "en".into(),
        }
    }

    fn failure() -> String {
        format!(
            "{} (HTTP 429: quota), and no speech model is downloaded to use instead",
            crate::transcription::cloud::FAILURE
        )
    }

    fn history(name: &str) -> (std::path::PathBuf, History) {
        let directory = std::env::temp_dir().join(format!(
            "hex-untranscribed-{}-{name}-{}",
            std::process::id(),
            now_ms()
        ));
        let path = directory.join("history.json");
        let store = HistoryStore::open(path, HistoryRetention::Week, now_ms());
        (directory, History::new(store))
    }

    fn newest(history: &History) -> HistoryEntry {
        history.synced().entries().next().cloned().unwrap()
    }

    #[test]
    fn only_the_cloud_model_holds_its_audio_for_history() {
        let samples = vec![0.1; 16_000];
        assert!(Pending::of(&cloud(), &samples, None, 1_000).is_some());
        let local = TranscriptionSelection {
            model: TranscriptionModelId::ParakeetV3,
            language: "en".into(),
        };
        assert!(Pending::of(&local, &samples, None, 1_000).is_none());
        assert!(Pending::of(&cloud(), &[], None, 0).is_none());
    }

    #[test]
    fn a_failed_cloud_dictation_is_kept_with_its_audio_and_no_text() {
        // Labs › Keep recordings stays off: the audio is kept anyway.
        crate::labs::apply(&crate::app_settings::LabsSettings::default());
        let (directory, history) = history("kept");
        let pending = Pending::of(&cloud(), &[0.1; 16_000], Some("Slack".into()), 1_000);
        let shown = pending
            .unwrap()
            .keep(Some(HistoryKind::Dictation), failure(), Some(&history));
        assert!(shown.starts_with(&failure()), "{shown}");
        assert!(
            shown.ends_with("The recording is kept in History."),
            "{shown}"
        );
        let entry = newest(&history);
        assert_eq!(entry.untranscribed(), Some(failure().as_str()));
        assert_eq!(entry.final_text, "");
        assert_eq!(entry.application.as_deref(), Some("Slack"));
        assert_eq!(entry.model.as_deref(), Some("OpenAI gpt-transcribe"));
        assert!(entry.has_recording());
        let wav = history.recording_path(entry.id).unwrap();
        assert!(wav.is_file());
        // Paste last never offers it.
        assert!(history.recent(10).is_empty());
        // Assistant's reads skip it.
        let saved = directory.join("history.json");
        assert_eq!(crate::history::read_snapshot(&saved).unwrap().len(), 1);
        assert!(transcribed_snapshot(&saved).unwrap().is_empty());

        // Transcribe again fills it in; with Keep recordings off the audio goes.
        let filled = Transcript {
            text: " The deploy failed. ".into(),
            model: Some("OpenAI gpt-transcribe".into()),
            language: None,
        };
        assert!(history.fill_in(entry.id, filled.clone(), false).unwrap());
        let entry = newest(&history);
        assert!(!entry.is_untranscribed());
        assert_eq!(entry.final_text, "The deploy failed.");
        assert_eq!(entry.raw_text, "The deploy failed.");
        assert!(entry.versions.is_empty(), "no blank version is kept");
        assert!(entry.read.is_none());
        assert!(!entry.has_recording());
        history.flush();
        assert!(
            !wav.exists(),
            "the audio follows Keep recordings once transcribed"
        );
        assert_eq!(history.recent(10).len(), 1);
        // An entry with text is never filled in again.
        assert!(!history.fill_in(entry.id, filled, false).unwrap());
        let _ = std::fs::remove_dir_all(directory);
    }

    /// The history worker's queue drops a clip over its cap; this one is the
    /// only copy, so it is on disk by the time the notice says it is kept.
    #[test]
    fn audio_over_the_history_queues_cap_is_written_at_once() {
        let (directory, history) = history("over-cap");
        history.synced().deferred.audio_cap = Some(1);
        let pending = Pending::of(&cloud(), &[0.1; 16_000], None, 1_000).unwrap();
        let shown = pending.keep(Some(HistoryKind::Dictation), failure(), Some(&history));
        assert_eq!(shown, kept(&failure()));
        let entry = newest(&history);
        let wav = history.recording_path(entry.id).unwrap();
        // The WAV's header, and 16-bit samples.
        assert_eq!(std::fs::metadata(&wav).unwrap().len(), 44 + 32_000);
        assert_eq!(entry.recording_bytes, 44 + 32_000);
        let _ = std::fs::remove_dir_all(directory);
    }

    /// Recorded straight through the store, with no flush after it.
    #[test]
    fn an_untranscribed_recording_never_waits_in_the_queue() {
        let (directory, history) = history("not-queued");
        let id = {
            let mut store = history.synced();
            store.deferred.audio_cap = Some(1);
            let draft = HistoryDraft {
                kind: HistoryKind::Dictation,
                raw_text: String::new(),
                final_text: String::new(),
                ocr_prompt: None,
                application: None,
                processing: None,
                audio_ms: 1_000,
                inference_ms: 0,
                total_ms: 0,
                recording: Some(recordings::Recording::from_samples(vec![0.1; 16_000])),
                model: None,
                read: Some(HistoryRead {
                    untranscribed: Some(failure()),
                    ..HistoryRead::default()
                }),
            };
            let id = store.record(draft, now_ms()).unwrap().unwrap();
            assert!(!store.deferred.recording_pending(id));
            assert!(store.recording_path(id).unwrap().is_file());
            id
        };
        history.flush();
        assert!(history.recording_path(id).unwrap().is_file());
        let _ = std::fs::remove_dir_all(directory);
    }

    #[test]
    fn with_keep_recordings_on_a_transcribed_entry_keeps_its_audio() {
        let (directory, history) = history("keep-on");
        let pending = Pending::of(&cloud(), &[0.1; 16_000], None, 1_000).unwrap();
        pending.keep(Some(HistoryKind::Raw), failure(), Some(&history));
        let entry = newest(&history);
        assert_eq!(entry.kind, HistoryKind::Raw);
        let transcript = Transcript {
            text: "Hello.".into(),
            model: Some("Parakeet v3, in place of OpenAI: no internet".into()),
            language: None,
        };
        assert!(history.fill_in(entry.id, transcript, true).unwrap());
        let entry = newest(&history);
        assert!(entry.has_recording());
        assert_eq!(
            entry.model.as_deref(),
            Some("Parakeet v3, in place of OpenAI: no internet")
        );
        let _ = std::fs::remove_dir_all(directory);
    }

    #[test]
    fn only_the_cloud_failure_is_kept_and_never_without_history() {
        let (directory, history) = history("not-kept");
        let pending = || Pending::of(&cloud(), &[0.1; 16_000], None, 1_000).unwrap();
        // Another failure (a refused paste, a cancel) keeps nothing.
        let other = pending().keep(
            Some(HistoryKind::Dictation),
            "dictation worker is unavailable".into(),
            Some(&history),
        );
        assert_eq!(other, "dictation worker is unavailable");
        // The local API's service target and a missing store keep nothing.
        assert_eq!(pending().keep(None, failure(), Some(&history)), failure());
        assert_eq!(
            pending().keep(Some(HistoryKind::Dictation), failure(), None),
            failure()
        );
        assert!(history.synced().entries().next().is_none());
        // History off: nothing kept, and the notice doesn't say it is.
        history
            .synced()
            .set_retention(HistoryRetention::Off, now_ms())
            .unwrap();
        assert_eq!(
            pending().keep(Some(HistoryKind::Dictation), failure(), Some(&history)),
            failure()
        );
        let _ = std::fs::remove_dir_all(directory);
    }

    #[test]
    fn the_recordings_limits_pass_an_untranscribed_entry_by() {
        let directory = std::env::temp_dir().join(format!(
            "hex-untranscribed-cap-{}-{}",
            std::process::id(),
            now_ms()
        ));
        let mut store = HistoryStore::open(
            directory.join("history.json"),
            HistoryRetention::Week,
            now_ms(),
        );
        // The cap holds one recording, and the untranscribed one is older.
        let one = recordings::Recording::from_samples(vec![0.1; 16_000]);
        let draft = |read: Option<HistoryRead>| HistoryDraft {
            kind: HistoryKind::Dictation,
            raw_text: String::new(),
            final_text: if read.is_some() { "" } else { "kept" }.into(),
            ocr_prompt: None,
            application: None,
            processing: None,
            audio_ms: 1_000,
            inference_ms: 0,
            total_ms: 0,
            recording: Some(one.clone()),
            model: None,
            read,
        };
        let failed = HistoryRead {
            untranscribed: Some(failure()),
            ..HistoryRead::default()
        };
        let untranscribed = store
            .record(draft(Some(failed)), now_ms())
            .unwrap()
            .unwrap();
        let first = store.record(draft(None), now_ms()).unwrap().unwrap();
        store.recording_cap = store.entry(first).unwrap().recording_bytes;
        let second = store.record(draft(None), now_ms()).unwrap().unwrap();
        assert!(store.entry(untranscribed).unwrap().has_recording());
        assert!(!store.entry(first).unwrap().has_recording());
        assert!(store.entry(second).unwrap().has_recording());

        // The count limit (`labs.dictation_audio_max_count`) neither counts
        // it nor drops it.
        store.recording_cap = u64::MAX;
        store.recording_count_cap = || Some(1);
        let third = store.record(draft(None), now_ms()).unwrap().unwrap();
        assert!(store.entry(untranscribed).unwrap().has_recording());
        assert!(!store.entry(second).unwrap().has_recording());
        assert!(store.entry(third).unwrap().has_recording());
        let _ = std::fs::remove_dir_all(directory);
    }
}
