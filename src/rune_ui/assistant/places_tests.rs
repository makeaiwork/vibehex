use super::*;
use crate::assistant::store::Turn;

/// Assistant on a Mac with Meetings on, a conversation open and scrolled.
fn ui() -> Ui {
    let mut ui = super::super::super::scenes::mac_fixture();
    ui.assistant.fixture = true;
    ui.settings.meetings.enabled = true;
    ui.pane = Pane::Assistant;
    let id = ui.assistant.store.start("q", None, None);
    ui.assistant.store.push(
        id,
        Turn {
            question: "q".into(),
            answer: "a".into(),
            ..Turn::default()
        },
    );
    ui.assistant.open = Some(id);
    ui
}

fn resolve(ui: &Ui, name: &str) -> Option<(To, Vec<String>)> {
    Known::of(ui).resolve(name).map(|spot| (spot.to, spot.lit))
}

fn lit(titles: &[&str]) -> Vec<String> {
    titles.iter().map(|title| (*title).to_owned()).collect()
}

#[test]
fn every_pane_is_named_as_its_sidebar_names_it() {
    let mut named = Vec::new();
    for (pane, name) in panes() {
        // A later name for a pane named already is an alias (Captures,
        // one of Annotate's tabs now).
        if named.contains(&pane) {
            continue;
        }
        assert_eq!(pane.title(), name);
        named.push(pane);
    }
}

#[test]
fn a_pane_and_a_path_into_it_resolve() {
    let ui = ui();
    assert_eq!(
        resolve(&ui, "General › Vocabulary"),
        Some((To::Pane(Pane::General, false), lit(&["Vocabulary"])))
    );
    assert_eq!(
        resolve(&ui, "Output"),
        Some((To::Pane(Pane::Output, false), lit(&[])))
    );
    // Any case, any spacing, a colon after it.
    assert_eq!(
        resolve(&ui, "general  ›  VOCABULARY:"),
        Some((To::Pane(Pane::General, false), lit(&["VOCABULARY"])))
    );
    assert_eq!(
        resolve(&ui, "Meetings › Settings › Detected calls"),
        Some((To::Pane(Pane::Meetings, true), lit(&["Detected calls"])))
    );
    assert_eq!(
        resolve(&ui, "Meetings › Settings"),
        Some((To::Pane(Pane::Meetings, true), lit(&[])))
    );
}

#[test]
fn a_lab_resolves_by_its_title_alone_or_under_labs() {
    let ui = ui();
    let symbols = Some((To::Labs(Some("spoken-symbols")), lit(&["Spoken symbols"])));
    assert_eq!(resolve(&ui, "Labs › Spoken symbols"), symbols);
    assert_eq!(resolve(&ui, "spoken symbols"), symbols);
    // A lab this Hex doesn't have: Labs itself, its deepest known part.
    assert_eq!(
        resolve(&ui, "Labs › No such lab"),
        Some((To::Labs(None), lit(&[])))
    );
}

#[test]
fn a_rows_long_name_finds_its_section_and_row() {
    let ui = ui();
    assert_eq!(
        resolve(&ui, "Turn off the mic when not dictating"),
        Some((
            To::Pane(Pane::General, false),
            lit(&["Microphone", "Keep the mic ready"])
        ))
    );
    assert_eq!(
        resolve(&ui, "AI cleanup › Runs on"),
        Some((
            To::Pane(Pane::Output, false),
            lit(&["AI cleanup", "Runs on"])
        ))
    );
}

#[test]
fn what_names_no_place_stays_bold() {
    let ui = ui();
    for name in [
        "Copy",
        "Allow",
        "Reasoning",
        "Always record",
        "Requests › Runs on",
        "General ›",
        "",
    ] {
        assert_eq!(resolve(&ui, name), None, "{name}");
    }
}

#[test]
fn a_pane_this_mac_hides_is_no_place() {
    // Meetings shows while off since Hex 3.5 (its setup page); Assistant
    // shows only while it is on.
    let mut ui = ui();
    ui.settings.assistant.enabled = false;
    ui.platform.developer = false;
    assert_eq!(resolve(&ui, "Assistant"), None);
}

#[test]
fn opening_a_place_selects_its_pane_lights_it_and_leads_back() {
    let mut ui = ui();
    open_named(&mut ui, "General › Vocabulary", &mut Tx::default());
    assert_eq!(ui.pane, Pane::General);
    assert_eq!(
        ui.place.as_ref().map(|lit| lit.titles.clone()),
        Some(vec![vec!["vocabulary".to_owned()]])
    );
    assert_eq!(probe(&ui), Some(0), "the Vocabulary row is lit");
    assert!(ui.came_from.is_some(), "Back to Assistant shows");
    // Another pane ends the light.
    ui.select_pane(Pane::History, &mut Tx::default());
    assert!(ui.place.is_none());
}

#[test]
fn a_name_from_before_the_new_window_finds_its_row() {
    let ui = ui();
    for (old, new) in [
        (
            "General › Advanced › Output › Dictation HUD",
            "Recording indicator",
        ),
        ("General › Shortcut mode", "Shortcut behavior"),
        ("General › Application › Interface language", "App language"),
        ("Show Dock icon", "Show in Dock"),
        ("Labs › Enhanced screen vocabulary", "Use names on screen"),
    ] {
        let (to, titles) = resolve(&ui, old).unwrap_or_else(|| panic!("no {old}"));
        assert_eq!(to, To::Pane(Pane::General, false), "{old}");
        assert_eq!(titles.last().map(String::as_str), Some(new), "{old}");
        assert!(!titles.contains(&"Advanced".to_owned()), "{old}");
    }
    let known = Known::of(&ui);
    assert_eq!(
        known.shown("General › Shortcut mode").as_deref(),
        Some("General › Shortcut behavior")
    );
    assert_eq!(
        known.shown("General › Vocabulary.").as_deref(),
        Some("General › Vocabulary.")
    );
}

/// A lab that is part of VibeHex now is found where its switch is, by the
/// path an earlier answer or a release note gave it.
#[test]
fn a_lab_of_the_base_opens_its_ordinary_row() {
    let mut ui = ui();
    assert_eq!(
        resolve(&ui, "Labs › Remove filler words"),
        Some((
            To::Pane(Pane::Output, false),
            lit(&["Text", "Remove filler words"])
        ))
    );
    assert_eq!(
        Known::of(&ui)
            .shown("Labs › Remove filler words")
            .as_deref(),
        Some("Output › Text › Remove filler words")
    );
    open_named(&mut ui, "Labs › Remove filler words", &mut Tx::default());
    assert_eq!(ui.pane, Pane::Output);
    assert!(!ui.labs_open);
    assert_eq!(probe(&ui), Some(1), "its row is lit");
}

#[test]
fn a_settings_path_opens_that_view() {
    let mut ui = ui();
    open_named(&mut ui, "Meetings › Settings", &mut Tx::default());
    assert_eq!(ui.pane, Pane::Meetings);
    assert_eq!(
        ui.meetings.view,
        super::super::super::meetings::View::Settings
    );
    assert!(ui.place.is_none(), "nothing in it to light");
}

#[test]
fn a_lab_opens_labs_on_its_card_lit() {
    let mut ui = ui();
    open_named(&mut ui, "Labs › Spoken symbols", &mut Tx::default());
    assert!(ui.labs_open);
    assert_eq!(probe(&ui), Some(0), "its card's title is lit");
    assert!(names(&ui, "Spoken symbols"), "its card is lit whole");
    assert!(!names(&ui, "Spoken formatting"), "its neighbours aren't");
    assert!(
        ui.came_from.is_some(),
        "Back to Assistant shows on Labs too"
    );
}

#[test]
fn an_answer_links_its_places_only() {
    let ui = ui();
    let known = Known::of(&ui);
    let (out, names) = super::super::strong::linked(
        "Open **General › Vocabulary**, press **Add**, then **Labs › Spoken symbols**.",
        |name| known.shown(name),
    );
    assert_eq!(
        out,
        "Open [**General › Vocabulary**](hex-place:0), press **Add**, then [**Labs › Spoken symbols**](hex-place:1)."
    );
    assert_eq!(names, ["General › Vocabulary", "Labs › Spoken symbols"]);
}

/// A place the model names in English reads in the window's words, and
/// one already in them, or with a full stop, stays as it reads.
#[test]
fn a_place_shows_in_the_windows_words() {
    let ui = ui();
    crate::desktop::i18n::apply(Some("ru"));
    let known = Known::of(&ui);
    let english = known.shown("General › Vocabulary");
    let own = known.shown("Основные › Словарь");
    let stop = known.shown("History.");
    let nowhere = known.shown("Nowhere");
    crate::desktop::i18n::apply(Some("en"));
    assert_eq!(english.as_deref(), Some("Основные › Словарь"));
    assert_eq!(own.as_deref(), Some("Основные › Словарь"));
    assert_eq!(stop.as_deref(), Some("История."));
    assert_eq!(nowhere, None);
}
