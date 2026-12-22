//! VibeHex's What's new page, at the bottom of the sidebar under Assistant
//! (`sidebar`), fed by VibeHex's own release notes
//! (`assistant::releases`). At the top, Ask Assistant what fits me opens
//! Assistant's "New for you" (`assistant::fresh`). Then a section per
//! release, newest first, headed by its version and date: its highlights
//! in the window's language (Russian in a Russian window, else English),
//! each with Open where it names a place this window has, and under New in
//! Labs the labs it brought, each once, in the release that first named it,
//! as Hex's rows (`lab_row`). Between them, Turned on for everyone lists
//! what the release switched on by itself (`on:`), each with the place to
//! turn it off. A development build shows Next above them;
//! a release shows the releases up to its own.
//!
//! The dot: after an update, the row (and the folded rail's icon) carries
//! the accent dot until the page opens. Opening it on a release records
//! that release (`whats_new.seen`), so the dot is gone across relaunches
//! and the next update brings it back. A release counts as an update when
//! it is newer than the one recorded, or, with none recorded yet, than the
//! version this install ran before (`releases::history`): an install that
//! ran nothing before has seen nothing to call new, so its first release
//! shows no dot, and the next update does. The releases newer than that
//! version carry New on their heading for the rest of the run. A
//! development build has no dot and marks nothing.
//!
//! Folding: the newest release and every new one open with the page; the
//! others show their heading only, which opens them. What the person
//! opens or folds holds until the app quits.

use super::*;
use crate::assistant::releases::{self as notes, Note, highlights::Highlight, order};
use crate::rune_ui::assistant::places::{Known, Spot, open_here};
use crate::rune_ui::list_detail::{FOLDED, UNFOLDED};
use crate::rune_ui::lists::Tone;
use rune::{col, row, text};

/// What the dot and the New marks compare, read once a run.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(in crate::rune_ui) struct Seen {
    read: bool,
    /// The release running; `None` on a development build.
    running: Option<String>,
    /// The release before this run's newest: the one the page was last
    /// opened on, else the one run before. The releases after it are new.
    since: Option<String>,
    /// The sidebar's row carries the dot.
    dot: bool,
    /// The releases opened or folded against their default this run.
    flipped: std::collections::BTreeSet<String>,
}

impl Seen {
    /// At launch: `running` is the release running (none on a development
    /// build), `seen` the one the page was last opened on, `previous` the
    /// version run before this one.
    fn at_launch(running: Option<&str>, seen: Option<&str>, previous: Option<&str>) -> Self {
        let Some(running) = running else {
            return Self {
                read: true,
                ..Self::default()
            };
        };
        let since = seen.or(previous).map(str::to_owned);
        Self {
            read: true,
            running: Some(running.to_owned()),
            dot: since.as_deref().is_some_and(|since| newer(running, since)),
            since,
            ..Self::default()
        }
    }

    /// A scene's: running `running`, the page last opened on `since`.
    pub(in crate::rune_ui) fn scene(running: &str, since: &str) -> Self {
        Self::at_launch(Some(running), Some(since), None)
    }

    /// Whether the release at `index` (newest first), new or not, shows its
    /// highlights and labs: the newest and the new ones do unless folded,
    /// the others when opened.
    fn open(&self, index: usize, version: &str, new: bool) -> bool {
        (index == 0 || new) != self.flipped.contains(version)
    }

    /// Opens a folded release, or folds an open one.
    fn flip(&mut self, version: &str) {
        if !self.flipped.remove(version) {
            self.flipped.insert(version.to_owned());
        }
    }

    /// Whether `version`'s notes are new to the person.
    fn is_new(&self, version: &str) -> bool {
        let (Some(running), Some(since)) = (self.running.as_deref(), self.since.as_deref()) else {
            return false;
        };
        newer(version, since) && !newer(version, running)
    }
}

/// `version` is a later release than `than`; a version that isn't
/// `X.Y.Z-vibe.N` is older than any release.
fn newer(version: &str, than: &str) -> bool {
    match (order(version), order(than)) {
        (Some(version), Some(than)) => version > than,
        (Some(_), None) => true,
        _ => false,
    }
}

/// Reads what the dot compares once a run, in the running app; a scene
/// sets its own.
fn look(ui: &mut Ui) {
    if ui.whats_new.read || ui.is_fixture() {
        return;
    }
    let here = notes::Running::here();
    let running = (!here.dev).then_some(here.version.as_str());
    ui.whats_new = Seen::at_launch(
        running,
        ui.settings.whats_new.seen.as_deref(),
        here.previous.as_deref(),
    );
}

/// The version the dot is for, while it shows.
pub(in crate::rune_ui) fn dotted(ui: &Ui) -> Option<&str> {
    ui.whats_new
        .dot
        .then_some(ui.whats_new.running.as_deref())
        .flatten()
}

/// Opened: the dot goes, and a release is recorded as seen (never an
/// older one over a newer). True when something changed.
pub(in crate::rune_ui) fn poll(ui: &mut Ui) -> bool {
    look(ui);
    if ui.pane != Pane::WhatsNew || ui.labs_open {
        return false;
    }
    let mut changed = std::mem::take(&mut ui.whats_new.dot);
    if let Some(running) = ui.whats_new.running.clone()
        && ui
            .settings
            .whats_new
            .seen
            .as_deref()
            .is_none_or(|seen| newer(&running, seen))
    {
        ui.update(|settings| settings.whats_new.seen = Some(running));
        changed = true;
    }
    changed
}

/// The releases the page shows, newest first: up to the running one, or
/// on a development build every release and Next when it has highlights.
fn releases(seen: &Seen) -> Vec<&'static Note> {
    releases_in(notes::notes(), seen)
}

fn releases_in(all: &'static [Note], seen: &Seen) -> Vec<&'static Note> {
    let running = seen.running.as_deref().and_then(order);
    let mut shown: Vec<&'static Note> = all
        .iter()
        .filter(|note| match running {
            Some(now) => order(&note.version).is_some_and(|at| at <= now),
            None => !note.is_next() || !note.highlights.is_empty(),
        })
        .collect();
    shown.reverse();
    shown
}

/// The labs `note` brought: those its `labs:` names that no earlier note
/// named, in its order.
fn first_named(all: &[Note], note: &Note) -> Vec<String> {
    let earlier: Vec<&String> = all
        .iter()
        .take_while(|other| other.version != note.version)
        .flat_map(|other| &other.labs)
        .collect();
    note.labs
        .iter()
        .filter(|lab| !earlier.contains(lab))
        .cloned()
        .collect()
}

/// Where a highlight's Open leads in this window: a `hex settings` key's
/// row (a lab's card for a Labs key), or a place as an answer names it.
/// `None` when this window has no such place.
fn place(ui: &Ui, known: &Known, open: &str) -> Option<Spot> {
    if !crate::control::settings::kinds().any(|(key, ..)| key == open) {
        return known.resolve(open);
    }
    known.resolve(&row_name(ui, open)?)
}

/// A `hex settings` key's row as an answer names it: `Output › Smart
/// spacing`.
fn row_name(ui: &Ui, key: &str) -> Option<String> {
    use crate::assistant::changes::names::{self, Home};
    let place = names::place(key, &ui.settings)?;
    Some(match place.home {
        Home::Labs(lab) => {
            let (_, title) = labs::titles(ui).into_iter().find(|(id, _)| *id == lab)?;
            format!("Labs › {title}")
        }
        _ => format!("{} › {}", place.path, place.name),
    })
}

/// What `note` switched on for everyone (`on:`), where this window has its
/// row: its name, where it is, and Open, to turn it off there.
fn on_rows(ui: &Ui, p: Paint, known: &Known, note: &Note) -> Vec<El> {
    let row = |(index, key): (usize, &String)| {
        let name = row_name(ui, key)?;
        let spot = known.resolve(&name)?;
        let shown = known.shown(&name)?;
        let (path, title) = shown.rsplit_once(" › ")?;
        let open = controls::button(
            p,
            &format!("on-open-{index}"),
            tr("Open"),
            controls::ButtonKind::Secondary,
            move |ui, tx| open_here(ui, &spot, tx),
        );
        let key = format!("on-{index}");
        Some(controls::setting_row(p, &key, title, Some(path), open))
    };
    note.on.iter().enumerate().filter_map(row).collect()
}

/// The page.
pub(super) fn page(ui: &Ui, p: Paint) -> El {
    let seen = &ui.whats_new;
    let known = Known::of(ui);
    let offered = labs::offered_labs(ui);
    let today = if ui.is_fixture() {
        Some(LocalDate::from_ymd(FIXTURE_DAY))
    } else {
        crate::calendar::date::local_date(crate::history::now_ms() as i64)
    };
    let all = notes::notes();
    let mut page = controls::page(p, "whats-new-feed");
    if Pane::Assistant.shown(ui) {
        page = page.child(ask(p));
    }
    for (index, note) in releases(seen).into_iter().enumerate() {
        let highlights = note
            .highlights
            .iter()
            .enumerate()
            .map(|(index, item)| highlight_row(ui, p, &known, index, item))
            .collect();
        let on = on_rows(ui, p, &known, note);
        let labs: Vec<El> = first_named(all, note)
            .iter()
            .filter_map(|name| offered.iter().find(|(feature, _)| feature.name() == name))
            .map(|(feature, icon)| super::lab_row(p, *feature, icon))
            .collect();
        let new = seen.is_new(&note.version);
        let open = seen.open(index, &note.version, new);
        page = page.child(release(p, note, (new, open), today, highlights, (on, labs)));
    }
    crate::rune_ui::settings_body(p, "whats-new-scroll", page)
}

/// Scenes and tests date the page from this day, so their headings stay.
const FIXTURE_DAY: u32 = 20261201;

/// Ask Assistant what fits me: Assistant's "New for you".
fn ask(p: Paint) -> El {
    let button = controls::button(
        p,
        "ask-assistant",
        tr("Ask Assistant what fits me"),
        controls::ButtonKind::Primary,
        super::super::assistant::fresh::from_labs,
    );
    controls::card(
        p,
        "ask",
        vec![controls::setting_row(
            p,
            "ask-row",
            tr("Not sure where to start?"),
            Some(tr(
                "Assistant picks the new Labs features that suit how you use VibeHex",
            )),
            button,
        )],
    )
}

/// One highlight, with Open where its place is in this window.
fn highlight_row(ui: &Ui, p: Paint, known: &Known, index: usize, item: &Highlight) -> El {
    let open = item
        .open
        .as_deref()
        .and_then(|open| place(ui, known, open))
        .map(|spot| {
            controls::button(
                p,
                &format!("open-{index}"),
                tr("Open"),
                controls::ButtonKind::Secondary,
                move |ui, tx| open_here(ui, &spot, tx),
            )
        });
    // A setting row's measures, its words free to wrap: a highlight runs
    // longer than a setting's title, in Russian most.
    let words = item.text();
    row()
        .key(format!("highlight-{index}"))
        .min_h(METRICS.row_h)
        .px(METRICS.row_px)
        .py(8.0)
        .gap(24.0)
        .center_y()
        .label(words)
        .child(
            col().key("copy").grow(1.0).shrink().min_w(0.0).child(
                text(words)
                    .key("label")
                    .font(p.k.ty.ui)
                    .color(p.text())
                    .wrap()
                    .a11y_hidden(),
            ),
        )
        .children(open)
}

/// A release: its version, New while it is, and its date over its
/// highlights, then what it turned on for everyone and the labs it
/// brought under New in Labs; folded, the
/// heading alone, which opens it.
fn release(
    p: Paint,
    note: &Note,
    (new, open): (bool, bool),
    today: Option<LocalDate>,
    highlights: Vec<El>,
    (on, labs): (Vec<El>, Vec<El>),
) -> El {
    let (title, when) = if note.is_next() {
        ("VibeHex Next".to_owned(), tr("Not released yet").to_owned())
    } else {
        let date = note.date.replace('-', "").parse().ok();
        let when = date.map_or_else(String::new, |day| {
            super::heading(LocalDate::from_ymd(day), today)
        });
        (format!("VibeHex {}", note.version), when)
    };
    let tag = new.then(|| lists::tone_tag(p, "new-tag", tr("New"), Tone::Accent));
    let accessory = row()
        .key("when")
        .gap(8.0)
        .center_y()
        .children(tag)
        .child(text(when).key("date").font(p.label()).color(p.muted()));
    let c = &p.k.c;
    let version = note.version.clone();
    // The whole line folds and opens the release, its hover fill just past
    // the words on either side.
    let header = row()
        .key("header-row")
        .mx(METRICS.row_px - FOLD_PAD)
        .px(FOLD_PAD)
        .py(2.0)
        .gap(8.0)
        .center_y()
        .child(
            row()
                .key("title")
                .gap(4.0)
                .center_y()
                .grow(1.0)
                .child(p.section_label(&title))
                .child(
                    rune::icon(if open { &UNFOLDED } else { &FOLDED }, 14.0)
                        .key("chevron")
                        .color(c.icon_faint)
                        .a11y_hidden(),
                ),
        )
        .child(accessory)
        .role("button")
        .label(title.as_str())
        .expanded(open)
        .focusable(true)
        .focus_ring(2.0, 0.0, c.border_focus)
        .radius(p.k.radius.sm)
        .hover(c.hover)
        .press(c.pressed)
        .on_press(move |ui: &mut Ui| ui.whats_new.flip(&version));
    let mut top = col().key("highlights").gap(METRICS.label_gap).child(header);
    if open {
        top = top.child(controls::card(p, "card", highlights));
    }
    let mut section = col()
        .key(format!("release-{}", note.version))
        .gap(METRICS.split_gap)
        .child(top);
    if open && !on.is_empty() {
        let title = tr("Turned on for everyone");
        section = section.child(controls::section(p, "on", title, on));
    }
    if open && !labs.is_empty() {
        section = section.child(controls::section(p, "labs", tr("New in Labs"), labs));
    }
    section
}

/// The hover fill's reach past a release heading's words.
const FOLD_PAD: f32 = 4.0;

/// The What's new scene, on a Mac: the page open on 3.4.0-vibe.8, updated
/// to from 3.3.0-vibe.7, so 3.4.0-vibe.8 is new. Later releases leave it as
/// it is.
pub(in crate::rune_ui) fn scene(ui: &mut Ui) {
    *ui = mac_fixture();
    ui.whats_new = Seen::scene("3.4.0-vibe.8", "3.3.0-vibe.7");
    ui.settings.whats_new.seen = Some("3.4.0-vibe.8".into());
    ui.pane = Pane::WhatsNew;
}

/// The same update before the page opens: General shows, and What's new
/// in the sidebar carries the dot.
pub(in crate::rune_ui) fn scene_dot(ui: &mut Ui) {
    scene(ui);
    ui.settings.whats_new.seen = Some("3.3.0-vibe.7".into());
    ui.pane = Pane::General;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rune_ui::assistant::layout::{faults, window};
    use rune::Runtime;

    fn scene(name: &str, then: impl FnOnce(&mut Ui)) -> Runtime<Ui> {
        let (_, apply) = SCENES
            .iter()
            .find(|(scene, _)| *scene == name)
            .unwrap_or_else(|| panic!("no scene {name}"));
        window(
            |ui| {
                apply(ui);
                then(ui);
            },
            WINDOW_SIZE,
        )
    }

    fn tap(rt: &mut Runtime<Ui>, key: &str) {
        let (x, y) = rt.find(key).unwrap_or_else(|| panic!("no element {key}"));
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        for _ in 0..60 {
            rt.frame(1.0 / 60.0);
        }
    }

    /// Whether What's new's row, or its rail button, carries the dot.
    fn dotted(rt: &Runtime<Ui>) -> bool {
        rt.elements()
            .into_iter()
            .any(|e| e.key.as_deref() == Some("mark") && e.path.contains("nav-whats-new"))
    }

    /// The dot's rule: an update shows it, a first install, the release
    /// already opened, a downgrade and a development build don't.
    #[test]
    fn the_dot_comes_with_an_update_only() {
        let at = |running, seen, previous| Seen::at_launch(running, seen, previous).dot;
        let (vibe8, vibe9) = (Some("3.4.0-vibe.8"), Some("3.5.2-vibe.9"));
        assert!(!at(vibe9, None, None), "a first install has seen nothing");
        assert!(at(vibe9, None, vibe8), "updated from the one run before");
        assert!(at(vibe9, vibe8, vibe8), "opened on the one before");
        assert!(at(vibe9, vibe8, vibe9), "opened on an older one");
        assert!(!at(vibe9, vibe9, vibe8), "opened on this one");
        assert!(!at(vibe8, vibe9, vibe9), "a downgrade");
        assert!(at(vibe9, Some("garbage"), None), "a broken record");
        assert!(!at(None, vibe8, vibe8), "a development build");
        let seen = Seen::at_launch(vibe9, Some("3.3.0-vibe.6"), vibe8);
        let new: Vec<bool> = [
            "3.3.0-vibe.6",
            "3.3.0-vibe.7",
            "3.5.2-vibe.9",
            "3.5.2-vibe.10",
        ]
        .iter()
        .map(|version| seen.is_new(version))
        .collect();
        assert_eq!(new, [false, true, true, false], "since the one opened");
        assert!(!Seen::at_launch(vibe9, None, None).is_new("3.5.2-vibe.9"));
    }

    /// Opening the page takes the dot away and records the release, so a
    /// relaunch has none; the record never goes back to an older release.
    #[test]
    fn opening_records_the_release_and_takes_the_dot() {
        let mut rt = scene("whats-new-dot", |_| {});
        assert!(dotted(&rt), "the row carries the dot");
        let tree = rt.accessibility_json().to_string();
        assert!(tree.contains("Updated to 3.4.0-vibe.8"), "its description");
        let saved = rt.state.saved;
        tap(&mut rt, "nav-whats-new");
        assert_eq!(rt.state.pane, Pane::WhatsNew);
        assert!(!dotted(&rt));
        assert_eq!(
            rt.state.settings.whats_new.seen.as_deref(),
            Some("3.4.0-vibe.8")
        );
        assert_eq!(rt.state.saved, saved + 1, "saved once");
        assert!(
            rt.find("new-tag").is_some(),
            "3.4.0-vibe.8 stays new this run"
        );
        tap(&mut rt, "nav-general");
        tap(&mut rt, "nav-whats-new");
        assert_eq!(rt.state.saved, saved + 1, "nothing more to save");
        // Relaunched on the release opened: no dot.
        let seen = rt.state.settings.whats_new.seen.as_deref();
        assert!(!Seen::at_launch(Some("3.4.0-vibe.8"), seen, Some("3.3.0-vibe.7")).dot);
        // A newer record stays.
        let mut rt = scene("whats-new-dot", |ui| {
            ui.whats_new.running = Some("3.3.0-vibe.7".into());
            ui.settings.whats_new.seen = Some("3.4.0-vibe.8".into());
        });
        tap(&mut rt, "nav-whats-new");
        assert_eq!(
            rt.state.settings.whats_new.seen.as_deref(),
            Some("3.4.0-vibe.8")
        );
    }

    /// The folded rail's icon carries the same dot.
    #[test]
    fn the_rail_carries_the_dot() {
        let rt = scene("whats-new-dot", |ui| {
            ui.settings.labs.collapsible_sidebar = true;
            ui.settings.labs.sidebar_collapsed = true;
        });
        assert!(dotted(&rt));
        assert!(
            !dotted(&scene("mac-settings", |_| {})),
            "a development build"
        );
    }

    /// The sidebar's order: the panes, Labs, About at the top; at the
    /// bottom Assistant, then What's new (then Quit on Linux).
    #[test]
    fn what_s_new_sits_right_of_assistant() {
        let rt = scene("mac-settings", |_| {});
        let top = |key: &str| {
            let (_, y) = rt.find(key).unwrap_or_else(|| panic!("no {key}"));
            y
        };
        let order = ["nav-general", "nav-labs", "nav-about", "nav-assistant"];
        let ys: Vec<f32> = order.iter().map(|key| top(key)).collect();
        assert!(
            ys.windows(2).all(|pair| pair[0] < pair[1]),
            "{order:?}: {ys:?}"
        );
        assert!(
            top("nav-assistant") - top("nav-about") > 200.0,
            "apart, at the bottom"
        );
        // The newspaper is on Assistant's own row, at its right.
        let at = |key: &str| rt.find(key).unwrap_or_else(|| panic!("no {key}"));
        let (assistant, news) = (at("nav-assistant"), at("nav-whats-new"));
        assert!((assistant.1 - news.1).abs() < 2.0 && news.0 > assistant.0);
        if crate::rune_ui::host::QUIT_IN_WINDOW {
            assert!(top("quit") > top("nav-whats-new"));
        }
        // With Assistant off, What's new stays.
        let off = scene("mac-settings", |ui| ui.settings.assistant.enabled = false);
        assert!(off.find("nav-whats-new").is_some() && off.find("nav-assistant").is_none());
        assert!(off.find("ask-assistant").is_none() || off.state.pane != Pane::WhatsNew);
    }

    /// A release shows the releases up to its own; a development build all
    /// of them and Next when it has highlights; each lab once, in the
    /// release that first named it.
    #[test]
    fn the_newest_and_the_new_releases_open_and_the_rest_fold() {
        // Updated from vibe.6 to vibe.8: vibe.7 and vibe.8 are new.
        let mut seen = Seen::scene("3.4.0-vibe.8", "3.3.0-vibe.6");
        assert!(seen.open(0, "3.4.0-vibe.8", true));
        assert!(seen.open(1, "3.3.0-vibe.7", true));
        assert!(!seen.open(2, "3.3.0-vibe.6", false));
        // No update: the newest still opens.
        assert!(Seen::default().open(0, "next", false));
        seen.flip("3.3.0-vibe.6");
        seen.flip("3.4.0-vibe.8");
        assert!(seen.open(2, "3.3.0-vibe.6", false));
        assert!(!seen.open(0, "3.4.0-vibe.8", true));
        seen.flip("3.3.0-vibe.6");
        assert!(!seen.open(2, "3.3.0-vibe.6", false));
    }

    #[test]
    fn a_folded_release_opens_from_its_heading() {
        let mut rt = scene("whats-new", |_| {});
        let (newest, older) = ("release-3.4.0-vibe.8", "release-3.3.0-vibe.7");
        let card = |release: &str| format!("{release}/highlights/card");
        let heading = |release: &str| format!("{release}/highlights/header-row");
        assert!(rt.find(&card(newest)).is_some());
        assert!(rt.find(&card(older)).is_none());
        // Folding the newest brings the older heading up within reach.
        tap(&mut rt, &heading(newest));
        assert!(rt.find(&card(newest)).is_none());
        assert!(rt.find(&format!("{newest}/labs")).is_none());
        tap(&mut rt, &heading(older));
        assert!(rt.find(&card(older)).is_some());
    }

    #[test]
    fn the_page_lists_releases_and_their_first_labs() {
        let all = notes::notes();
        let versions = |seen: &Seen| -> Vec<String> {
            releases_in(all, seen)
                .iter()
                .map(|note| note.version.clone())
                .collect()
        };
        let running = versions(&Seen::scene("3.3.0-vibe.6", "3.3.0-vibe.5"));
        assert_eq!(running.first().map(String::as_str), Some("3.3.0-vibe.6"));
        assert_eq!(running.last().map(String::as_str), Some("3.3.0-vibe.1"));
        assert_eq!(running.len(), 6);
        let dev = versions(&Seen::default());
        let next = all.iter().find(|note| note.is_next()).unwrap();
        assert_eq!(
            dev.first() == Some(&"next".to_owned()),
            !next.highlights.is_empty()
        );
        let six = all
            .iter()
            .find(|note| note.version == "3.3.0-vibe.6")
            .unwrap();
        let firsts = first_named(all, six);
        assert!(firsts.contains(&"files".to_owned()), "{firsts:?}");
        assert!(
            !firsts.contains(&"ai-cleanup-server".to_owned()),
            "vibe.1 brought it"
        );
        let mut named: Vec<String> = all.iter().flat_map(|note| first_named(all, note)).collect();
        let count = named.len();
        named.sort();
        named.dedup();
        assert_eq!(named.len(), count, "each lab once");
    }

    /// Every highlight that names a place opens a real one in a Mac's
    /// window (Annotate and a Mac lab's card where this build has them),
    /// and Open goes there.
    #[test]
    fn every_highlight_opens_a_real_place() {
        let rt = scene("whats-new", |_| {});
        let known = Known::of(&rt.state);
        let mut missing = Vec::new();
        for note in notes::notes() {
            for item in &note.highlights {
                let Some(open) = item.open.as_deref() else {
                    continue;
                };
                // Annotate is a pane only where captures are built and set
                // up; elsewhere its highlight has no Open.
                let annotate = open.starts_with("Annotate") && known.resolve("Annotate").is_none();
                // So is a lab this build has no card for (a Mac lab on Linux).
                let cardless = crate::labs::Feature::for_settings_key(open).is_some_and(|lab| {
                    labs::titles(&rt.state)
                        .iter()
                        .all(|(id, _)| *id != lab.name())
                });
                if place(&rt.state, &known, open).is_none() && !annotate && !cardless {
                    missing.push(format!("{}: {open}", note.version));
                }
            }
        }
        assert!(missing.is_empty(), "no place for {missing:?}");
        // vibe.8's first highlight opens History, its fourth a row that was a Labs
        // card then and is General's now.
        let mut rt = scene("whats-new", |_| {});
        tap(
            &mut rt,
            "release-3.4.0-vibe.8/highlights/card/highlight-0/open-0",
        );
        assert_eq!(rt.state.pane, Pane::History);
        assert!(rt.state.came_from.is_none(), "no Back to Assistant");
        let mut rt = scene("whats-new", |_| {});
        tap(
            &mut rt,
            "release-3.4.0-vibe.8/highlights/card/highlight-3/open-3",
        );
        assert_eq!(rt.state.pane, Pane::General);
        assert!(!rt.state.labs_open);
    }

    /// What a release turned on for everyone names a row this window has,
    /// under a real key; Open goes to it.
    #[test]
    fn what_a_release_turned_on_opens_its_row() {
        let rt = scene("whats-new", |_| {});
        let known = Known::of(&rt.state);
        let mut missing = Vec::new();
        for note in notes::notes() {
            for key in &note.on {
                let real = crate::control::settings::kinds().any(|(known, ..)| known == key);
                if !real || place(&rt.state, &known, key).is_none() {
                    missing.push(format!("{}: {key}", note.version));
                }
            }
        }
        assert!(missing.is_empty(), "no row for {missing:?}");
    }

    /// Ask Assistant what fits me opens Assistant on "New for you".
    #[test]
    fn ask_opens_new_for_you() {
        let mut rt = scene("whats-new", |_| {});
        tap(&mut rt, "ask-assistant");
        assert_eq!(rt.state.pane, Pane::Assistant);
        let open = rt.state.assistant.conversation().expect("a conversation");
        assert!(
            open.turns
                .iter()
                .any(|turn| turn.question == crate::assistant::setup::fresh::QUESTION),
            "New for you's list: {:?}",
            open.turns
        );
    }

    /// The page and the dot's row lay out whole, in English and Russian
    /// (the pane under the dot is General's own test's); a Russian window
    /// reads the highlights in Russian.
    #[test]
    fn the_scenes_lay_out_whole() {
        for language in ["en", "ru"] {
            for name in ["whats-new", "whats-new-dot"] {
                let rt = scene(name, |ui| {
                    crate::desktop::i18n::apply(Some(language));
                    ui.settings.ui_language = Some(language.into());
                });
                let problems: Vec<String> = faults(&rt)
                    .iter()
                    .filter(|problem| {
                        problem.path.contains("/sidebar") || problem.path.contains("whats-new")
                    })
                    .map(ToString::to_string)
                    .collect();
                assert!(problems.is_empty(), "{name} ({language}): {problems:#?}");
                if name == "whats-new" {
                    let said: Vec<String> =
                        rt.elements().into_iter().filter_map(|e| e.text).collect();
                    let russian = said
                        .iter()
                        .any(|text| text.starts_with("Прерванная диктовка"));
                    assert_eq!(russian, language == "ru", "{said:?}");
                }
            }
        }
        crate::desktop::i18n::apply(Some("en"));
    }
}
