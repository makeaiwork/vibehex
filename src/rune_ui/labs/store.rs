//! Labs: the search and view switch stay in the toolbar. Discover leads
//! with what fits the person and the newest labs, then every lab under its
//! group's header, which folds it. A filter opens every matching group
//! without changing the saved disclosures.
//! VibeHex: the labs stay cards in two columns (the owner's choice of
//! 2026-12-22) where Hex draws rows, with Fits you above them, a star on
//! the labs VibeHex added or reworked, and a chip that keeps those.

use rune::{El, Tx, col, el, row, text};
use rune_kit::{Button, ButtonVariant, TextInput};

use super::super::Ui;
use super::super::controls::{self, DESCRIPTION, METRICS, Paint, PushSize, segmented_tx};
use super::super::list_detail::{FOLDED, UNFOLDED};
use super::super::lists::{Tone, tone_tag};
use super::{Row, Star, Tab, extras, flip, group, row_key, shown};
use crate::desktop::i18n::tr;
use crate::labs::Group;
use crate::rune_ui::{Menu as OpenMenu, settings::toggle_menu};
use rune_kit::{Menu, MenuItem, Placement};

/// The search field at the title bar's end.
pub(in crate::rune_ui) fn search_field(ui: &Ui, p: Paint) -> El {
    let width = if p.viewport.0 > 0.0 {
        let panel_w = p.viewport.0 - super::super::sidebar::sidebar_width(p) - 8.0;
        if panel_w < 380.0 {
            SEARCH_WIDTH.min((panel_w - 2.0 * controls::page_edge(p)).max(120.0))
        } else {
            SEARCH_WIDTH.min((panel_w - 280.0).max(96.0))
        }
    } else {
        SEARCH_WIDTH
    };
    let mut field = TextInput::new(&ui.lab_store.search)
        .placeholder(tr("Search labs"))
        .width(Some(width))
        .leading_icon(p.k.glyph.search)
        .on_edit(|ui: &mut Ui| &mut ui.lab_store.search);
    if !ui.lab_store.search.text.is_empty() {
        field = field.clear_button().on_action(|ui: &mut Ui, tx: &mut Tx| {
            tx.settle();
            ui.lab_store.search.clear();
        });
    }
    field.build(p.k).key("labs-search").shrink().min_w(72.0)
}

const SEARCH_WIDTH: f32 = 220.0;
/// Between cards, across and down.
pub(super) const GAP: f32 = 8.0;

/// Discover and Enabled, beside the title as every pane's views are.
pub(in crate::rune_ui) fn tabs(ui: &Ui, p: Paint) -> El {
    let selected = match ui.lab_store.tab {
        Tab::Discover => 0,
        Tab::On => 1,
    };
    segmented_tx(
        p,
        "labs-tab",
        tr("View"),
        &[tr("Discover"), tr("Enabled")],
        selected,
        |ui: &mut Ui, index: usize, tx: &mut Tx| {
            tx.settle();
            ui.lab_store.tab = if index == 0 { Tab::Discover } else { Tab::On };
        },
    )
}

/// The page under the title bar: the chips, then the scrolling cards.
/// VibeHex: `cx` is optional (only the chips' width reads it), so
/// Assistant's place probe can draw the page without a frame.
pub(in crate::rune_ui) fn page(
    ui: &Ui,
    p: Paint,
    cx: Option<&rune::Cx<Ui>>,
    layer: &mut Vec<El>,
) -> El {
    let rows = shown(ui);
    let store = &ui.lab_store;
    let query = store.search.text.trim();
    let fold = search_fold();
    let newest = rows.iter().map(|row| row.lab.added()).max().unwrap_or(0);
    let is_new = |row: &Row| newest > 0 && row.lab.added() == newest;
    let mut content = controls::page(p, "content");
    let browsing = store.tab == Tab::Discover && !store.chosen() && query.is_empty();
    // Labs in Fits you and New in Labs aren't repeated below them.
    let mut featured_labs = Vec::new();
    if browsing {
        if let Some(group) = super::fits::group(ui, p, &rows, layer) {
            featured_labs = super::fits::labs(ui, &rows);
            content = content.child(group);
        }
        let mut featured: Vec<&Row> = rows
            .iter()
            .filter(|row| is_new(row) && !featured_labs.contains(&row.lab))
            .collect();
        featured.sort_by_key(|row| std::cmp::Reverse((row.lab.added(), row.lab.index())));
        featured.truncate(2);
        featured_labs.extend(featured.iter().map(|row| row.lab));
        if !featured.is_empty() {
            content = content.child(
                section("new")
                    .child(heading(p, "new-heading", tr("New in Labs")))
                    .child(pair(
                        "featured",
                        featured
                            .into_iter()
                            .map(|row| card(ui, p, row, (true, true), None, layer))
                            .collect(),
                    )),
            );
        }
    }
    let matching: Vec<&Row> = rows
        .iter()
        .filter(|row| store.tab == Tab::Discover || row.on)
        .filter(|row| store.group.is_none_or(|group| row.group == group))
        .filter(|row| !store.vibehex || row.lab.star().is_some())
        .filter(|row| matches(row, query, fold, ui.platform.caps.recording_options))
        .filter(|row| !featured_labs.contains(&row.lab))
        .collect();
    if matching.is_empty() {
        let empty = if store.tab == Tab::On && query.is_empty() {
            tr("Nothing turned on yet")
        } else {
            tr("No labs match")
        };
        content = content.child(
            col().key("empty").py(48.0).center().child(
                text(empty)
                    .key("empty-copy")
                    .font(p.k.ty.ui)
                    .color(p.muted()),
            ),
        );
    } else {
        // A search or chip shows every match, whatever its group's fold.
        let filtering = !query.is_empty() || store.chosen();
        for group in Group::ALL {
            let members: Vec<&Row> = matching
                .iter()
                .copied()
                .filter(|row| row.group == group)
                .collect();
            if members.is_empty() {
                continue;
            }
            let open = filtering || group::open(ui, group, &rows);
            let mut section = section(&format!("section-{}", group.id())).child(group_header(
                p,
                group,
                members.len(),
                open,
                filtering,
            ));
            if open {
                let mut grid = col().key(format!("grid-{}", group.id())).gap(GAP);
                for (index, pair_rows) in members.chunks(2).enumerate() {
                    grid = grid.child(pair(
                        &format!("grid-row{index}"),
                        pair_rows
                            .iter()
                            .map(|row| card(ui, p, row, (is_new(row), false), None, layer))
                            .collect(),
                    ));
                }
                section = section.child(grid);
            }
            content = content.child(section);
        }
    }
    content = content.child(footer(p));
    col()
        .key("labs-store")
        .grow(1.0)
        .shrink()
        .min_h(0.0)
        .child(chips(
            ui,
            p,
            &rows,
            cx.and_then(|cx| cx.layout_with("labs-store/chips", |r| r[2]))
                .unwrap_or_default(),
            layer,
        ))
        .child(super::super::faded_body(
            p.k,
            "scroll",
            content,
            super::super::SHEET_FADE,
        ))
}

fn search_fold() -> rune_kit::search::Fold {
    let tag = if tr("Language") == "Dil" { "tr" } else { "en" };
    rune_kit::search::Fold::for_language(tag)
}

/// Whether `row` matches a search query under Unicode and accent folding.
fn matches(row: &Row, query: &str, fold: rune_kit::search::Fold, options: bool) -> bool {
    let note = row.note.as_deref().unwrap_or("");
    query.is_empty()
        || super::super::find_popover::matches_lab(super::SearchEntry::for_card(row, options), query)
        || fold.contains(note, query)
        // Dev folds the screenshot companions into the Screenshots card, so
        // searching their own names finds that card too.
        || (row.lab == super::Lab::Feature(crate::labs::Feature::Screenshots)
            && crate::dev_build::is_dev_build()
            && [
                crate::labs::Feature::ScreenshotAutoClose,
                crate::labs::Feature::UnifiedCapture,
            ]
            .iter()
            .any(|feature| fold.contains(tr(feature.title()), query)))
}

/// A heading over its cards, as far apart as a settings section's label
/// and card; sections sit `section_gap` apart.
fn section(key: &str) -> El {
    col().key(key).gap(METRICS.label_gap)
}

fn heading(p: Paint, key: &str, title: &str) -> El {
    p.section_label(title).key(key)
}

/// Two cards side by side, equally wide; a lone card keeps half the row.
pub(super) fn pair(key: &str, cards: Vec<El>) -> El {
    row()
        .key(key)
        .gap(GAP)
        .equal_columns(2)
        .items_stretch()
        .children(cards.into_iter().map(|card| card.min_w(0.0)))
}

/// A group's header: its name and count. While browsing it is a button
/// with a chevron that folds the group (remembered); under a search or
/// chip it is a plain heading.
fn group_header(p: Paint, group: Group, count: usize, open: bool, filtering: bool) -> El {
    let c = &p.k.c;
    let name = group::name(group);
    let mut header = row()
        .key(format!("group-{}", group.id()))
        .gap(6.0)
        .center_y()
        .child(heading(p, "label", name).a11y_hidden())
        .child(
            text(count.to_string())
                .key("count")
                .font(p.k.ty.small)
                .color(p.faint())
                .a11y_hidden(),
        );
    if filtering {
        return header.role("heading").level(2).label(name);
    }
    header = header
        .child(
            rune::icon(if open { &UNFOLDED } else { &FOLDED }, 14.0)
                .key("chevron")
                .color(c.icon_muted)
                .a11y_hidden(),
        )
        .role("button")
        .label(name)
        .expanded(open)
        .focusable(true)
        .focus_ring(2.0, 0.0, c.border_focus)
        .radius(p.k.radius.sm)
        .hover(c.hover)
        .press(c.pressed)
        .on_press(move |ui: &mut Ui| group::fold(ui, group));
    // As wide as its words, with the hover fill just past them.
    row()
        .key(format!("group-{}-slot", group.id()))
        .role("none")
        .my(-2.0)
        .ml(-4.0)
        .child(header.px(4.0).py(2.0))
}

const CHIP_PX: f32 = 7.0;
const COUNT_GAP: f32 = 4.0;
const CHIP_GAP: f32 = 4.0;

/// All and the selected category always stay on the row. Measure the translated
/// labels and counts with the same fonts and insets the pills use to draw.
/// VibeHex: its starred labs' chip comes after the groups and is pinned: it
/// never folds into More….
fn chips(ui: &Ui, p: Paint, rows: &[Row], width: f32, layer: &mut Vec<El>) -> El {
    let store = &ui.lab_store;
    let selected = (!store.vibehex).then_some(store.group).flatten();
    let more = format!("{}…", tr("More"));
    let frame = 2.0 * (CHIP_PX + p.hair);
    let label_width = |s: &str| rune::text::measure(s, &[], p.k.ty.ui, None).0;
    let pill_width = |s: &str, count: usize| {
        frame
            + label_width(s)
            + COUNT_GAP
            + rune::text::measure(&count.to_string(), &[], p.k.ty.small, None).0
    };
    let all = tr("All");
    let mut bar = row()
        .key("chips")
        .role("radiogroup")
        .label(tr("Category"))
        .px(controls::page_edge(p))
        .pt(tune!(p, title_gap, super::super::list_detail::TITLE_GAP))
        .pb(super::super::list_detail::BODY_TOP)
        .gap(CHIP_GAP)
        .child(chip(
            p,
            "chip-all",
            all,
            rows.len(),
            selected.is_none() && !store.vibehex,
            Chip::All,
        ));
    let mut groups = Vec::new();
    for group in Group::ALL {
        let count = rows.iter().filter(|row| row.group == group).count();
        if count > 0 || selected == Some(group) {
            groups.push((
                group,
                count,
                CHIP_GAP + pill_width(group::name(group), count),
            ));
        }
    }
    let ours = rows.iter().filter(|row| row.lab.star().is_some()).count();
    let mut room = width - 2.0 * controls::page_edge(p) - pill_width(all, rows.len());
    if ours > 0 {
        room -= CHIP_GAP + pill_width("VibeHex", ours);
    }
    let overflow = groups.iter().map(|g| g.2).sum::<f32>() > room;
    if overflow {
        room -= CHIP_GAP + frame + label_width(&more);
    }
    if let Some(g) = groups.iter().find(|g| Some(g.0) == selected) {
        room -= g.2;
    }
    // Keep a stable prefix as the window narrows. A later short name
    // must not jump past a category that moved to More. The selected
    // category already has its space reserved above.
    let mut hidden = Vec::new();
    for (group, count, cost) in groups {
        let chosen = Some(group) == selected;
        if overflow && !chosen && (!hidden.is_empty() || cost > room) {
            hidden.push((group, count));
            continue;
        }
        if !chosen {
            room -= cost;
        }
        bar = bar.child(chip(
            p,
            &format!("chip-{}", group.id()),
            group::name(group),
            count,
            chosen,
            Chip::Group(group),
        ));
    }
    if ours > 0 {
        bar = bar.child(chip(
            p,
            "chip-vibehex",
            "VibeHex",
            ours,
            store.vibehex,
            Chip::VibeHex,
        ));
    }
    if hidden.is_empty() {
        return bar;
    }
    const MENU: OpenMenu = OpenMenu::Pick("labs-more");
    let open = ui.open == Some(MENU);
    let trigger = chip_frame(p, false)
        .key("chip-more")
        .role("button")
        .label(&more)
        .expanded(open)
        .child(text(more).key("label").font(p.k.ty.ui).color(p.muted()))
        .on_press(|ui: &mut Ui| toggle_menu(ui, MENU));
    let mut menu = Menu::new("labs-more")
        .trigger(trigger)
        .placement(Placement::BottomEnd)
        .gutter(4.0)
        .open(open)
        .on_close(|ui: &mut Ui| ui.open = None);
    for (group, count) in hidden {
        menu = menu.item(
            MenuItem::new(group::name(group))
                .shortcut(count.to_string())
                .on_select_tx(move |ui: &mut Ui, tx| {
                    tx.settle();
                    ui.open = None;
                    ui.lab_store.group = Some(group);
                    ui.lab_store.vibehex = false;
                }),
        );
    }
    bar.child(menu.build(p.k, layer))
}

/// What a chip keeps: everything, one group, or VibeHex's starred labs.
#[derive(Clone, Copy)]
enum Chip {
    All,
    Group(Group),
    VibeHex,
}

fn chip(p: Paint, key: &str, label: &str, count: usize, selected: bool, pick: Chip) -> El {
    chip_frame(p, selected)
        .key(key)
        .role("radio")
        .label(label)
        .checked(selected)
        .child(text(label).key("label").font(p.k.ty.ui).color(if selected {
            p.text()
        } else {
            p.muted()
        }))
        .child(
            text(count.to_string())
                .key("count")
                .font(p.k.ty.small)
                .color(p.faint()),
        )
        .on_press(move |ui: &mut Ui, tx: &mut Tx| {
            tx.settle();
            let store = &mut ui.lab_store;
            store.group = match pick {
                Chip::Group(group) => Some(group),
                Chip::All | Chip::VibeHex => None,
            };
            store.vibehex = matches!(pick, Chip::VibeHex);
        })
}

fn chip_frame(p: Paint, selected: bool) -> El {
    let c = &p.k.c;
    let chip = row()
        .h(METRICS.row_h_compact)
        .px(CHIP_PX)
        .gap(COUNT_GAP)
        .center_y()
        .radius(p.k.radius.md)
        .border(
            p.hair,
            if selected {
                c.border_base
            } else {
                c.border_weak
            },
        )
        .focusable(true)
        .focus_ring(2.0, 0.0, c.border_focus)
        .hover(c.hover)
        .press(c.pressed);
    if selected {
        chip.fill(p.selection())
    } else {
        chip
    }
}

/// One lab as a card: tile, name and tags on one line, up to two lines of
/// description, its switch, and while on any settings of its own. A note
/// under the description may run to three lines, so a caveat such as where
/// the text goes is never cut short. `featured` cards sit under New in Labs
/// or Fits you, so they carry no New tag; one under Fits you says what it
/// changes for the person (`for_you`), as one line that opens, and has a
/// quiet × that takes it out of the group.
pub(super) fn card(
    ui: &Ui,
    p: Paint,
    entry: &Row,
    (new, featured): (bool, bool),
    for_you: Option<super::fits::ForYou>,
    layer: &mut Vec<El>,
) -> El {
    let c = &p.k.c;
    let lab = entry.lab;
    let mut tags = Vec::new();
    if new && !featured {
        tags.push(tone_tag(p, "new-tag", tr("New"), Tone::Accent));
    }
    if lab.audience() == crate::labs::Audience::Dev {
        tags.push(tone_tag(p, "dev-tag", tr("Dev"), Tone::Neutral));
    }
    if let Some(star) = lab.star() {
        tags.push(vibehex_star(p, star));
    }
    let title = row()
        .key("title-row")
        .min_w(0.0)
        .gap(6.0)
        .center_y()
        .child(super::super::assistant::places::lit_quiet(
            p,
            entry.title,
            text(entry.title)
                .key("title")
                .font(p.k.ty.ui_medium)
                .color(p.text())
                .truncate()
                .shrink()
                .min_w(0.0),
        ))
        .children(tags)
        .child(el().key("spacer").grow(1.0).min_w(8.0))
        .child(lab_switch(p, entry).key(row_key(lab)))
        .children(
            for_you
                .as_ref()
                .map(|fit| super::fits::dismiss_button(p, fit)),
        );
    // The description runs under the switch too.
    let mut copy = col()
        .key("copy")
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .gap(2.0)
        .child(title)
        .child(
            text(entry.about.clone())
                .key("description")
                .font(DESCRIPTION)
                .color(p.muted())
                .max_lines(2),
        );
    if let Some(note) = &entry.note {
        copy = copy.child(
            text(note.clone())
                .key("note")
                .font(DESCRIPTION)
                .color(p.muted())
                .max_lines(3),
        );
    }
    if let Some(extras) = extras(ui, p, entry, layer) {
        copy = copy.child(extras.mt(8.0));
    }
    let key = match (for_you.is_some(), featured) {
        (true, _) => format!("lab-fits-{}", lab.id()),
        (false, true) => format!("lab-featured-{}", lab.id()),
        (false, false) => format!("lab-card-{}", lab.id()),
    };
    // The lab an answer's link opened: a soft warm tint and a ring, so it
    // shows among its neighbours (never a side bar).
    let named = super::super::assistant::places::names(ui, entry.title);
    let (fill, border) = if named {
        (
            (p.k.alpha(p.warning(), 0.08), 1.0),
            p.k.alpha(p.warning(), 0.6),
        )
    } else {
        ((c.bg_base, p.hair), c.border_weak)
    };
    let top = row()
        .gap(10.0)
        .items_start()
        .child(crate::rune_ui::icons::tile(p, entry.icon, TILE))
        .child(copy);
    // Under Fits you the card is its usual row, then Assistant's line.
    let card = match for_you {
        Some(fit) => col()
            .gap(6.0)
            .child(top.key("top"))
            .child(super::fits::line(p, lab, &fit)),
        None => top,
    };
    card.key(key)
        .role("group")
        .label(entry.title)
        .padding(CARD_PADDING)
        .radius(p.k.radius.lg)
        .fill(fill.0)
        .border(
            fill.1,
            if flashing(ui, lab.id()) {
                c.border_focus
            } else {
                border
            },
        )
}

/// Whether a Labs link just named this lab.
fn flashing(ui: &Ui, id: &str) -> bool {
    ui.lab_store
        .flash
        .is_some_and(|(linked, at)| linked == id && at.elapsed() < super::FLASH)
}

/// The star beside a lab VibeHex added or reworked; hovering it says which.
fn vibehex_star(p: Paint, star: Star) -> El {
    let says = match star {
        Star::Added => tr("Added in VibeHex"),
        Star::Reworked => tr("Reworked in VibeHex"),
    };
    col()
        .key("vibehex")
        .role("image")
        .label(says)
        .help(says)
        .child(rune::icon(&rune_kit::glyphs::STAR_FILLED, 10.0).color(p.k.c.warning.icon))
}

const CARD_PADDING: f32 = 12.0;
pub(super) const TILE: f32 = 32.0;

/// A lab's switch: it flips the lab; a locked lab's is disabled.
fn lab_switch(p: Paint, entry: &Row) -> El {
    let lab = entry.lab;
    controls::switch(entry.on)
        .label(entry.title)
        .hide_label()
        .disabled(entry.locked)
        .on_toggle(move |ui: &mut Ui| flip(ui, lab))
        .build(p.k)
        .size(44.0, 20.0)
        .justify_end()
}

/// What Labs is, Run setup again, and Send feedback.
fn footer(p: Paint) -> El {
    let run = Button::new(tr("Run setup again"))
        .variant(ButtonVariant::Ghost)
        .on_press(|ui: &mut Ui, tx: &mut Tx| {
            if let Err(error) = super::super::onboarding_kit::live::restart(ui, tx) {
                ui.error = Some(error);
            }
        })
        .build_small_push(p.k)
        .key("restart-onboarding");
    row()
        .key("footer")
        .gap(8.0)
        .center_y()
        .child(
            text(tr("Unfinished features. They may change or break."))
                .key("lede")
                .font(DESCRIPTION)
                .color(p.muted())
                .wrap()
                .grow(1.0)
                .shrink(),
        )
        .child(run)
        .child(feedback_button(p, "send-feedback", ButtonVariant::Neutral))
}

/// Opens Labs' feedback form.
fn feedback_button(p: Paint, key: &str, variant: ButtonVariant) -> El {
    Button::new(tr("Send feedback"))
        .variant(variant)
        .on_press(|ui: &mut Ui| {
            if ui.live()
                && let Err(error) = crate::desktop::opencode_catalog::open_url(
                    &crate::labs::feedback_mailto(crate::VERSION),
                )
            {
                ui.error = Some(format!("{error:#}"));
            }
        })
        .build_small_push(p.k)
        .key(key)
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;
    use crate::rune_ui::{AppSettings, SCENES, Service, deep_link, offscreen, view};
    use rune::text::TextSystem;
    use rune::{Env, Key, KeyEvent, Mods, Runtime};

    #[test]
    fn a_link_to_an_overflow_category_puts_it_on_the_single_chip_row() {
        let mut ui = Ui::with(AppSettings::default(), Service::Fixture(Vec::new()));
        SCENES
            .iter()
            .find(|(name, _)| *name == "mac-labs")
            .unwrap()
            .1(&mut ui);
        let text = TextSystem::new(rune_theme_opencode::FONTS, rune_theme_opencode::FAMILIES);
        // Narrow enough that the chips overflow into More.
        let mut rt = offscreen::runtime(ui, view, (700.0, 560.0), Env::new(true, 2.0), text);
        settle(&mut rt);
        assert!(rt.find("chip-more").is_some());
        assert!(rt.find("chip-models").is_none());
        let target = deep_link::parse("hex://labs?category=models&tab=on&search=model", "hex")
            .unwrap()
            .unwrap();
        rt.update(|ui, tx| deep_link::open(ui, target, tx));
        settle(&mut rt);
        assert_eq!(rt.state.lab_store.group, Some(Group::Models));
        assert_eq!(rt.state.lab_store.tab, Tab::On);
        assert_eq!(rt.state.lab_store.search.text, "model");
        let (_, y) = rt.find("chip-all").unwrap();
        assert_eq!(rt.find("chip-models").unwrap().1, y);
        assert_eq!(rt.find("chip-more").unwrap().1, y);
    }

    #[test]
    fn labs_search_clears_across_the_titlebar_button_and_keeps_typing() {
        // Unlike the Linux golden suite, this runs on macOS too, with the
        // real pane_header's window_drag region. The native band overlaps
        // the upper half of the search button.
        for dark in [false, true] {
            for fraction in [0.05, 0.5, 0.95] {
                for from_link in [false, true] {
                    let mut ui = Ui::with(AppSettings::default(), Service::Fixture(Vec::new()));
                    SCENES
                        .iter()
                        .find(|(name, _)| *name == "mac-labs")
                        .unwrap()
                        .1(&mut ui);
                    for group in crate::labs::Group::ALL {
                        ui.settings.labs.groups.insert(group.id().to_string(), true);
                    }
                    let text =
                        TextSystem::new(rune_theme_opencode::FONTS, rune_theme_opencode::FAMILIES);
                    let mut rt =
                        offscreen::runtime(ui, view, (980.0, 4000.0), Env::new(dark, 2.0), text);
                    rt.set_native_titlebar_band(28.0);
                    settle(&mut rt);
                    if from_link {
                        let target = deep_link::parse("hex://labs?search=live%20text", "hex")
                            .unwrap()
                            .unwrap();
                        rt.update(|ui, tx| deep_link::open(ui, target, tx));
                        settle(&mut rt);
                    }
                    let (x, y) = rt.find("labs-search/value/input").unwrap();
                    rt.pointer_down(x, y);
                    rt.pointer_up(x, y);
                    if !from_link {
                        rt.key(KeyEvent {
                            key: Key::Text("live text".into()),
                            mods: Mods::default(),
                        });
                    }
                    settle(&mut rt);
                    assert_eq!(rt.state.lab_store.search.text, "live text");
                    assert!(rt.find("lab-card-live-text").is_some());
                    assert!(rt.find("lab-card-mouse-shortcuts").is_none());
                    let button = rt
                        .elements()
                        .into_iter()
                        .find(|e| e.path.ends_with("labs-search/action"))
                        .unwrap()
                        .rect;
                    assert!(button[1] < 28.0 && button[1] + button[3] > 28.0);
                    let (x, y) = (
                        button[0] + button[2] / 2.0,
                        button[1] + button[3] * fraction,
                    );
                    rt.pointer_down(x, y);
                    assert!(
                        rt.take_titlebar_action().is_none(),
                        "clear must not drag at y={y}"
                    );
                    rt.pointer_up(x, y);
                    settle(&mut rt);
                    assert!(
                        rt.state.lab_store.search.text.is_empty(),
                        "clear at y={y}, dark={dark}, link={from_link}"
                    );
                    assert!(rt.find("lab-card-mouse-shortcuts").is_some());
                    assert!(rt.state.lab_store.search.focused);
                    rt.key(KeyEvent {
                        key: Key::Text("mouse".into()),
                        mods: Mods::default(),
                    });
                    settle(&mut rt);
                    assert_eq!(rt.state.lab_store.search.text, "mouse");
                    assert!(rt.find("lab-card-live-text").is_none());
                    assert!(rt.find("lab-card-mouse-shortcuts").is_some());
                }
            }
        }
    }

    /// VibeHex: a lab VibeHex added carries a star whose words say so, and
    /// the VibeHex chip keeps those labs alone.
    #[test]
    fn the_star_says_vibehex_added_it() {
        let mut ui = Ui::with(AppSettings::default(), Service::Fixture(Vec::new()));
        SCENES
            .iter()
            .find(|(name, _)| *name == "mac-labs")
            .unwrap()
            .1(&mut ui);
        for group in crate::labs::Group::ALL {
            ui.settings.labs.groups.insert(group.id().to_string(), true);
        }
        let text = TextSystem::new(rune_theme_opencode::FONTS, rune_theme_opencode::FAMILIES);
        let mut rt = offscreen::runtime(ui, view, (980.0, 6000.0), Env::new(false, 2.0), text);
        settle(&mut rt);
        let star = |rt: &Runtime<Ui>, id: &str| {
            let cards = ["card", "featured", "fits"].map(|kind| format!("/lab-{kind}-{id}/"));
            rt.elements()
                .into_iter()
                .find(|e| {
                    !e.exiting
                        && e.path.ends_with("/vibehex")
                        && cards.iter().any(|card| e.path.contains(card.as_str()))
                })
                .and_then(|e| e.label)
        };
        assert_eq!(
            star(&rt, "stop-shortcut").as_deref(),
            Some("Added in VibeHex")
        );
        // The reworked labs are part of the app now, so no card says it.
        assert!(
            !crate::labs::Feature::ALL
                .into_iter()
                .any(|feature| feature.vibehex_reworked() && feature.listed())
        );
        assert_eq!(star(&rt, "live-text"), None, "a Hex lab has no star");
        let (x, y) = rt.find("chip-vibehex").expect("the VibeHex chip");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        settle(&mut rt);
        assert!(rt.state.lab_store.vibehex);
        assert!(star(&rt, "stop-shortcut").is_some());
        assert!(star(&rt, "russian-vibe-coding").is_some());
        assert!(rt.find("lab-card-live-text").is_none());
    }

    fn settle(rt: &mut Runtime<Ui>) {
        rt.settle_all();
        rt.frame(0.0);
    }
}

#[cfg(test)]
mod search_tests {
    use super::*;

    struct RestoreLanguage;

    impl Drop for RestoreLanguage {
        fn drop(&mut self) {
            crate::desktop::i18n::apply(Some("en"));
        }
    }

    fn row(title: &'static str, about: &'static str, note: Option<&str>) -> Row {
        Row {
            lab: super::super::Lab::Feature(crate::labs::Feature::LiveText),
            icon: &rune_theme_opencode::icons::CHECK,
            title,
            about: std::borrow::Cow::Borrowed(about),
            note: note.map(str::to_owned),
            on: false,
            locked: false,
            group: Group::Models,
        }
    }

    #[test]
    fn matches_accents_sharp_s_and_turkish_i() {
        let card = row("Słownik", "Dictée au café", Some("Schriftgröße"));
        let fold = search_fold();
        assert!(matches(&card, "slownik", fold, false));
        assert!(matches(&card, "cafe", fold, false));
        assert!(matches(&card, "ss", fold, false));
        assert!(!matches(&card, "słowniki", fold, false));

        let _restore = RestoreLanguage;
        crate::desktop::i18n::apply(Some("tr"));
        let tr_fold = search_fold();
        let tr_dotless = row("Işık", "Parlaklık", None);
        let tr_dotted = row("İstanbul", "Saat dilimi", None);
        assert!(matches(&tr_dotless, "I", tr_fold, false));
        assert!(!matches(&tr_dotted, "I", tr_fold, false));
        assert!(matches(&tr_dotted, "İ", tr_fold, false));
        assert!(matches(&tr_dotted, "i", tr_fold, false));
    }
}
