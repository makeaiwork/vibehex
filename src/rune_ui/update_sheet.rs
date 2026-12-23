//! The update sheet: once an update is staged, the window shows which
//! version is ready, what it and every release skipped since the running one
//! changed, and Restart to update. It opens by itself once per staged
//! version, when nothing else holds the window (another sheet, the first
//! run, a shortcut recording); Not now closes it and the sidebar keeps
//! Restart to update. On macOS the menu-bar process also brings the window
//! up for it ([`crate::macos_rune`]).

use rune::{El, col, row, text};

use super::controls::{
    ButtonKind, DESCRIPTION, METRICS, ModalWidth, Paint, button, button_enabled, modal_panel,
    modal_scroll_body, modal_sheet,
};
use super::{Modal, Ui};
use crate::desktop::host::{DesktopAction, DesktopUpdateStatus, ReleaseNotes, UpdateNotes};
use crate::desktop::i18n::{tr, tr_named};

/// The changes scroll past this height.
const NOTES_HEIGHT: f32 = 300.0;

/// The staged version the sheet last opened for. Whether it shows is
/// `Ui::modal` ([`Modal::Update`]), as for every other sheet.
#[derive(Default)]
pub(super) struct UpdateSheet {
    announced: Option<String>,
}

/// Whether the sheet shows.
pub(super) fn is_open(ui: &Ui) -> bool {
    ui.modal == Some(Modal::Update)
}

/// Opens the sheet again, from the sidebar's card.
pub(super) fn open(ui: &mut Ui) {
    ui.open_modal(Modal::Update);
}

/// The staged update the window knows of, while Restart to update shows.
fn staged(ui: &Ui) -> Option<&UpdateNotes> {
    ui.view
        .as_ref()
        .filter(|view| view.update_status == DesktopUpdateStatus::ReadyToRestart)
        .and_then(|view| view.update_notes.as_ref())
        .filter(|notes| !notes.version.is_empty())
}

/// Something else has the window: the sheet waits for it.
fn occupied(ui: &Ui) -> bool {
    ui.modal.is_some()
        || ui.first_run.is_some()
        || ui.tour.is_some()
        || !matches!(ui.capture, super::Capture::Idle)
}

/// Follows the host's update after each snapshot: opens the sheet once for
/// each newly staged version and closes it once none is staged. True when
/// it changed.
pub(super) fn follow(ui: &mut Ui) -> bool {
    let Some(version) = staged(ui).map(|notes| notes.version.clone()) else {
        let open = is_open(ui);
        close(ui);
        return open;
    };
    if ui.update_sheet.announced.as_deref() == Some(version.as_str()) || occupied(ui) {
        return false;
    }
    ui.update_sheet.announced = Some(version);
    ui.open_modal(Modal::Update);
    true
}

pub(super) fn close(ui: &mut Ui) {
    ui.close_modal_if(Modal::Update);
}

fn restart(ui: &mut Ui) {
    close(ui);
    ui.send(super::Request::Desktop(DesktopAction::RestartIntoUpdate));
}

/// One release: its version and date, then its changes.
fn release(p: Paint, index: usize, notes: &ReleaseNotes) -> El {
    let mut heading = row().key("heading").gap(8.0).center_y().child(
        text(notes.version.clone())
            .key("version")
            .font(p.k.ty.small_medium)
            .color(p.text()),
    );
    if let Some(date) = &notes.date {
        heading = heading.child(
            text(date.clone())
                .key("date")
                .font(p.k.ty.small)
                .color(p.faint()),
        );
    }
    let items = notes.items.iter().enumerate().map(|(item, change)| {
        text(change.clone())
            .key(format!("item{item}"))
            .font(p.k.ty.small)
            .color(p.muted())
            .wrap()
    });
    col()
        .key(format!("release{index}"))
        .gap(6.0)
        .child(heading)
        .children(items)
}

/// Every listed release, newest first, scrolling past [`NOTES_HEIGHT`] or
/// a shorter window (the shared modal's scroll body).
fn releases(p: Paint, notes: &UpdateNotes) -> Option<El> {
    if notes.releases.is_empty() {
        return None;
    }
    let list = col().key("releases").mx(METRICS.row_px).gap(14.0).children(
        notes
            .releases
            .iter()
            .enumerate()
            .map(|(index, notes)| release(p, index, notes)),
    );
    Some(modal_scroll_body(p, "changes", vec![list]).max_h(NOTES_HEIGHT))
}

/// The sheet on upstream's one modal shell, while [`Modal::Update`] is open
/// and an update is staged.
pub(super) fn modal(ui: &Ui, p: Paint) -> Option<[El; 2]> {
    let notes = staged(ui)?;
    let title = tr_named("VibeHex {version} is ready", &[("version", &notes.version)]);
    let description = text(tr_named(
        "You have {running}. Restart VibeHex to install it now, or it installs when you quit",
        &[("running", crate::VERSION)],
    ))
    .key("description")
    .mx(METRICS.row_px)
    .font(DESCRIPTION)
    .color(p.muted())
    .wrap();
    let mut body = vec![description];
    body.extend(releases(p, notes));
    // A meeting holds the restart back: the sheet says why, and Not now stays.
    let hold = ui.restart_hold;
    if let Some(hold) = hold {
        body.push(
            text(hold.reason())
                .key("update-held")
                .mx(METRICS.row_px)
                .font(DESCRIPTION)
                .color(p.muted())
                .wrap(),
        );
    }
    let footer = vec![
        button(
            p,
            "update-later",
            tr("Not now"),
            ButtonKind::Secondary,
            |ui: &mut Ui, _| close(ui),
        ),
        button_enabled(
            p,
            "update-restart",
            if hold.is_some() {
                tr("Restart after meeting")
            } else {
                tr("Restart to update")
            },
            ButtonKind::Primary,
            hold.is_none(),
            |ui: &mut Ui, _| restart(ui),
        )
        .default_button(),
    ];
    let panel = modal_panel(p, "update-sheet", &title, ModalWidth::Medium, body, footer);
    // Keys stay inside, and Escape or a press outside is Not now.
    Some(modal_sheet(p, "update-sheet", panel, close))
}

/// A staged update two releases ahead, with the sheet open.
pub(super) fn fixture(ui: &mut Ui) {
    let releases = vec![
        ReleaseNotes {
            version: "3.3.0-vibe.5".into(),
            date: Some("2026-11-05".into()),
            items: vec![
                "An update shows what changed, and every release skipped since yours".into(),
                "The built-in engine answers without reasoning".into(),
            ],
        },
        ReleaseNotes {
            version: "3.3.0-vibe.4".into(),
            date: Some("2026-11-04".into()),
            items: vec![
                "AI cleanup runs a downloaded model inside VibeHex (Built in)".into(),
                "Russian vibe coding turns on the two Labs it builds on".into(),
                "A Labs switch that writes the vocabulary reaches the window's editors".into(),
            ],
        },
    ];
    if let Some(view) = &mut ui.view {
        view.update_status = DesktopUpdateStatus::ReadyToRestart;
        view.update_notes = Some(UpdateNotes {
            items: releases
                .iter()
                .flat_map(|release| release.items.clone())
                .collect(),
            url: "https://github.com/makeaiwork/vibehex/releases".into(),
            version: "3.3.0-vibe.5".into(),
            releases,
        });
    }
    follow(ui);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn staged_update(ui: &mut Ui, version: &str) {
        if let Some(view) = &mut ui.view {
            view.update_status = DesktopUpdateStatus::ReadyToRestart;
            view.update_notes = Some(UpdateNotes {
                version: version.into(),
                ..UpdateNotes::default()
            });
        }
    }

    fn mac() -> Ui {
        super::super::mac_fixture()
    }

    #[test]
    fn opens_once_for_each_newly_staged_version() {
        let mut ui = mac();
        assert!(!follow(&mut ui), "nothing staged");
        staged_update(&mut ui, "3.3.0-vibe.4");
        assert!(follow(&mut ui));
        assert!(is_open(&ui));
        close(&mut ui);
        assert!(!follow(&mut ui), "Not now holds for that version");
        assert!(!is_open(&ui));
        staged_update(&mut ui, "3.3.0-vibe.5");
        assert!(follow(&mut ui), "a newer staged release opens it again");
        if let Some(view) = &mut ui.view {
            view.update_status = DesktopUpdateStatus::Current;
        }
        assert!(follow(&mut ui));
        assert!(!is_open(&ui), "closes once nothing is staged");
    }

    #[test]
    fn waits_while_something_else_holds_the_window() {
        let mut ui = mac();
        staged_update(&mut ui, "3.3.0-vibe.4");
        ui.modal = Some(Modal::Vocabulary);
        assert!(!follow(&mut ui));
        ui.modal = None;
        assert!(follow(&mut ui));
    }

    #[test]
    fn restart_to_update_closes_it_and_asks_the_host() {
        let mut ui = mac();
        staged_update(&mut ui, "3.3.0-vibe.4");
        follow(&mut ui);
        restart(&mut ui);
        assert!(!is_open(&ui));
        let super::super::Service::Fixture(sent) = &ui.service else {
            panic!("a fixture records requests");
        };
        assert!(matches!(
            sent.as_slice(),
            [super::super::Request::Desktop(
                DesktopAction::RestartIntoUpdate
            )]
        ));
    }

    #[test]
    fn the_fixture_lists_both_releases() {
        let mut ui = mac();
        fixture(&mut ui);
        assert!(is_open(&ui));
        let notes = staged(&ui).unwrap();
        assert_eq!(notes.releases.len(), 2);
    }
}
