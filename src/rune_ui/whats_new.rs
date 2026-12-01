//! What's new. Hex's page was a feed of the newest eight labs grouped by
//! day; VibeHex's is fed by its own release notes (`releases`), each
//! release's highlights and the labs it brought, the labs as Hex's rows:
//! the card's icon, copy and a Labs button that opens Labs on the card.
//! Highlighting a lab is independent of whether the person has switched it
//! on. The date headings are Hex's.
use super::*;
use crate::calendar::date::LocalDate;
use crate::desktop::i18n::{tr_fill, tr_named};
use crate::labs::Feature;

// VibeHex: the page, its sidebar row and the dot after an update.
#[path = "whats_new_releases.rs"]
mod releases;
pub(super) use releases::{Seen, dotted, poll, scene, scene_dot};

/// The page: VibeHex's releases (`releases::page`).
pub(super) fn feed(ui: &Ui, p: Paint) -> El {
    releases::page(ui, p)
}

/// A lab's row: its card icon in a tile, its title and line, and Labs.
pub(super) fn lab_row(p: Paint, feature: Feature, symbol: &'static rune::Icon) -> El {
    let id = feature.name();
    let link = controls::button(
        p,
        &format!("open-lab-{id}"),
        tr("Labs"),
        controls::ButtonKind::Secondary,
        move |ui, tx| {
            labs::reveal(
                ui,
                &labs::LabsLink {
                    lab: Some(feature.name().into()),
                    ..Default::default()
                },
                tx,
            )
        },
    );
    rune::row()
        .key(id)
        .center_y()
        .pl(controls::METRICS.row_px)
        .gap(12.0)
        .child(icons::tile(p, symbol, 36.0))
        .child(
            controls::setting_row(
                p,
                &format!("highlight-{id}"),
                tr(feature.title()),
                Some(tr(feature.summary())),
                link,
            )
            .pl(0.0)
            .grow(1.0)
            .shrink(),
        )
}

fn heading(date: LocalDate, today: Option<LocalDate>) -> String {
    match today.map(|today| today.days() - date.days()) {
        Some(0) => return tr("Today").into(),
        Some(1) => return tr("Yesterday").into(),
        Some(days @ 2..=6) => return tr_fill("{} days ago", &days.to_string()),
        _ => (),
    }
    let months = tr("Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec");
    let month = months
        .split_whitespace()
        .nth((date.month - 1) as usize)
        .unwrap_or("");
    let fields = [
        ("month", month),
        ("day", &date.day.to_string()),
        ("year", &date.year.to_string()),
    ];
    if today.is_some_and(|today| today.year == date.year) {
        tr_named("{month} {day}", &fields)
    } else {
        tr_named("{month} {day}, {year}", &fields)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calendar::date::local_date;

    #[test]
    fn headings_count_local_days_not_hours() {
        // Just after a 23-hour day and late in a 25-hour day in US Pacific
        // time. Interpret the wall times in the test process's own zone.
        for (now, entry, label) in [
            ("2026-03-09T00:01", 20260308, "Yesterday"),
            ("2026-11-01T23:59", 20261031, "Yesterday"),
            ("2027-01-01", 20270101, "Today"),
            ("2027-01-01", 20261231, "Yesterday"),
            ("2024-03-01", 20240228, "2 days ago"),
            ("2026-11-04", 20261029, "6 days ago"),
            ("2026-11-05", 20261029, "Oct 29"),
            ("2027-01-01", 20261029, "Oct 29, 2026"),
        ] {
            let instant = crate::meeting::query::parse_time(now, 0, false).unwrap();
            assert_eq!(
                heading(LocalDate::from_ymd(entry), local_date(instant as i64)),
                label
            );
        }
    }
}
