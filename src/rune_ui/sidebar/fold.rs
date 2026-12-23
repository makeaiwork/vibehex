//! VibeHex: the sidebar folded into a column of icons (Labs › Collapsible
//! sidebar, part of the base), Close and Open sidebar, their tooltips, and
//! What's new's newspaper, which both shapes of the sidebar draw.

use super::*;

/// The folded sidebar's width, as the mockups draw it.
pub(super) const WIDTH: f32 = 56.0;
/// Its buttons: as wide as a tile with room around it, as tall as the items.
const BUTTON: (f32, f32) = (36.0, sidebar_v2::ITEM_H);
/// Close sidebar and the newspaper.
const SMALL: f32 = 28.0;

/// The sidebar can fold into icons.
pub(super) fn foldable(ui: &Ui) -> bool {
    crate::labs::Feature::CollapsibleSidebar.on(&ui.settings)
}

/// The sidebar shows as its narrow column of icons.
pub(in crate::rune_ui) fn folded(ui: &Ui) -> bool {
    foldable(ui) && ui.settings.labs.sidebar_collapsed
}

/// Folds the sidebar into icons, or opens it again, and keeps it so.
fn fold(ui: &mut Ui, folded: bool) {
    ui.sidebar_tip = None;
    ui.update(|settings| settings.labs.sidebar_collapsed = folded);
}

/// Opens a folded sidebar with its search field ready to type in: the
/// rail's magnifier, and ⌘F while folded.
pub(in crate::rune_ui) fn open_search(ui: &mut Ui) {
    if folded(ui) {
        fold(ui, false);
    }
    find_popover::sidebar::focus(ui);
}

/// `trigger` with a tooltip saying `words` while the pointer is on it and
/// no menu is open.
fn tip(
    ui: &Ui,
    p: Paint,
    key: &'static str,
    words: &str,
    placement: rune_kit::Placement,
    trigger: El,
    layer: &mut Vec<El>,
) -> El {
    let trigger = trigger.on_hover_change(move |ui: &mut Ui, inside, _| {
        if inside {
            ui.sidebar_tip = Some(key);
        } else if ui.sidebar_tip == Some(key) {
            ui.sidebar_tip = None;
        }
    });
    rune_kit::Tooltip::new(format!("{key}-tip"))
        .trigger(trigger)
        .text(p.k, words)
        .placement(placement)
        .open(ui.sidebar_tip == Some(key) && ui.open.is_none())
        .build(p.k, layer)
}

/// A quiet button of the sidebar: `size`, the hover, the press and the
/// focus ring, with its name for assistive technology.
fn quiet(p: Paint, key: &'static str, label: &str, size: (f32, f32), radius: f32) -> El {
    let c = &p.k.c;
    row()
        .key(key)
        .role("button")
        .label(label)
        .size(size.0, size.1)
        .center()
        .radius(radius)
        .hover(c.hover)
        .press(c.pressed)
        .focusable(true)
        .focus_ring(2.0, -2.0, c.border_focus)
}

/// Close sidebar, at the brand row's right end.
pub(super) fn close_button(ui: &Ui, p: Paint, layer: &mut Vec<El>) -> El {
    let words = tr("Close sidebar");
    let button = quiet(p, "sidebar-close", words, (SMALL, SMALL), p.k.radius.md)
        .child(
            icon(&CLOSE_SIDEBAR_ICON, 16.0)
                .key("icon")
                .color(p.k.c.icon_muted),
        )
        .on_press(|ui: &mut Ui| fold(ui, true));
    let below = rune_kit::Placement::Bottom;
    tip(ui, p, "sidebar-close", words, below, button, layer)
}

/// What's new: the newspaper, with a dot after an update until it opens
/// (`whats_new::dotted`).
pub(super) fn news_button(
    ui: &Ui,
    p: Paint,
    placement: rune_kit::Placement,
    layer: &mut Vec<El>,
) -> El {
    let c = &p.k.c;
    let pane = Pane::WhatsNew;
    let on = ui.pane == pane && !ui.labs_open;
    let mut button = quiet(p, pane.key(), pane.title(), (SMALL, SMALL), p.k.radius.md)
        .child(icon(&NEWS_ICON, 17.0).key("icon").color(if on {
            c.icon_base
        } else {
            c.icon_muted
        }))
        .on_press(move |ui: &mut Ui, tx: &mut Tx| ui.select_pane(pane, tx));
    if on {
        button = button.fill(c.pressed);
    }
    if let Some(version) = whats_new::dotted(ui) {
        button = button
            .description(crate::desktop::i18n::tr_fill("Updated to {}", version))
            .child(corner_dot(p, "mark", 3.0));
    }
    tip(ui, p, pane.key(), pane.title(), placement, button, layer)
}

/// The accent dot at a button's top right corner.
fn corner_dot(p: Paint, key: &'static str, inset: f32) -> El {
    controls::status_dot(p.accent())
        .key(key)
        .pin(None, Some(inset), Some(inset), None)
}

/// One of the folded sidebar's buttons: `lead`, its name only as a tooltip
/// and the accessible label.
fn rail_item(p: Paint, key: &'static str, lead: El, label: &str, on: bool) -> El {
    let item = quiet(p, key, label, BUTTON, sidebar_v2::RADIUS).child(lead);
    if on { item.fill(p.k.c.pressed) } else { item }
}

/// The folded sidebar's top: VibeHex's logo, which turns into Open sidebar
/// while the pointer is on it.
fn open_button(p: Paint) -> El {
    let c = &p.k.c;
    quiet(
        p,
        "sidebar-open",
        tr("Open sidebar"),
        BUTTON,
        sidebar_v2::RADIUS,
    )
    .hover_group()
    .child(super::brand::mark(p, "logo", super::brand::MARK_SIZE).group_opacity(1.0, 0.0))
    .child(
        row()
            .key("open")
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .center()
            .group_opacity(0.0, 1.0)
            .child(
                icon(&OPEN_SIDEBAR_ICON, 16.0)
                    .key("icon")
                    .color(c.icon_base),
            ),
    )
    .on_press(|ui: &mut Ui| fold(ui, false))
}

/// The folded sidebar: Open sidebar, Search, every pane, Labs, and About as
/// icons, and at the bottom an update to take, the newspaper, and Assistant.
pub(super) fn rail(ui: &Ui, p: Paint, still: bool, layer: &mut Vec<El>) -> El {
    let right = rune_kit::Placement::Right;
    let open = open_button(p);
    let open = tip(
        ui,
        p,
        "sidebar-open",
        tr("Open sidebar"),
        right,
        open,
        layer,
    );
    let search = rail_item(
        p,
        "sidebar-find",
        sidebar_v2::search_icon(p),
        tr("Search settings"),
        false,
    )
    .on_press(open_search);
    let search = tip(ui, p, "sidebar-find", tr("Search"), right, search, layer);
    let mut items = col().key("nav").items_center().child(search);
    for pane in labs::main_panes(ui) {
        items = items.child(pane_item(ui, p, pane, layer));
    }
    let labs_lead = sidebar_v2::tile(p, "nav-labs", &labs::LABS_ICON);
    let labs = rail_item(p, "nav-labs", labs_lead, tr("Labs"), ui.labs_open).on_press(
        |ui: &mut Ui, tx: &mut Tx| {
            if !ui.labs_open {
                labs::open(ui, tx);
            }
        },
    );
    items = items
        .child(tip(ui, p, "nav-labs", tr("Labs"), right, labs, layer))
        .child(pane_item(ui, p, Pane::About, layer));
    title_bar(col())
        .key("sidebar")
        .role("navigation")
        .w(WIDTH)
        .h_full()
        .pt(SIDEBAR_TOP - (BUTTON.1 - super::brand::HEADER_HEIGHT) / 2.0)
        .pb(BOTTOM)
        .items_center()
        .child(open.mb(4.0))
        .child(
            col()
                .key("nav-scroll")
                .w_full()
                .items_center()
                .grow(1.0)
                .shrink()
                .min_h(0.0)
                .clip_soft(0.0)
                .scroll(ScrollSpec::default())
                .child(items),
        )
        .children(update_item(ui, p, layer))
        .child(news_button(ui, p, right, layer).mt(6.0))
        .children(super::assistant::nav::rail_item(ui, p, still, layer).map(|item| item.mt(6.0)))
}

fn pane_item(ui: &Ui, p: Paint, pane: Pane, layer: &mut Vec<El>) -> El {
    let on = ui.pane == pane && !ui.labs_open;
    let lead = sidebar_v2::tile(p, pane.key(), pane.icon());
    let item = rail_item(p, pane.key(), lead, pane.title(), on)
        .on_press(move |ui: &mut Ui, tx: &mut Tx| ui.select_pane(pane, tx));
    let right = rune_kit::Placement::Right;
    tip(ui, p, pane.key(), pane.title(), right, item, layer)
}

/// The folded sidebar's update button, while there is an update to take:
/// with the accent's dot, its words as the tooltip. While a meeting holds
/// the restart back it can't be pressed and says why. The check is About's.
fn update_item(ui: &Ui, p: Paint, layer: &mut Vec<El>) -> Option<El> {
    let (words, action) = sidebar_update::action(ui)?;
    let lead = icon(&icons::REFRESH, 16.0)
        .key("icon")
        .color(p.k.c.icon_muted);
    let item = rail_item(p, "sidebar-update", lead, &words, false);
    let (item, words) = match ui.restart_hold {
        Some(hold) => (item.disabled(true), hold.reason().to_owned()),
        None => (
            item.on_press(move |ui: &mut Ui| ui.send(Request::Desktop(action.clone())))
                .child(corner_dot(p, "dot", 5.0)),
            words,
        ),
    };
    let right = rune_kit::Placement::Right;
    Some(tip(ui, p, "sidebar-update", &words, right, item, layer))
}
