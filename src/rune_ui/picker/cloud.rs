//! VibeHex: the cloud speech model in the window (`transcription::cloud`).
//!
//! The picker's Cloud section, below the local models in both views: OpenAI
//! gpt-transcribe with its price, that the text arrives after you let go,
//! and what goes to OpenAI. Use with no key saved opens a key field in the
//! row; saving the key chooses the model. With the cloud model chosen,
//! General's speech model card adds the key and the recognition prompt.
//! The first run's picker leaves the section out: its step downloads.

use rune::{El, TextEdit, col, row, text};
use rune_kit::{Button, ButtonVariant, TextArea, TextInput};

use super::facts::{self, State, tnum};
use crate::desktop::i18n::{tr, tr_fill};
use crate::dictation::cleanup_server::{Provider, keys};
use crate::rune_ui::Ui;
use crate::rune_ui::controls::{
    ButtonKind, CardRow, DESCRIPTION, METRICS, Paint, PushSize, button, nested, setting_row,
    toggle_row,
};
use crate::rune_ui::icons::{CLOUD, INFO, tile};
use crate::rune_ui::lists::{Tone, group_label, tone_tag};
use crate::rune_ui::output::ai_cleanup::key_controls;
use crate::transcription::models::{ModelRef, ModelRuntime, TranscriptionModelId, definition};

/// The key field's width in the picker row.
const KEY_FIELD: f32 = 300.0;

/// The section's key field and General's prompt draft.
#[derive(Default)]
pub(in crate::rune_ui) struct CloudState {
    /// Use was pressed with no key saved: the row asks for one.
    asking: bool,
    /// A key being typed; never filled from the saved one.
    key: TextEdit,
    /// General's recognition prompt while it is edited.
    prompt: Option<TextEdit>,
}

impl CloudState {
    /// Closes the key field and forgets what was typed in it.
    pub(super) fn reset(&mut self) {
        self.asking = false;
        self.key = TextEdit::default();
    }
}

fn model() -> ModelRef {
    definition(TranscriptionModelId::OpenAiTranscribe)
}

/// Whether the cloud model is the saved one.
pub(in crate::rune_ui) fn is_chosen(ui: &Ui) -> bool {
    matches!(
        definition(ui.settings.transcription.model).runtime,
        ModelRuntime::Cloud
    )
}

/// Whether the OpenAI key is saved: a fixture's installed list says so,
/// a live window asks the credential store.
fn key_saved(ui: &Ui) -> bool {
    let model = model();
    ui.picker.ready(&model, &ui.settings.transcription.language)
}

/// The Cloud section, where this OS runs the cloud model, inset `inset`.
pub(super) fn section(ui: &Ui, p: Paint, inset: f32) -> Option<El> {
    if !ui.platform.caps.cloud_speech || ui.picker.setup_language.is_some() {
        return None;
    }
    let heading = tr("Cloud");
    Some(
        col()
            .key("cloud")
            .role("list")
            .label(heading)
            .px(inset)
            .pb(16.0)
            .child(group_label(p, "heading", heading, false).px(0.0))
            .child(model_row(ui, p)),
    )
}

/// The cloud model as a card of its own: a cloud tile, the name with its
/// action, what it is, its facts as tags, and what goes to OpenAI.
fn model_row(ui: &Ui, p: Paint) -> El {
    let model = model();
    let language = super::language(ui).to_owned();
    let entry = facts::entries(ui, &language, &[(model.clone(), None)])
        .pop()
        .expect("one model makes one entry");
    let price = tr_fill("{} a minute", crate::transcription::cloud::PRICE_PER_MINUTE);
    let tags = row()
        .key("facts")
        .pt(4.0)
        .gap(4.0)
        .center_y()
        .child(tone_tag(p, "price", &price, Tone::Neutral))
        .child(tone_tag(
            p,
            "after",
            tr("Text arrives after you let go"),
            Tone::Neutral,
        ))
        .child(tone_tag(
            p,
            "vocabulary",
            tr("Reads your vocabulary"),
            Tone::Accent,
        ));
    let destination = row()
        .key("destination")
        .pt(8.0)
        .gap(8.0)
        .center_y()
        .child(
            rune::icon(&INFO, 12.0)
                .key("icon")
                .color(p.faint())
                .a11y_hidden(),
        )
        .child(
            text(destination())
                .key("text")
                .font(tnum(p.k.ty.small))
                .color(p.muted())
                .grow(1.0)
                .wrap(),
        );
    let action = match &entry.state {
        State::InUse => facts::in_use(p),
        State::Preparing { .. } => facts::compact_progress(p, &entry),
        _ if ui.picker.cloud.asking => row().key("choose-model"),
        _ => Button::new(tr("Use"))
            .variant(ButtonVariant::Neutral)
            .on_press(|ui: &mut Ui| use_cloud(ui))
            .build_small_push(p.k)
            .key("choose-model"),
    };
    let title = row()
        .key("title")
        .gap(16.0)
        .center_y()
        .child(
            text(model.name.as_ref())
                .key("name")
                .font(p.k.ty.ui_medium)
                .color(p.text())
                .grow(1.0)
                .a11y_hidden(),
        )
        .child(row().key("actions").gap(8.0).center_y().child(action));
    let mut copy = col()
        .key("copy")
        .grow(1.0)
        .shrink()
        .gap(2.0)
        .child(title)
        .child(
            text(facts::blurb(&model, &language))
                .key("blurb")
                .font(DESCRIPTION)
                .color(p.muted())
                .wrap(),
        )
        .child(tags)
        .child(destination);
    if ui.picker.cloud.asking && !entry.in_use() {
        copy = copy.child(key_line(ui, p));
    }
    row()
        .key(format!("model-{}", model.id.as_str()))
        .role("listitem")
        .label(model.name.as_ref())
        .padding(16.0)
        .gap(16.0)
        .items_start()
        .radius(p.k.radius.lg)
        .fill(p.k.c.layer_01)
        .border(p.hair, p.k.c.border_weak)
        .child(tile(p, &CLOUD, 40.0))
        .child(copy)
}

/// What goes to OpenAI, said plainly.
fn destination() -> &'static str {
    tr(
        "Your audio goes to OpenAI, with your vocabulary, the names read from the window and the recognition prompt",
    )
}

/// The key field under the row: the key is saved in the keychain and the
/// model chosen; Cancel closes it.
fn key_line(ui: &Ui, p: Paint) -> El {
    let typed = !ui.picker.cloud.key.text.trim().is_empty();
    let input = TextInput::new(&ui.picker.cloud.key)
        .secure()
        .placeholder(tr("OpenAI API key"))
        .width(Some(KEY_FIELD))
        .on_edit(|ui: &mut Ui| &mut ui.picker.cloud.key)
        .on_submit(|ui: &mut Ui, _| save_and_use(ui))
        .build(p.k)
        .key("cloud-key");
    let mut controls = row()
        .key("cloud-key-line")
        .pt(8.0)
        .gap(8.0)
        .center_y()
        .child(input);
    if typed {
        controls = controls.child(button(
            p,
            "cloud-key-use",
            tr("Save and use"),
            ButtonKind::Secondary,
            |ui, _| save_and_use(ui),
        ));
    }
    controls.child(
        Button::new(tr("Cancel"))
            .variant(ButtonVariant::Ghost)
            .on_press(|ui: &mut Ui| ui.picker.cloud.reset())
            .build_small_push(p.k)
            .key("cloud-key-cancel"),
    )
}

/// Use: chooses the cloud model when its key is saved, else asks for it.
fn use_cloud(ui: &mut Ui) {
    if key_saved(ui) {
        ui.picker.cloud.reset();
        super::choose(ui, &model());
    } else {
        ui.picker.cloud.asking = true;
    }
}

/// Saves the typed key in the keychain, then chooses the cloud model.
fn save_and_use(ui: &mut Ui) {
    let key = std::mem::take(&mut ui.picker.cloud.key).text.clone();
    if key.trim().is_empty() {
        return;
    }
    if ui.live()
        && let Err(error) = keys::set(Provider::OpenAi, &key)
    {
        ui.error = Some(error);
        return;
    }
    ui.picker.cloud.reset();
    super::choose(ui, &model());
}

/// General's rows under the speech model while the cloud model is chosen:
/// the OpenAI key and the recognition prompt.
pub(in crate::rune_ui) fn general_rows(ui: &Ui, p: Paint) -> Vec<CardRow> {
    if !is_chosen(ui) {
        return Vec::new();
    }
    let saved = key_saved(ui);
    let description = if saved {
        tr("Saved in the keychain. AI cleanup on OpenAI uses it too")
    } else {
        tr("Required: until it is saved, a downloaded model transcribes")
    };
    let prompt = &ui.settings.cloud_speech;
    // Under the speech model, their titles on its title's rail.
    let mut rows: Vec<CardRow> = vec![
        nested(setting_row(
            p,
            "cloud-key-row",
            tr("OpenAI API key"),
            Some(description),
            key_controls(
                p,
                "cloud-general-key",
                &ui.picker.cloud.key,
                saved,
                |ui| &mut ui.picker.cloud.key,
                save_key,
            ),
        ))
        .into(),
        nested(toggle_row(
            p,
            "cloud-prompt-on",
            tr("Recognition prompt"),
            tr("A short hint about what you talk about and how names are spelled, sent to OpenAI with the audio"),
            prompt.prompt_on,
            |ui: &mut Ui| {
                ui.update(|settings| settings.cloud_speech.prompt_on ^= true);
            },
        ))
        .into(),
    ];
    if prompt.prompt_on {
        rows.push(prompt_area(ui, p).into());
    }
    rows
}

/// The recognition prompt's text, saved with Save.
fn prompt_area(ui: &Ui, p: Paint) -> El {
    let saved = &ui.settings.cloud_speech.prompt;
    let fallback;
    let edit = match &ui.picker.cloud.prompt {
        Some(edit) => edit,
        None => {
            fallback = TextEdit::new(saved.clone());
            &fallback
        }
    };
    let edited = edit.text.trim() != saved.trim();
    let area = TextArea::new(edit)
        .placeholder(tr(
            "Russian speech about software; product names in English",
        ))
        .rows(3)
        .width(None)
        .on_edit(|ui: &mut Ui| {
            let saved = ui.settings.cloud_speech.prompt.clone();
            ui.picker
                .cloud
                .prompt
                .get_or_insert_with(|| TextEdit::new(saved))
        })
        .build(p.k)
        .key("cloud-prompt");
    let note = row().key("cloud-prompt-note").gap(8.0).center_y().child(
        text(tr("A hint, not instructions: OpenAI writes what it hears"))
            .key("note")
            .font(DESCRIPTION)
            .color(p.muted())
            .grow(1.0)
            .wrap(),
    );
    let note = note.children(edited.then(|| {
        button(
            p,
            "cloud-prompt-save",
            tr("Save"),
            ButtonKind::Secondary,
            |ui, _| save_prompt(ui),
        )
    }));
    col()
        .key("cloud-prompt-text")
        .pl(METRICS.row_px + METRICS.icon_lead)
        .pr(METRICS.row_px)
        .pb(12.0)
        .gap(8.0)
        .child(area)
        .child(note)
}

fn save_prompt(ui: &mut Ui) {
    let Some(edit) = ui.picker.cloud.prompt.take() else {
        return;
    };
    let prompt = edit.text.trim().to_owned();
    if prompt != ui.settings.cloud_speech.prompt {
        ui.update(|settings| settings.cloud_speech.prompt = prompt);
    }
}

/// Saves the key typed in General (an empty field removes the saved one).
fn save_key(ui: &mut Ui) {
    let key = std::mem::take(&mut ui.picker.cloud.key).text.clone();
    if ui.live()
        && let Err(error) = keys::set(Provider::OpenAi, &key)
    {
        ui.error = Some(error);
    }
}

/// A Mac's General with the cloud model chosen, its key saved and the
/// prompt on: the `general-cloud` scene.
pub(in crate::rune_ui) fn general_scene(ui: &mut Ui) {
    *ui = crate::rune_ui::mac_fixture();
    ui.settings.transcription.model = TranscriptionModelId::OpenAiTranscribe;
    ui.settings.transcription.language = "ru".into();
    ui.settings.cloud_speech.prompt_on = true;
    if let Some(installed) = &mut ui.picker.installed {
        installed.push(TranscriptionModelId::OpenAiTranscribe);
    }
}

/// The `picker-cloud` scene: the comparison on a Mac, the Cloud row's key
/// field open.
pub(in crate::rune_ui) fn picker_scene(ui: &mut Ui) {
    picker_open(ui, false);
}

/// The `picker-cloud-all` scene: the same in the full list.
pub(in crate::rune_ui) fn picker_all_scene(ui: &mut Ui) {
    picker_open(ui, true);
}

/// The `picker-cloud-in-use` scene: Russian on a Mac with the cloud model
/// chosen and its key saved.
pub(in crate::rune_ui) fn picker_in_use_scene(ui: &mut Ui) {
    general_scene(ui);
    super::fixture(ui, None);
}

fn picker_open(ui: &mut Ui, all: bool) {
    *ui = crate::rune_ui::mac_fixture();
    if all {
        // Japanese: few models speak it, so the Cloud group shows.
        super::japanese_fixture(ui, None);
        ui.picker.view = super::View::All;
    } else {
        super::fixture(ui, None);
    }
    ui.picker.cloud.asking = true;
    ui.picker.cloud.key = TextEdit::new(String::from("sk-proj-example"));
}
