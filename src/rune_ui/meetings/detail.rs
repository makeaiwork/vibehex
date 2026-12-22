//! A meeting's detail: its title, meta line and actions, the summary and
//! chapters, the live or final transcript as turns, and the ⋯ menu.

use super::*;
use crate::meeting::{Label, MeetingSource, Tracks};

/// The meta line's source icon, a step under the 16 pt list icons.
const SOURCE_ICON: f32 = 14.0;

pub(super) fn detail(ui: &Ui, p: Paint, meeting: &Meeting, layer: &mut Vec<El>) -> El {
    let pane = &ui.meetings;
    let active = meeting.status.is_active();
    let copied = |what: &str| pane.copied(&meeting.id, what);
    let armed = pane.delete_armed.as_deref() == Some(meeting.id.as_str());
    let renaming = pane.renaming.as_deref() == Some(meeting.id.as_str());
    let can_select = selectable(ui, meeting);
    // VibeHex: the meeting's tabs; a selection lives on the Transcript tab.
    let tab = super::super::meeting_tabs::open(ui, meeting);
    let selecting = can_select
        && pane.selection.active()
        && tab == super::super::meeting_tabs::MeetingTab::Transcript;
    let mut actions = Vec::new();
    let mut confirm = None;
    if armed && !active && !meeting.notes_running {
        // The confirmation sits under the title until it is answered.
        let id = meeting.id.clone();
        confirm = Some(
            row()
                .key("delete-confirm")
                .gap(8.0)
                .pt(12.0)
                .child(
                    button(
                        p,
                        "meeting-confirm-delete",
                        if meeting.reveal.is_markdown() {
                            tr("Trash recording & Markdown")
                        } else {
                            tr("Trash recording")
                        },
                        ButtonKind::Danger,
                        move |ui: &mut Ui, _| trash(ui, id.clone()),
                    )
                    .default_button(),
                )
                .child(button(
                    p,
                    "meeting-cancel-delete",
                    tr("Cancel"),
                    ButtonKind::Secondary,
                    |ui: &mut Ui, _| ui.meetings.delete_armed = None,
                )),
        );
    } else if !renaming && !selecting {
        // The title field brings its own Save and Cancel. The copies, Select
        // lines, then More (Rename lives there), as quiet icons in the bar.
        if !meeting.turns().is_empty() {
            actions.extend(copy_actions(p, pane, meeting, [None, None]));
        }
        if can_select {
            actions.push(selection::action(p));
        }
        actions.extend(overflow(ui, p, meeting, layer));
    }

    let title = if renaming {
        let title_h = ld::CARD_HEADING.line_px();
        row()
            .key("rename")
            .w_full()
            .h(title_h)
            .gap(6.0)
            .center_y()
            .child(
                TextInput::new(&pane.rename)
                    .label(tr("Name"))
                    .width(Some(220.0))
                    .height(title_h)
                    .on_edit(|ui: &mut Ui| &mut ui.meetings.rename)
                    .on_submit(|ui: &mut Ui, _| finish_rename(ui))
                    .build(p.k)
                    .key("rename-field"),
            )
            .child(
                Button::new(tr("Save"))
                    .variant(ButtonVariant::Neutral)
                    .control_size(ControlSize::Small)
                    .on_press(|ui: &mut Ui| finish_rename(ui))
                    .build(p.k)
                    .key("meeting-save-title"),
            )
            .child(
                Button::new(tr("Cancel"))
                    .variant(ButtonVariant::Neutral)
                    .control_size(ControlSize::Small)
                    .on_press(|ui: &mut Ui| ui.meetings.renaming = None)
                    .build(p.k)
                    .key("meeting-cancel-title"),
            )
    } else {
        ld::card_heading(p, shown_title(meeting))
    };
    // The source first, after its small icon, then when and how long.
    let mut meta_line: Vec<String> = meeting.app.clone().into_iter().collect();
    meta_line.extend([
        day_label(&meeting.day).to_string(),
        meeting.clock.clone(),
        length(meeting.duration_ms),
    ]);
    let mut meta: Vec<El> = status_tag(p, meeting.status, pane.stop_pending)
        .into_iter()
        .collect();
    meta.push(
        row()
            .key("meta-source")
            .gap(6.0)
            .center_y()
            .shrink()
            .min_w(0.0)
            .child(
                rune::icon(platform_icon(meeting), SOURCE_ICON)
                    .key("source-icon")
                    .color(p.k.c.icon_muted)
                    .a11y_hidden(),
            )
            // VibeHex: spaced apart, not a middle dot.
            .child(ld::meta_text(p, &crate::rune_ui::lists::apart(&meta_line))),
    );

    let errors = [
        pane.action_error
            .as_deref()
            .map(|error| ("action-error", tr("Meeting could not be updated."), error)),
        meeting.error.as_deref().map(|error| {
            let headline = if meeting.has_saved_audio {
                tr("Meeting could not be transcribed. Your audio is saved.")
            } else {
                tr("Recording failed.")
            };
            ("recording-error", headline, error)
        }),
        meeting
            .export_error
            .as_deref()
            .map(|error| ("export-error", tr("Markdown not saved."), error)),
        meeting
            .notes_error
            .as_deref()
            .filter(|_| !meeting.notes_running)
            .map(|error| ("notes-error", tr("Notes could not be written."), error)),
        meeting
            .live_error
            .as_deref()
            .filter(|_| active)
            .map(|error| ("live-error", tr("Live transcript unavailable."), error)),
    ];
    // The title leads the document and scrolls with it; the bar stays.
    let mut body = col().key("detail-body").gap(24.0).pt(4.0).pb(16.0).child(
        match super::tags::block(ui, p, meeting) {
            // Labs › Meeting tags: the tags sit right under the title.
            Some(tags) => col().key("heading").gap(10.0).child(title).child(tags),
            None => title,
        },
    );
    for (key, title, error) in errors.into_iter().flatten() {
        body = body.child(error_panel(p, key, title, error, Tone::Danger));
    }
    if let Some(again) = super::again::panel(ui, p, meeting, layer) {
        body = body.child(again);
    }
    if !active && meeting.microphone_warning == Some(crate::meeting::TrackWarning::DigitalSilence) {
        body = body.child(error_panel(
            p,
            "microphone-silence",
            tr("Microphone is silent"),
            tr("Your microphone was silent for part of this call. Another app may have been using it with voice processing, so your side may be missing."),
            Tone::Warning,
        ));
    }
    // VibeHex: the meeting's tabs (Summary, Transcript, Requests) hold what
    // Hex shows as one page.
    if let Some(strip) = super::super::meeting_tabs::strip(ui, p, meeting, layer) {
        body = body.child(strip);
    }
    match tab {
        super::super::meeting_tabs::MeetingTab::Summary => {
            let chapters = (!meeting.chapters.is_empty()).then(|| chapters(p, meeting, &copied));
            body = body.child(super::super::meeting_tabs::summary(
                p,
                meeting,
                chapters,
                &notes_running_label(ui),
            ));
        }
        super::super::meeting_tabs::MeetingTab::Transcript => {
            let transcript_label = match meeting.status {
                Status::Starting | Status::Recording if !pane.stop_pending => tr("Live transcript"),
                Status::Starting | Status::Recording | Status::Transcribing => {
                    tr("Draft transcript")
                }
                Status::Complete => tr("Transcript"),
                Status::Interrupted | Status::Failed => tr("Recovered draft"),
            };
            body = body.child(
                col()
                    .key("transcript-block")
                    .gap(12.0)
                    .child(body_heading(p, "transcript-label", transcript_label))
                    .children(selecting.then(|| selection::bar(ui, p, meeting)))
                    .child(transcript(ui, p, meeting, pane.stop_pending, selecting)),
            );
        }
        super::super::meeting_tabs::MeetingTab::Requests => {
            body = body.child(super::super::meeting_tabs::requests::chat(ui, p));
        }
    }
    // The bar between cited places stays over the transcript as it scrolls.
    let cited_bar = (tab == super::super::meeting_tabs::MeetingTab::Transcript)
        .then(|| jump::bar(ui, p, Kind::Meeting, &meeting.id))
        .flatten()
        .map(ld::card_pinned);
    let stage = if super::super::meeting_tabs::requests::available(ui, meeting) {
        super::super::meeting_tabs::requests::stage(ui, p, body, tab, layer)
    } else {
        // Without the field, the player stands under the meeting.
        let of = super::super::playback::Of::Meeting(meeting.id.clone());
        let player = (meeting.status == Status::Complete && !meeting.turns().is_empty())
            .then(|| super::super::playback::standing(ui, p, &of, layer))
            .flatten();
        let scroll = ld::card_scroll_sticky(
            p,
            "meeting-transcript",
            body,
            follows_live_transcript(ui, meeting),
        );
        match player {
            Some(player) => col()
                .key("meeting-listen")
                .grow(1.0)
                .shrink()
                .child(scroll)
                .child(player.pt(8.0).pb(16.0)),
            None => scroll,
        }
    };
    col()
        .key("meeting-detail")
        .grow(1.0)
        .shrink()
        .child(ld::utility_bar(meta, actions))
        .children(confirm)
        .children(cited_bar)
        .child(stage)
}

/// A recording meeting's transcript keeps its newest line in view while
/// scrolled to the bottom. Any meeting not recording scrolls only by hand.
pub(super) fn follows_live_transcript(ui: &Ui, meeting: &Meeting) -> bool {
    matches!(meeting.status, Status::Starting | Status::Recording) && !ui.meetings.stop_pending
}

/// The meeting's chapters, each with its start, name, line, and Copy
/// section.
pub(super) fn chapters(p: Paint, meeting: &Meeting, copied: &dyn Fn(&str) -> bool) -> El {
    let mut list = col().key("chapters").gap(12.0).pb(16.0).child(body_heading(
        p,
        "chapters-label",
        tr("Chapters"),
    ));
    for (index, chapter) in meeting.chapters.iter().enumerate() {
        let what = format!("chapter{index}");
        let id = meeting.id.clone();
        let mut words = col().key("words").gap(2.0).grow(1.0).shrink().child(
            text(chapter.title.clone())
                .key("title")
                .font(p.k.ty.body_medium)
                .color(p.text())
                .wrap(),
        );
        if !chapter.summary.trim().is_empty() {
            words = words.child(
                text(chapter.summary.trim())
                    .key("summary")
                    .font(DESCRIPTION)
                    .color(p.muted())
                    .wrap(),
            );
        }
        list = list.child(
            row()
                .key(format!("chapter{index}"))
                .gap(12.0)
                .child(
                    text(crate::meeting::format_duration(chapter.start_ms))
                        .key("clock")
                        .font(p.tabular(p.description()))
                        .color(p.muted())
                        .pt(1.0),
                )
                .child(words)
                .child(
                    ld::ghost_icon(
                        p,
                        "copy-section",
                        if copied(&what) {
                            p.k.glyph.check_small
                        } else {
                            ld::COPY_ICON
                        },
                        tr("Copy section"),
                        move |ui: &mut Ui, tx: &mut Tx| {
                            if let Some(markdown) = ui
                                .meetings
                                .meeting(&id)
                                .and_then(|meeting| meeting.chapters.get(index))
                                .map(|chapter| chapter.markdown.clone())
                            {
                                copy(ui, tx, id.clone(), what.clone(), markdown);
                            }
                        },
                    )
                    .mt(-4.0),
                ),
        );
    }
    list
}

/// Less common actions behind the ellipsis, Delete last.
pub(super) fn overflow(ui: &Ui, p: Paint, meeting: &Meeting, layer: &mut Vec<El>) -> Option<El> {
    let active = meeting.status.is_active();
    let mut menu = KitMenu::new("meeting-actions")
        .placement(Placement::BottomEnd)
        .gutter(4.0)
        .min_width(200.0)
        .open(ui.open == Some(Menu::MeetingActions))
        .on_close(|ui: &mut Ui| ui.open = None);
    let mut items = 0;
    // Rename sits here rather than as its own icon.
    if !active {
        let id = meeting.id.clone();
        menu = menu.item(MenuItem::new(tr("Rename…")).on_select(move |ui: &mut Ui| {
            ui.open = None;
            start_rename(ui, id.clone());
        }));
        items += 1;
    }
    if let Some(summary) = meeting.summary.clone() {
        let id = meeting.id.clone();
        let copied = ui.meetings.copied(&meeting.id, "notes");
        // Stays open so "Copied" confirms the copy.
        menu = menu.item(
            MenuItem::new(if copied {
                tr("Copied")
            } else {
                tr("Copy summary")
            })
            .on_select_tx(move |ui: &mut Ui, tx: &mut Tx| {
                copy(ui, tx, id.clone(), "notes", summary.trim().to_string());
                ui.open = Some(Menu::MeetingActions);
            }),
        );
        items += 1;
    }
    if !active {
        // Reveal Markdown appears only while the export exists; the
        // recording folder stays one item away either way.
        if meeting.reveal.is_markdown() {
            let reveal = meeting.reveal.clone();
            menu = menu.item(
                MenuItem::new(tr("Reveal Markdown")).on_select(move |ui: &mut Ui| {
                    ui.open = None;
                    ask(ui, MeetingRequest::Reveal(reveal.clone()));
                }),
            );
            items += 1;
        }
        let folder = meeting.folder.clone();
        menu = menu.item(
            MenuItem::new(tr("Reveal files")).on_select(move |ui: &mut Ui| {
                ui.open = None;
                ask(
                    ui,
                    MeetingRequest::Reveal(crate::meeting::RevealTarget::Folder(folder.clone())),
                );
            }),
        );
        items += 1;
    }
    if meeting.status == Status::Complete && notes_available(ui) {
        if meeting.notes_running {
            menu = menu.item(MenuItem::new(tr("Summarizing…")).disabled(true));
        } else {
            let id = meeting.id.clone();
            menu = menu.item(
                MenuItem::new(if meeting.summary.is_some() {
                    tr("Regenerate summary")
                } else {
                    tr("Summarize")
                })
                .on_select(move |ui: &mut Ui| {
                    ui.open = None;
                    ask(ui, MeetingRequest::Summarize(id.clone()));
                }),
            );
        }
        items += 1;
    }
    menu = super::again::menu_items(ui, meeting, menu, &mut items);
    if !active
        && !meeting.notes_running
        && !matches!(
            meeting.again,
            Some(crate::meeting::retranscribe::Progress::Running { .. })
        )
    {
        if items > 0 {
            menu = menu.separator();
        }
        let id = meeting.id.clone();
        menu = menu
            .item(MenuItem::new(tr("Delete…")).on_select(move |ui: &mut Ui| trash(ui, id.clone())));
        items += 1;
    }
    if items == 0 {
        return None;
    }
    let trigger = ld::quiet_action(
        p,
        "meeting-more",
        &MORE_ICON,
        None,
        tr("More"),
        Some(ui.open == Some(Menu::MeetingActions)),
        |ui: &mut Ui, _| {
            ui.open = (ui.open != Some(Menu::MeetingActions)).then_some(Menu::MeetingActions);
        },
    );
    Some(menu.trigger(trigger).build(p.k, layer))
}

pub(super) fn transcript(
    ui: &Ui,
    p: Paint,
    meeting: &Meeting,
    stop_pending: bool,
    selecting: bool,
) -> El {
    let empty = |copy: &str| {
        text(copy)
            .key("transcript-empty")
            .font(DESCRIPTION)
            .color(p.muted())
            .wrap()
    };
    let turns = match &meeting.transcript {
        Transcript::Unavailable(error) => {
            return error_panel(
                p,
                "transcript-error",
                tr("Transcript unavailable."),
                error,
                Tone::Danger,
            );
        }
        Transcript::Loaded { turns, .. } => turns,
    };
    if turns.is_empty() {
        return empty(match meeting.status {
            Status::Starting => tr("Preparing local audio capture…"),
            Status::Recording if meeting.live_error.is_some() => {
                tr("Live transcription is unavailable. Audio is still recording safely.")
            }
            Status::Recording if stop_pending => tr("Building the final transcript…"),
            Status::Recording => tr("Listening for speech…"),
            Status::Transcribing => tr("Building the final transcript…"),
            Status::Complete => tr("No speech was transcribed."),
            Status::Interrupted | Status::Failed => tr("No recoverable transcript is available."),
        });
    }
    // VibeHex: Labs › Listen to the recording: every turn plays from its
    // start, and the one playing is lit.
    let of = super::super::playback::Of::Meeting(meeting.id.clone());
    let heard = (meeting.status == Status::Complete && !selecting)
        .then(|| super::super::playback::heard(ui, &of))
        .flatten();
    let playing = heard.and_then(|heard| heard.at_ms).and_then(|at| {
        super::super::playback::playing_line(turns.iter().map(|turn| turn.start_ms), at)
    });
    // VibeHex: opened from an answer, the places it cites, lit, over the
    // player.
    let cited = (!selecting)
        .then(|| jump::cited(ui, Kind::Meeting, &meeting.id))
        .flatten();
    let marks = cited
        .map(|cited| cited_marks(turns, cited))
        .unwrap_or_default();
    let listening = meeting.status == Status::Recording && !stop_pending;
    let turn_count = turns.len();
    let row_count = turn_count + usize::from(listening);
    let imported = meeting.imported;
    let turns = std::sync::Arc::clone(turns);
    let key_turns = std::sync::Arc::clone(&turns);
    // VibeHex: a transcript replaced by one of as many turns has its own rows.
    let loaded = std::sync::Arc::as_ptr(&turns).cast::<()>() as usize;
    let mut lines = col().key("turns").gap(16.0);
    if cited.is_some() {
        lines = lines.px(jump::INSET);
    }
    lines
        .growth(rune::GrowthSpec::default())
        .virtual_rows(
            row_count,
            56.0,
            move |_: &Ui, index| {
                if index == turn_count {
                    std::borrow::Cow::Borrowed("listening")
                } else if selecting {
                    std::borrow::Cow::Owned(format!("select-turn{index}"))
                } else {
                    std::borrow::Cow::Owned(turn_row_key(index, &key_turns[index]))
                }
            },
            move |ui: &Ui, index| {
                if index == turn_count {
                    return text(tr("Listening…"))
                        .key("listening")
                        .font(p.k.ty.small)
                        .color(p.muted());
                }
                let turn = &turns[index];
                if selecting {
                    return selection::turn_row(
                        p,
                        index,
                        turn,
                        imported,
                        ui.meetings.selection.contains(turn),
                    );
                }
                let mark = marks.get(index).and_then(Option::as_ref);
                // Over cited words, the word playing is underlined to stand out.
                let listened = heard.map(|heard| {
                    let at = heard.at_ms.unwrap_or(turn.start_ms);
                    let marked = heard.marked || mark.is_some();
                    let lit = (Some(turn.start_ms) == playing).then_some((at, marked));
                    (&of, lit)
                });
                turn_row(p, index, turn, imported, listened, mark)
            },
        )
        .virtual_rows_version((&meeting.id, selecting, listening, loaded))
}

/// A section of the detail's body (Summary, Chapters, Transcript): a muted
/// label, as a settings section's, so it frames the 14 pt words under it
/// rather than reading as more of them.
pub(super) fn body_heading(p: Paint, key: &str, label: &str) -> El {
    text(label)
        .key(key)
        .role("heading")
        .level(3)
        .font(p.label())
        .color(p.muted())
}

impl Turn {
    /// What the turn is called, by the rule every transcript reader shares.
    pub(super) fn label(&self, imported: bool) -> Label<'_> {
        let source = if self.mine {
            MeetingSource::Microphone
        } else {
            MeetingSource::System
        };
        let tracks = if imported {
            Tracks::Imported
        } else {
            Tracks::Call
        };
        Label::of_speaker(source, self.name.as_ref(), self.voice.as_ref(), tracks)
    }

    /// The label in the interface's language. A person's name is shown as
    /// the call showed it; an unnamed voice cluster translates `Speaker {}`.
    pub(in crate::rune_ui) fn speaker(&self, imported: bool) -> std::borrow::Cow<'_, str> {
        match self.label(imported) {
            Label::You => std::borrow::Cow::Borrowed(tr("You")),
            Label::Them => std::borrow::Cow::Borrowed(tr("Them")),
            Label::Speaker => std::borrow::Cow::Borrowed(tr("Speaker")),
            Label::Named(name) => std::borrow::Cow::Borrowed(name.as_str()),
            Label::Voice(voice) => {
                std::borrow::Cow::Owned(tr_fill("Speaker {}", &voice.number().to_string()))
            }
        }
    }
}

/// One turn of a transcript: the pause before it, if any, then the speaker,
/// the time, and the words. An imported meeting has one track: Speaker.
/// VibeHex: `listened`, the words play from the turn's start and the turn
/// is lit while it plays (`Some(marked)`).
pub(super) fn turn_line(
    p: Paint,
    index: usize,
    turn: &Turn,
    imported: bool,
    listened: Option<Listened<'_>>,
) -> Vec<El> {
    let mut els = Vec::new();
    if let Some(pause) = turn.pause_before_ms {
        els.push(
            text(tr_fill("{} pause", &length(pause)))
                .key(format!("pause{index}"))
                .font(p.k.ty.small)
                .color(p.muted()),
        );
    }
    let lit = matches!(listened, Some((_, Some(_))));
    els.push(
        col()
            .key(format!("turn{index}"))
            .gap(2.0)
            .child(speaker_head(p, turn, imported, lit))
            .child(
                turn_words(p, turn, listened, Vec::new())
                    .key("text")
                    .font(p.k.ty.body)
                    .color(p.reading())
                    .wrap(),
            ),
    );
    els
}

/// VibeHex: a turn listened to, and whether it plays now (from `at`, its
/// playing word `marked`).
pub(super) type Listened<'a> = (&'a super::super::playback::Of, Option<(u64, bool)>);

/// Who spoke and when; VibeHex: the time in the accent while it plays.
fn speaker_head(p: Paint, turn: &Turn, imported: bool, playing: bool) -> El {
    row()
        .key("speaker")
        .gap(8.0)
        .child(
            text(turn.speaker(imported).into_owned())
                .key("name")
                .font(p.k.ty.small_medium)
                .color(p.muted()),
        )
        .child(
            text(crate::meeting::format_duration(turn.start_ms))
                .key("clock")
                .font(p.tabular(p.meta()))
                .color(if playing { p.accent() } else { p.muted() }),
        )
}

/// VibeHex: a turn's words, links that play from its start while it can be
/// listened to, the word playing lit.
fn turn_words(p: Paint, turn: &Turn, listened: Option<Listened<'_>>, under: Vec<rune::Span>) -> El {
    match listened {
        Some((of, lit)) => {
            let times = (turn.start_ms, turn.end_ms);
            let words = (turn.text.clone(), turn.words.as_slice());
            super::super::playback::meeting_turn(p, of, words, times, (lit, under))
        }
        None => text(turn.text.clone()).spans(under),
    }
}

/// VibeHex: how each of `turns` shows the places an answer cites. They are
/// one per line in the text the citations point into.
fn cited_marks(turns: &[Turn], cited: &jump::Cited) -> Vec<Option<jump::Mark>> {
    let texts: Vec<(u64, &str)> = turns
        .iter()
        .map(|turn| (turn.start_ms, turn.text.as_str()))
        .collect();
    cited.marks(&texts, 1)
}

/// VibeHex: the transcript row the current cited place starts in, which the
/// scroll names to land in a row that isn't built yet.
pub(in crate::rune_ui) fn cited_row(ui: &Ui, cited: &jump::Cited) -> Option<String> {
    let turns = ui.meetings.meeting(cited.id())?.turns();
    let marks = cited_marks(turns, cited);
    let index = marks
        .iter()
        .position(|mark| mark.as_ref().is_some_and(jump::Mark::lands))?;
    Some(turn_row_key(index, &turns[index]))
}

/// A turn's row in the transcript, with the pause before it if it has one.
fn turn_row_key(index: usize, turn: &Turn) -> String {
    if turn.pause_before_ms.is_some() {
        format!("turn-row{index}")
    } else {
        format!("turn{index}")
    }
}

/// One row of the transcript: the turn, with the pause before it; VibeHex:
/// tinted with its cited words lit when an answer cites it.
fn turn_row(
    p: Paint,
    index: usize,
    turn: &Turn,
    imported: bool,
    listened: Option<Listened<'_>>,
    mark: Option<&jump::Mark>,
) -> El {
    let mut shown = turn_line(p, index, turn, imported, listened);
    let key = turn_row_key(index, turn);
    if let Some(mark) = mark {
        let lit = matches!(listened, Some((_, Some(_))));
        let head = speaker_head(p, turn, imported, lit);
        shown.pop();
        let words = turn_words(p, turn, listened, jump::underlines(p, mark));
        // The list names the row itself, so what the scroll lands on stays
        // an element inside it.
        let inner = if turn.pause_before_ms.is_some() {
            format!("turn{index}")
        } else {
            "passage".to_owned()
        };
        shown.push(jump::line(p, inner, mark, (Some(head), None), words));
    } else if turn.pause_before_ms.is_none() {
        return shown.pop().unwrap_or_else(rune::el);
    }
    col().key(key).gap(16.0).children(shown)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rune_ui::{Pane, offscreen, scenes::portal_fixture, view};
    use rune::Env;
    use rune::text::TextSystem;

    #[test]
    fn long_meeting_transcript_virtualizes_turns_in_viewport() {
        let mut ui = portal_fixture();
        ui.settings.meetings.enabled = true;
        ui.pane = Pane::Meetings;
        let mut pane = MeetingsPane::fixture();
        let turns: Vec<Turn> = (0..1_500)
            .map(|i| Turn {
                mine: i % 2 == 0,
                name: None,
                voice: None,
                start_ms: i as u64 * 2_000,
                end_ms: i as u64 * 2_000 + 1_000,
                text: format!("Turn number {i} discussing rollout metrics."),
                words: Vec::new(),
                pause_before_ms: (i == 4).then_some(45_000),
                entries: vec![crate::meeting::TranscriptEntryKey {
                    source: if i % 2 == 0 {
                        MeetingSource::Microphone
                    } else {
                        MeetingSource::System
                    },
                    start_ms: i as u64 * 2_000,
                    end_ms: i as u64 * 2_000 + 1_000,
                }],
            })
            .collect();
        pane.meetings[1].transcript = Transcript::loaded(turns);
        pane.selected = Some(pane.meetings[1].id.clone());
        // VibeHex opens a meeting on its summary.
        pane.tab = Some(crate::rune_ui::meeting_tabs::MeetingTab::Transcript);
        ui.meetings = pane;

        let text = TextSystem::new(rune_theme_opencode::FONTS, rune_theme_opencode::FAMILIES);
        let mut rt = offscreen::runtime(ui, view, (980.0, 760.0), Env::new(true, 2.0), text);
        rt.settle_all();
        rt.frame(0.0);

        assert!(rt.find("turn0").is_some(), "top turn is mounted");
        assert!(rt.find("pause4").is_some(), "pause marker is preserved");
        assert!(
            rt.find("turn1499").is_none(),
            "far offscreen turns are not built into the element tree"
        );
    }

    /// VibeHex: an answer cites a turn far from the view, whose row isn't
    /// built: opening it builds the row and lands on the cited words.
    #[test]
    fn a_citation_lands_in_a_turn_far_offscreen() {
        use crate::assistant::recordings::{Lines, Ref, stamp};
        let mut ui = portal_fixture();
        ui.settings.meetings.enabled = true;
        let mut pane = MeetingsPane::fixture();
        let turns: Vec<Turn> = (0..600)
            .map(|i| Turn {
                mine: i % 2 == 0,
                name: None,
                voice: None,
                start_ms: i as u64 * 2_000,
                end_ms: i as u64 * 2_000 + 1_000,
                text: format!("Turn number {i} discussing rollout metrics."),
                words: Vec::new(),
                pause_before_ms: (i == 500).then_some(45_000),
                entries: Vec::new(),
            })
            .collect();
        let joined = turns
            .iter()
            .map(|turn| turn.text.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        let id = pane.meetings[1].id.clone();
        pane.meetings[1].transcript = Transcript::loaded(turns);
        ui.meetings = pane;
        let cite = |n: u32, words: &str| {
            let at = joined.find(words).unwrap();
            Ref {
                n,
                id: id.clone(),
                offset_ms: Some(0),
                lines: vec![Lines {
                    at: at..at + words.len(),
                    stamp: stamp([words]),
                    ..Lines::default()
                }],
                ..Ref::default()
            }
        };
        let refs = [cite(1, "Turn number 400"), cite(2, "Turn number 500")];
        let text = TextSystem::new(rune_theme_opencode::FONTS, rune_theme_opencode::FAMILIES);
        let mut rt = offscreen::runtime(ui, view, (980.0, 760.0), Env::new(true, 2.0), text);
        rt.settle_all();
        // The second starts a row with a pause over it.
        for (n, turn) in [(1, "turn400"), (2, "turn500")] {
            rt.update(|ui, tx| {
                let origin = jump::Origin::Assistant(1);
                jump::open_from(ui, (origin, 0.0), ("Where?", &refs), n, Some(0), tx);
            });
            rt.settle_all();
            rt.frame(0.0);
            assert!(rt.find(turn).is_some(), "{turn} is built");
            let (_, y) = rt.find("cited-now").expect("the cited words are lit");
            assert!((100.0..500.0).contains(&y), "{turn} lands in view, at {y}");
        }
    }
}
