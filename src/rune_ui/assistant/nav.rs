//! Assistant in the sidebar: one row at the bottom, and an icon at the
//! folded rail's bottom. The face stands where the other items have an
//! tile, white with blue eyes. It hovers, presses and is selected like the
//! items above it. When something stopped working both carry a dot in the
//! warning colour until Assistant opens (`suggestions::trouble`). The dot
//! after an update is What's new's, the newspaper beside the row
//! (`sidebar::fold::news_button`).

use rune::{El, Tx, col, el, row, text};

use super::super::Ui;
use super::super::controls::{Paint, status_dot};
use super::super::sidebar::Pane;
use super::super::sidebar_v2;
use super::face::white_face;
use crate::desktop::i18n::tr;

const KEY: &str = "nav-assistant";
/// The face is 2 pt wider than the tiles above it, so it starts 1 pt before
/// them and its centre stands under theirs; the word starts where their
/// names do.
const FACE: f32 = 26.0;
const OVERHANG: f32 = 1.0;

/// Whether its pane shows now.
fn on(ui: &Ui) -> bool {
    ui.pane == Pane::Assistant && !ui.labs_open
}

/// Switch on pointer down, as the sidebar does; the press keeps keyboard
/// activation.
/// A press squishes the face.
fn select_on_down(ui: &mut Ui, drag: &mut rune::Drag, tx: &mut Tx) {
    if drag.phase == rune::Phase::Down {
        ui.assistant.face.squish(tx);
        open(ui, tx);
    }
}

/// Opens Assistant from the sidebar: pressed while it shows already, it
/// still counts as opened for the trouble mark.
fn open(ui: &mut Ui, tx: &mut Tx) {
    ui.select_pane(Pane::Assistant, tx);
    super::suggestions::opened_from_sidebar(ui);
}

/// The mark and what it says, while something stopped working.
fn marking(ui: &Ui, p: Paint) -> Option<(String, El)> {
    super::suggestions::trouble(ui).then(|| {
        let dot = status_dot(p.warning()).key("mark");
        (tr("Something stopped working").to_owned(), dot)
    })
}

/// The face as the sidebar shows it: reading while an answer comes.
fn glyph(ui: &Ui, p: Paint, still: bool) -> El {
    let pane = &ui.assistant;
    let mood = pane.face.mood(pane.answering.is_some(), still);
    white_face("face", FACE, p.k.dark, mood)
}

/// The sidebar row, in its slot: Assistant and its face.
pub(in super::super) fn item(ui: &Ui, p: Paint, still: bool) -> Option<El> {
    if !Pane::Assistant.shown(ui) {
        return None;
    }
    let c = &p.k.c;
    let on = on(ui);
    let item = row()
        .key(KEY)
        .role("button")
        .label(tr("Assistant"))
        .h(sidebar_v2::ITEM_H)
        .radius(sidebar_v2::RADIUS)
        .px(sidebar_v2::INSET - OVERHANG)
        .gap(sidebar_v2::LABEL_GAP - OVERHANG)
        .center_y()
        .press(c.pressed)
        .focusable(true)
        .focus_ring(2.0, -2.0, c.border_focus)
        .on_drag(select_on_down)
        .on_press(open)
        // The slot's hover, drawn on the item.
        .child(
            el().key("hover")
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .radius(sidebar_v2::RADIUS)
                .fill(c.hover)
                .group_opacity(0.0, 1.0)
                .a11y_hidden(),
        )
        .child(glyph(ui, p, still))
        .child(
            text(tr("Assistant"))
                .key("label")
                .font(p.row_title())
                .color(p.text())
                .shrink()
                .truncate()
                .a11y_hidden(),
        );
    let item = if on { item.fill(c.pressed) } else { item };
    // When something stopped working, a dot at the row's end until
    // Assistant opens.
    let item = match marking(ui, p) {
        Some((why, dot)) => item
            .description(why)
            .child(el().key("spacer").grow(1.0))
            .child(dot.mr(9.0)),
        None => item,
    };
    Some(
        col()
            .key(format!("{KEY}-slot"))
            // Assistive technology sees the item alone.
            .role("none")
            .hover_group()
            // Pointing at the row blinks the face once.
            .on_hover_change(|ui: &mut Ui, inside, tx: &mut Tx| {
                if inside {
                    ui.assistant.face.blink(tx);
                }
            })
            .on_drag(select_on_down)
            .on_press(open)
            .child(item),
    )
}

/// The folded rail's button: the face, its name as a tooltip.
pub(in super::super) fn rail_item(
    ui: &Ui,
    p: Paint,
    still: bool,
    layer: &mut Vec<El>,
) -> Option<El> {
    if !Pane::Assistant.shown(ui) {
        return None;
    }
    let c = &p.k.c;
    let on = on(ui);
    let button = row()
        .key(KEY)
        .role("button")
        .label(tr("Assistant"))
        .size(36.0, sidebar_v2::ITEM_H)
        .center()
        .radius(sidebar_v2::RADIUS)
        .hover(c.hover)
        .press(c.pressed)
        .focusable(true)
        .focus_ring(2.0, -2.0, c.border_focus)
        .on_drag(select_on_down)
        .on_press(open)
        .on_hover_change(|ui: &mut Ui, inside, tx: &mut Tx| {
            if inside {
                ui.assistant.face.blink(tx);
                ui.sidebar_tip = Some(KEY);
            } else if ui.sidebar_tip == Some(KEY) {
                ui.sidebar_tip = None;
            }
        })
        .child(glyph(ui, p, still));
    let button = if on { button.fill(c.pressed) } else { button };
    let button = match marking(ui, p) {
        Some((why, dot)) => {
            button
                .description(why)
                .child(dot.pin(None, Some(4.0), Some(4.0), None))
        }
        None => button,
    };
    Some(
        rune_kit::Tooltip::new(format!("{KEY}-tip"))
            .trigger(button)
            .text(p.k, tr("Assistant"))
            .placement(rune_kit::Placement::Right)
            .open(ui.sidebar_tip == Some(KEY) && ui.open.is_none())
            .build(p.k, layer),
    )
}
