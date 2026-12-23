//! Places in the window an answer names, as links that open them.
//!
//! An answer writes a place in bold, as the window names it: a pane
//! (**Output**), a Labs feature (**Labs › Smart spacing**, or its title
//! alone), or a path into a pane (**General › Vocabulary**,
//! **Meetings › Settings › Calls**). Names match the window's own
//! words, in its language or in English, ignoring case; a path resolves to
//! its deepest part that is known, and a name that finds nothing, or more
//! than one place, stays bold. A link reads in the window's words, each
//! part written in English translated, so it matches the sidebar.
//!
//! Opening one selects its pane (and its Settings view, or its Labs card),
//! lights the titles the path names inside it, section and row, the way a
//! cited passage is lit, and lands the deepest one a third of the way down.
//! The light stays until another pane is chosen, and Back to Assistant
//! leads home. The names the settings had before the window of 2026-12-22
//! ([`MOVED`], [`GONE`]) still find their rows, and read in today's words.

use std::cell::RefCell;

use rune::{El, TextHighlight, Tx};

use super::super::Ui;
use super::super::controls::Paint;
use super::super::labs;
use super::super::sidebar::Pane;
use crate::assistant::changes::names::{Home, WHERE};
use crate::desktop::i18n::{tr, tr_window};

/// General's old section and row titles, and today's: earlier answers, the
/// release notes and people still say them.
const MOVED: &[(&str, &str)] = &[
    ("Application", "App"),
    ("Audio", "Microphone"),
    (
        "Avoid Bluetooth microphones",
        "Prefer the Mac's mic over AirPods",
    ),
    ("Clear history", "Delete all history"),
    ("Dictation", "Transcription"),
    ("Dictation HUD", "Recording indicator"),
    ("Enhanced screen vocabulary", "Use names on screen"),
    ("History retention", "Keep history for"),
    ("Interface language", "App language"),
    ("Language", "Dictation language"),
    ("Launch at login", "Open VibeHex at login"),
    ("Learn from corrections", "Learn from your fixes"),
    ("Pasting", "Shortcut"),
    ("Retention", "Keep history for"),
    ("Shortcut mode", "Shortcut behavior"),
    ("Shortcuts", "Shortcut"),
    ("Show Dock icon", "Show in Dock"),
    ("Sound set", "Dictation sounds"),
    ("Sound volume", "Dictation sounds"),
    ("Sounds", "Dictation sounds"),
    ("Turn off the mic when not dictating", "Keep the mic ready"),
    ("Update channel", "Get Dev builds"),
    ("Words on screen", "Use names on screen"),
];

/// General's old groupings that hold nothing now: a path through one goes on
/// to what it names next.
const GONE: &[&str] = &["Advanced", "Output"];

/// A title inside `pane` as the window has it today; `None` for a grouping
/// that is gone.
fn today(pane: Pane, title: &str) -> Option<&str> {
    if pane != Pane::General {
        return Some(title);
    }
    if GONE.iter().any(|gone| is(title, gone)) {
        return None;
    }
    let moved = MOVED.iter().find(|(old, _)| is(title, old));
    Some(moved.map_or(title, |(_, new)| *new))
}

/// The titles a place link lights in its pane, outermost first, each in
/// the lowercase forms it may show in; and whether it still has to land.
#[derive(Clone, Debug, PartialEq)]
pub(in super::super) struct Lit {
    pub(in super::super) titles: Vec<Vec<String>>,
    land: bool,
}

/// A place an answer can name.
#[derive(Clone, Debug, PartialEq)]
pub(in super::super) struct Spot {
    to: To,
    /// Titles inside it to light, outermost first.
    lit: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum To {
    /// A pane, on its Settings view when it has one and `true`.
    Pane(Pane, bool),
    /// Labs, on a lab's card by its id.
    Labs(Option<&'static str>),
}

/// Every name the window gives a place, as it shows now.
pub(in super::super) struct Known {
    /// Lowercase names; `None`: more than one place has it.
    names: Vec<(String, Option<Spot>)>,
    /// Labs' titles, lowercase, for `Labs › …`.
    labs: Vec<(String, Spot)>,
}

impl Known {
    pub(in super::super) fn of(ui: &Ui) -> Known {
        let mut known = Known {
            names: Vec::new(),
            labs: Vec::new(),
        };
        for (pane, name) in panes() {
            if pane.shown(ui) {
                known.add(name, spot(To::Pane(pane, false), Vec::new()));
            }
        }
        known.add("Labs", spot(To::Labs(None), Vec::new()));
        let shown = labs::titles(ui);
        // The guide titles each lab as its row does in English.
        let english = crate::assistant::guide::articles()
            .iter()
            .filter(|article| article.is_lab())
            .filter_map(|article| {
                let (id, _) = shown
                    .iter()
                    .find(|(_, title)| *title == tr(&article.title))?;
                Some((*id, article.title.as_str()))
            });
        for (id, title) in shown.iter().copied().chain(english) {
            let lab = spot(To::Labs(Some(id)), vec![title.to_owned()]);
            known.labs.push((lower(title), lab.clone()));
            // `Labs › Meetings` finds the card titled Meetings (beta).
            if let Some((bare, _)) = title.split_once(" (") {
                known.labs.push((lower(bare), lab.clone()));
            }
            known.add(title, lab);
        }
        for &(_, path, name, home) in WHERE {
            let Some(pane) = pane_of(home).filter(|pane| pane.shown(ui)) else {
                continue;
            };
            let mut parts = path.split(" › ");
            if parts.next() != english_name(pane) {
                continue;
            }
            let parts: Vec<&str> = parts.collect();
            // A one-word name (Sounds, Reasoning) is too common to find a
            // place alone; written with its path it does.
            if let Some(last) = parts.last().filter(|last| last.contains(' ')) {
                known.add(last, within(pane, &parts));
            }
            if name.contains(' ') && !parts.contains(&name) {
                let mut path = parts.clone();
                path.push(name);
                known.add(name, within(pane, &path));
            }
        }
        // An old name alone, when it is too long to mean anything else.
        for (old, _) in MOVED.iter().filter(|(old, _)| old.contains(' ')) {
            known.add(old, within(Pane::General, &[old]));
        }
        known
    }

    /// `name` and its translation, for `spot`; a name a pane or Labs has
    /// keeps it, and one two places share finds neither.
    fn add(&mut self, name: &str, spot: Spot) {
        for name in [lower(name), lower(tr(name))] {
            match self.names.iter_mut().find(|(known, _)| *known == name) {
                None => self.names.push((name, Some(spot.clone()))),
                Some((_, Some(had))) if had.to == spot.to => {}
                Some((_, Some(had))) if had.lit.is_empty() => {}
                Some((_, found)) => *found = None,
            }
        }
    }

    fn find(&self, name: &str) -> Option<&Spot> {
        let name = lower(name);
        self.names
            .iter()
            .find(|(known, _)| *known == name)
            .and_then(|(_, spot)| spot.as_ref())
    }

    /// The place `name` names: its first part found alone, the rest the
    /// titles inside it. `None` when its first part names nothing.
    pub(in super::super) fn resolve(&self, name: &str) -> Option<Spot> {
        let name = name.trim().trim_end_matches([':', '.']);
        let parts: Vec<&str> = name.split('›').map(str::trim).collect();
        if parts.iter().any(|part| part.is_empty()) {
            return None;
        }
        let mut found = self.find(parts[0])?.clone();
        let rest = &parts[1..];
        match found.to {
            To::Labs(None) => {
                let lab = rest.first().map(|title| lower(title));
                if let Some((_, lab)) = self
                    .labs
                    .iter()
                    .find(|(title, _)| Some(title) == lab.as_ref())
                {
                    found = lab.clone();
                } else if let Some(moved) = lab
                    .as_deref()
                    .and_then(|title| self.find(title))
                    .filter(|spot| matches!(spot.to, To::Pane(..)) && !spot.lit.is_empty())
                {
                    // A lab that is part of VibeHex now: where its row is.
                    found = moved.clone();
                }
            }
            To::Labs(Some(_)) => {}
            To::Pane(pane, settings) => {
                let inside = within(pane, rest);
                found.to = To::Pane(pane, settings || inside.to == To::Pane(pane, true));
                found.lit.extend(inside.lit);
            }
        }
        Some(found)
    }

    /// `name` as the window shows it, when it names a place: each part
    /// the model wrote in English in the window's words, so a Russian
    /// window reads **Основные › Словарь**, not **General › Vocabulary**.
    pub(in super::super) fn shown(&self, name: &str) -> Option<String> {
        let spot = self.resolve(name)?;
        let first = name.split('›').next().unwrap_or_default();
        let pane = match spot.to {
            To::Pane(pane, _) => Some(pane),
            To::Labs(_) => None,
        };
        // Named as a lab, and a row of a pane now: the row's own path.
        if let Some(pane) = pane.filter(|_| is(first, "Labs")) {
            let parts: Vec<&str> = english_name(pane)
                .into_iter()
                .chain(spot.lit.iter().map(String::as_str))
                .map(tr_window)
                .collect();
            return Some(parts.join(" › "));
        }
        let whole = !name.contains('›');
        let parts: Vec<String> = name
            .split('›')
            .enumerate()
            .filter_map(|(index, part)| {
                let words = part.trim();
                let bare = words.trim_end_matches([':', '.']);
                let named = match pane {
                    // The pane itself keeps its name; what follows it, or
                    // an old name alone, reads as the row does today.
                    Some(pane) if index > 0 || (whole && !spot.lit.is_empty()) => {
                        today(pane, bare)?
                    }
                    _ => bare,
                };
                let shown = format!("{}{}", tr_window(named), &words[bare.len()..]);
                Some(part.replacen(words, &shown, 1))
            })
            .collect();
        Some(parts.join("›"))
    }
}

fn spot(to: To, lit: Vec<String>) -> Spot {
    Spot { to, lit }
}

/// `parts` inside `pane`: a leading Settings (or the other view's name)
/// picks its view, and the rest are lit.
fn within(pane: Pane, parts: &[&str]) -> Spot {
    let views: &[&str] = match pane {
        Pane::Meetings => &["Recordings", "Settings"],
        Pane::Files => &["Files", "Settings"],
        Pane::Assistant => &["Chat", "Settings"],
        _ => &[],
    };
    let view = parts
        .first()
        .and_then(|first| views.iter().position(|view| is(first, view)));
    let rest = if view.is_some() { &parts[1..] } else { parts };
    let mut lit: Vec<String> = rest
        .iter()
        .filter_map(|part| today(pane, part))
        .map(str::to_owned)
        .collect();
    // An old name beside its new one names the same row.
    lit.dedup();
    spot(To::Pane(pane, view == Some(1)), lit)
}

/// The panes a place can be in, by their English names.
fn panes() -> Vec<(Pane, &'static str)> {
    let mut panes = vec![
        (Pane::General, "General"),
        (Pane::Output, "Output"),
        (Pane::History, "History"),
        (Pane::Meetings, "Meetings"),
        (Pane::Files, "Files"),
        (Pane::VoiceFilter, "Voice Filter"),
        (Pane::About, "About"),
        (Pane::Assistant, "Assistant"),
        (Pane::WhatsNew, "What's new"),
    ];
    #[cfg(hex_capture)]
    // Annotate and Captures are parts of Capture now: their names open it.
    panes.extend([
        (Pane::Capture, "Capture"),
        (Pane::Capture, "Annotate"),
        (Pane::Capture, "Captures"),
    ]);
    panes
}

fn english_name(pane: Pane) -> Option<&'static str> {
    panes()
        .into_iter()
        .find(|(known, _)| *known == pane)
        .map(|(_, name)| name)
}

/// The pane a setting's home is, when it is one.
fn pane_of(home: Home) -> Option<Pane> {
    match home {
        Home::General => Some(Pane::General),
        Home::Output => Some(Pane::Output),
        Home::History => Some(Pane::History),
        Home::Meetings => Some(Pane::Meetings),
        Home::Files => Some(Pane::Files),
        #[cfg(hex_capture)]
        Home::Annotate => Some(Pane::Capture),
        // Labs' own names come from its rows.
        _ => None,
    }
}

fn lower(name: &str) -> String {
    name.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// `shown` is `english`, in English or as the window translates it.
fn is(shown: &str, english: &str) -> bool {
    let shown = lower(shown);
    shown == lower(english) || shown == lower(tr(english))
}

/// Opens the place `name` names, when it still names one.
pub(super) fn open_named(ui: &mut Ui, name: &str, tx: &mut Tx) {
    if let Some(spot) = Known::of(ui).resolve(name) {
        open(ui, &spot, tx);
    }
}

/// A scene's: `name` opened, landing on its first frame.
pub(super) fn scene(ui: &mut Ui, name: &str) {
    open_named(ui, name, &mut Tx::default());
    if let Some(lit) = ui.place.as_mut() {
        lit.land = true;
    }
}

/// Opens `spot`: its pane, view, or Labs card, its titles lit, and Back to
/// Assistant to the conversation it was named in.
pub(super) fn open(ui: &mut Ui, spot: &Spot, tx: &mut Tx) {
    let from = ui
        .assistant
        .open
        .map(|id| (id, ui.assistant.scroll_y.get()));
    open_from(ui, spot, from, tx);
}

/// Opens `spot` from a page of its own (What's new's Open): no Back to
/// Assistant.
pub(in super::super) fn open_here(ui: &mut Ui, spot: &Spot, tx: &mut Tx) {
    open_from(ui, spot, None, tx);
}

fn open_from(ui: &mut Ui, spot: &Spot, from: Option<(u32, f32)>, tx: &mut Tx) {
    match spot.to {
        To::Labs(lab) => {
            let link = labs::LabsLink {
                lab: lab.map(str::to_owned),
                ..labs::LabsLink::default()
            };
            labs::reveal(ui, &link, tx);
            if let Some((conversation, scroll_y)) = from {
                super::jump::came_for_place(ui, conversation, scroll_y);
            }
        }
        To::Pane(pane, settings) => {
            ui.select_pane(pane, tx);
            match pane {
                Pane::Meetings => {
                    ui.meetings.view = if settings {
                        super::super::meetings::View::Settings
                    } else {
                        super::super::meetings::View::Recordings
                    };
                }
                Pane::Files if settings => ui.files.view = super::super::files::View::Settings,
                Pane::Assistant if settings => ui.assistant.view = super::View::Settings,
                _ => {}
            }
            if pane != Pane::Assistant
                && let Some((conversation, scroll_y)) = from
            {
                super::jump::came_for_place(ui, conversation, scroll_y);
            }
        }
    }
    ui.place = (!spot.lit.is_empty()).then(|| Lit {
        titles: spot
            .lit
            .iter()
            .map(|title| {
                let mut forms = vec![lower(title), lower(tr(title))];
                forms.dedup();
                forms
            })
            .collect(),
        land: true,
    });
    land(ui, tx);
}

/// The deepest title the pane as it is now lights, for tests.
#[cfg(test)]
fn probe(ui: &Ui) -> Option<usize> {
    let titles = ui.place.as_ref()?.titles.clone();
    let mut layer = Vec::new();
    let p = Paint::new(false, 1.0);
    lighting(&titles, || {
        super::super::sidebar::body(ui, p, true, None, &mut layer)
    })
    .1
}

/// Scrolls the place's titles in, outermost first, so the deepest one
/// that shows lands.
fn land(ui: &mut Ui, tx: &mut Tx) {
    let top = super::jump::place_top(ui);
    let Some(lit) = ui.place.as_mut() else {
        return;
    };
    lit.land = false;
    for depth in 0..lit.titles.len() {
        tx.scroll_key_to(lit_key(depth), top);
    }
}

/// Lands an opened place once its pane shows (a scene's first frame).
/// True when it scrolled.
pub(super) fn poll(ui: &mut Ui, tx: &mut Tx) -> bool {
    if !ui.place.as_ref().is_some_and(|lit| lit.land) {
        return false;
    }
    land(ui, tx);
    true
}

thread_local! {
    /// While a pane builds: the titles lit, and the deepest one built.
    static LIGHTING: RefCell<(Vec<Vec<String>>, Option<usize>)> = const {
        RefCell::new((Vec::new(), None))
    };
}

/// Builds with `titles` lit, and says the deepest one it lit.
pub(in super::super) fn lighting<R>(
    titles: &[Vec<String>],
    build: impl FnOnce() -> R,
) -> (R, Option<usize>) {
    let before = LIGHTING.with_borrow_mut(|now| std::mem::replace(now, (titles.to_vec(), None)));
    let built = build();
    let (_, found) = LIGHTING.with_borrow_mut(|now| std::mem::replace(now, before));
    (built, found)
}

/// The key a lit title at `depth` lands by.
fn lit_key(depth: usize) -> String {
    format!("place-lit-{depth}")
}

/// Whether the place opened names `title` as its deepest part: a Labs
/// card it names is lit whole, so it stands out from its neighbours.
pub(in super::super) fn names(ui: &Ui, title: &str) -> bool {
    ui.place
        .as_ref()
        .and_then(|lit| lit.titles.last())
        .is_some_and(|forms| forms.contains(&lower(title)) || forms.contains(&lower(tr(title))))
}

/// `label`, the text of `title`, its words lit when an opened place names
/// it: tinted like a cited line, and what the scroll lands on.
pub(in super::super) fn lit(p: Paint, title: &str, label: El) -> El {
    lit_with(p, title, label, 0.26)
}

/// [`lit`] with no tint behind the words: a Labs card lit whole needs no
/// second light on its title, only the place the scroll lands on.
pub(in super::super) fn lit_quiet(p: Paint, title: &str, label: El) -> El {
    lit_with(p, title, label, 0.0)
}

fn lit_with(p: Paint, title: &str, label: El, tint: f32) -> El {
    let depth = LIGHTING.with_borrow_mut(|(titles, found)| {
        if titles.is_empty() {
            return None;
        }
        let title = lower(title);
        let depth = titles.iter().rposition(|forms| forms.contains(&title))?;
        *found = (*found).max(Some(depth));
        Some(depth)
    });
    let Some(depth) = depth else {
        return label;
    };
    let k = p.k;
    label.text_highlights([
        TextHighlight::new(0..title.len(), k.alpha(p.accent(), tint))
            .color(k.c.text_base)
            .pad(2.0)
            .key(lit_key(depth)),
    ])
}

#[cfg(test)]
#[path = "places_tests.rs"]
mod tests;
