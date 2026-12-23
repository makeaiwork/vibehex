//! What a dictation job shares between the threads that carry it. VibeHex:
//! besides the printing stop's reply, the cloud speech model's part: the
//! audio kept should nothing transcribe it, and the fallback it reports.

use std::sync::{Arc, Mutex};

use super::TranscriptionTarget;
use crate::history::History;
use crate::history::untranscribed::Pending;
use crate::transcription::cloud::FellBack;
use crate::transcription::models::TranscriptionSelection;

/// Why the cloud speech model fell back on a local one, set by the engine's
/// run and read once by [`cloud_fallback`].
pub(super) type FellBackSlot = Arc<Mutex<Option<FellBack>>>;

#[derive(Default)]
pub(super) struct JobControl {
    /// A printing stop's reply; dropping the job unanswered tells it the
    /// dictation was cancelled or failed.
    pub(super) print: Mutex<Option<crate::control::PrintReply>>,
    /// VibeHex: a cloud dictation's audio, for History should no model
    /// transcribe it (`history::untranscribed`).
    pub(super) untranscribed: Mutex<Option<Pending>>,
}

impl JobControl {
    /// VibeHex: holds a cloud dictation's audio until its text is ready; a
    /// target with no History entry holds nothing.
    pub(super) fn hold_audio(
        &self,
        target: TranscriptionTarget,
        selection: &TranscriptionSelection,
        samples: &[f32],
        application: Option<String>,
        audio_ms: u64,
    ) {
        let pending = target
            .history_kind(false)
            .and_then(|_| Pending::of(selection, samples, application, audio_ms));
        *self
            .untranscribed
            .lock()
            .unwrap_or_else(|error| error.into_inner()) = pending;
    }

    /// VibeHex: `error`, after a cloud dictation nothing transcribed is kept
    /// in History, saying so when it was.
    pub(super) fn keep_untranscribed(
        &self,
        target: TranscriptionTarget,
        error: String,
        history: Option<&History>,
    ) -> String {
        let pending = self
            .untranscribed
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .take();
        match pending {
            Some(pending) => pending.keep(target.history_kind(false), error, history),
            None => error,
        }
    }

    pub(super) fn answer_print(&self, transcript: crate::control::PrintedTranscript) {
        if let Some(reply) = self
            .print
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .take()
        {
            reply.send(transcript);
        }
    }
}

/// VibeHex: when the cloud speech model fell back on a local one for this
/// dictation, says so beside the HUD and gives History's speech model line.
pub(super) fn cloud_fallback(fell_back: &FellBackSlot) -> Option<String> {
    let fell_back = fell_back
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .take()?;
    crate::rune_ui::live_text::show_notice(fell_back.notice(), std::time::Duration::from_secs(6));
    Some(fell_back.history_label())
}
