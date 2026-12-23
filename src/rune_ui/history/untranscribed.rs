//! VibeHex: a dictation History kept with no text, because the cloud speech
//! model failed and no local model could stand in (`history::untranscribed`).
//! Its row says "Not transcribed"; its card says why, with Transcribe again,
//! which runs the recording through the speech model chosen now and fills in
//! the entry's text, never pasting it.

use std::sync::mpsc::{Receiver, TryRecvError, channel};

use rune::{El, col, row, text};

use super::super::controls::{ButtonKind, DESCRIPTION, Paint, button, button_enabled};
use super::super::list_detail as ld;
use super::super::lists::{Tone, error_panel};
use super::super::{Pane, Ui};
use super::{HistoryPane, delete};
use crate::desktop::i18n::{event_age, tr, tr_fill, tr_named};
use crate::history::{HistoryEntry, HistoryKind, Transcript};
use crate::transcription::models::definition;

/// Transcribe again on a dictation kept with no text, while it runs and
/// after it found nothing.
#[derive(Default)]
pub(in crate::rune_ui) struct Retry(Option<Run>);

struct Run {
    id: u64,
    /// The speech model it runs on.
    model: String,
    worker: Option<Receiver<Result<Transcript, String>>>,
    /// Why the last run gave no text.
    failed: Option<String>,
}

impl Retry {
    fn running(&self) -> bool {
        self.0.as_ref().is_some_and(|run| run.worker.is_some())
    }

    fn of(&self, id: u64) -> Option<&Run> {
        self.0.as_ref().filter(|run| run.id == id)
    }
}

/// A list row's title: the text, or that there is none yet.
pub(super) fn title(entry: &HistoryEntry) -> String {
    if entry.is_untranscribed() {
        tr("Not transcribed").to_owned()
    } else {
        entry.final_text.replace('\n', " ")
    }
}

/// A list row's meta colour: the danger ink a failed meeting's row has.
pub(super) fn meta_ink(p: Paint, entry: &HistoryEntry) -> Option<rune::Color> {
    entry.is_untranscribed().then(|| p.danger())
}

/// A list row's hover actions: Copy, unless there is no text to copy.
pub(super) fn hover(entry: &HistoryEntry, copy: El) -> Vec<El> {
    (!entry.is_untranscribed())
        .then_some(copy)
        .into_iter()
        .collect()
}

/// The card of a dictation kept with no text; `None` for any other entry.
pub(super) fn detail(ui: &Ui, p: Paint, entry: &HistoryEntry) -> Option<El> {
    let reason = entry.untranscribed()?;
    let id = entry.id;
    let run = ui.history.retry.of(id);
    let running = run.is_some_and(|run| run.worker.is_some());
    let chosen = definition(ui.settings.transcription.model).name.to_string();
    let label = match run {
        Some(run) if running => tr_fill("Transcribing with {}…", &run.model),
        _ => tr("Transcribe again").to_owned(),
    };
    let mut again = col()
        .key("untranscribed-again")
        .gap(8.0)
        .child(row().key("actions").child(button_enabled(
            p,
            "untranscribed-transcribe",
            &label,
            ButtonKind::Secondary,
            !running,
            move |ui: &mut Ui, _| start(ui, id),
        )))
        .child(description(
            "untranscribed-note",
            &tr_named(
                "Runs {model}, the speech model chosen now. The recording is kept until it is transcribed or deleted.",
                &[("model", &chosen)],
            ),
            p,
        ));
    if let Some(failed) = run.and_then(|run| run.failed.as_deref()) {
        again = again.child(description(
            "untranscribed-error",
            &tr_fill("Could not transcribe again: {}", tr(failed)),
            p,
        ));
    }
    let mut facts = Vec::new();
    if let Some(application) = &entry.application {
        facts.push((tr("Application"), application.clone(), None));
    }
    if let Some(model) = &entry.model {
        facts.push((tr("Speech model"), model.clone(), None));
    }
    facts.push((
        tr("Recording"),
        tr_named(
            "{audio} ms audio",
            &[("audio", &entry.audio_ms.to_string())],
        ),
        None,
    ));
    let body = col()
        .key("detail-body")
        .gap(20.0)
        .child(error_panel(
            p,
            "untranscribed",
            tr("Not transcribed"),
            reason,
            Tone::Danger,
        ))
        .child(again)
        .child(ld::facts(p, facts));
    let armed = ui.history.delete_armed == Some(id);
    let confirm = armed.then(|| {
        row()
            .key("delete-confirm")
            .gap(8.0)
            .pt(12.0)
            .child(button(
                p,
                "history-confirm-delete",
                tr("Confirm delete"),
                ButtonKind::Danger,
                move |ui: &mut Ui, _| delete(ui, id),
            ))
            .child(button(
                p,
                "history-cancel-delete",
                tr("Cancel"),
                ButtonKind::Secondary,
                |ui: &mut Ui, tx| {
                    ui.history.cancel_delete(tx);
                },
            ))
    });
    let actions = (!armed)
        .then(|| {
            ld::ghost_icon(
                p,
                "history-delete",
                ld::TRASH_ICON,
                tr("Delete…"),
                move |ui: &mut Ui, tx| {
                    ui.history.arm_delete(id);
                    tx.focus("history-cancel-delete", tx.focus_visible());
                },
            )
        })
        .into_iter()
        .collect();
    Some(
        col()
            .key("history-detail")
            .grow(1.0)
            .shrink()
            .child(ld::card_header(
                ld::card_title(p, tr(entry.kind.label())),
                vec![ld::meta_text(p, &event_age(entry.timestamp_ms))],
                actions,
            ))
            .children(confirm)
            .child(ld::card_scroll(p, "detail-scroll", body)),
    )
}

fn description(key: &str, copy: &str, p: Paint) -> El {
    text(copy)
        .key(key)
        .font(DESCRIPTION)
        .color(p.muted())
        .wrap()
}

/// Runs entry `id`'s recording through the speech model chosen now, on a
/// worker of its own.
fn start(ui: &mut Ui, id: u64) {
    if ui.history.retry.running() {
        return;
    }
    let selection = ui.settings.transcription.clone();
    let model = definition(selection.model).name.to_string();
    let Some(path) = (ui.history.store.as_ref()).and_then(|store| store.recording_path(id)) else {
        ui.history.retry = Retry(Some(Run {
            id,
            model,
            worker: None,
            failed: Some("The recording is gone.".into()),
        }));
        return;
    };
    let (sender, receiver) = channel();
    let waker = ui.modes.waker.clone();
    let started = std::thread::Builder::new()
        .name("hex-transcribe-kept".into())
        .spawn(move || {
            let _ = sender.send(crate::history::untranscribed::transcribe(&path, selection));
            if let Some(waker) = &waker {
                waker();
            }
        });
    ui.history.retry = Retry(Some(Run {
        id,
        model,
        failed: started.as_ref().err().map(ToString::to_string),
        worker: started.is_ok().then_some(receiver),
    }));
}

/// Takes Transcribe again's answer once its worker sends it: text fills in
/// the entry; nothing found or a failure stays on its card.
pub(super) fn poll(ui: &mut Ui) -> bool {
    let Some(run) = ui.history.retry.0.as_mut() else {
        return false;
    };
    let answer = match run.worker.as_ref().map(Receiver::try_recv) {
        Some(Ok(answer)) => answer,
        Some(Err(TryRecvError::Disconnected)) => Err("Transcription stopped.".into()),
        Some(Err(TryRecvError::Empty)) | None => return false,
    };
    run.worker = None;
    let id = run.id;
    let transcript = match answer {
        Ok(transcript) if transcript.text.trim().is_empty() => {
            run.failed = Some("No speech was found.".into());
            return true;
        }
        Ok(transcript) => transcript,
        Err(error) => {
            run.failed = Some(error);
            return true;
        }
    };
    ui.history.retry = Retry::default();
    let keep_audio = ui.settings.labs.keep_recordings;
    if let Some(store) = &ui.history.store {
        if let Err(error) = store.fill_in(id, transcript, keep_audio) {
            ui.history.error = Some(error.to_string());
        }
        ui.history.reload(ui.settings.labs.history_stats);
    } else if let Some(entry) = ui.history.entries.iter_mut().find(|entry| entry.id == id) {
        entry.fill_in(transcript, keep_audio, crate::history::now_ms());
    }
    true
}

impl HistoryPane {
    /// History's fixture with a Slack dictation OpenAI refused, kept with no
    /// text, selected.
    fn fixture_untranscribed() -> Self {
        let mut pane = Self::fixture();
        let mut entry = pane.entries[0].clone();
        entry.id = 4;
        entry.timestamp_ms = crate::history::now_ms() - 30_000;
        entry.kind = HistoryKind::Dictation;
        entry.raw_text.clear();
        entry.final_text.clear();
        entry.application = Some("Slack".into());
        entry.audio_ms = 6_400;
        entry.inference_ms = 0;
        entry.total_ms = 0;
        entry.recording_bytes = 204_844;
        entry.model = Some("OpenAI gpt-transcribe".into());
        entry.read = Some(crate::history::read::HistoryRead {
            untranscribed: Some(format!(
                "{} (HTTP 429: You exceeded your current quota), and no speech model is downloaded to use instead",
                crate::transcription::cloud::FAILURE
            )),
            ..Default::default()
        });
        pane.entries.insert(0, entry);
        pane.selected = Some(4);
        pane
    }
}

/// The `history-untranscribed` scene: History on a Mac with the cloud model
/// chosen and a dictation it couldn't transcribe selected.
pub(in crate::rune_ui) fn scene(ui: &mut Ui) {
    *ui = super::super::mac_fixture();
    ui.settings.transcription = crate::transcription::models::TranscriptionSelection {
        model: crate::transcription::models::TranscriptionModelId::OpenAiTranscribe,
        language: "en".into(),
    };
    ui.history = HistoryPane::fixture_untranscribed();
    ui.pane = Pane::History;
}
