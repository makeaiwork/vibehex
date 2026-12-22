//! VibeHex: Labs › Paste short dictations fast's card while on: how short a
//! dictation has to be to paste without AI cleanup. Hex sets the limit per
//! mode in the Modes editor, which VibeHex hides, so here it is one limit
//! for every mode.

use rune::{El, row, text};

use super::super::Ui;
use super::super::controls::{DESCRIPTION, Paint, segmented};
use crate::desktop::i18n::tr;

/// The limits offered, in words. Zero would leave the switch doing nothing.
const LIMITS: [u32; 4] = [5, 10, 20, 30];

pub(super) fn body(ui: &Ui, p: Paint) -> El {
    let saved = ui.settings.short_rewrite_limit();
    let limits = limits(saved);
    let labels: Vec<String> = limits
        .iter()
        .map(|words| match words {
            0 => tr("Off").to_owned(),
            words => words.to_string(),
        })
        .collect();
    let labels: Vec<&str> = labels.iter().map(String::as_str).collect();
    let selected = limits
        .iter()
        .position(|&words| words == saved)
        .unwrap_or_default();
    row()
        .key("short-rewrites-row")
        .gap(8.0)
        .center_y()
        .flex_wrap()
        .child(
            text(tr("Shorter than, in words"))
                .key("label")
                .font(DESCRIPTION)
                .color(p.muted()),
        )
        .child(segmented(
            p,
            "short-rewrites-limit",
            tr("Shorter than, in words"),
            &labels,
            selected,
            move |ui: &mut Ui, index| {
                let words = limits[index];
                ui.update(|settings| settings.set_short_rewrite_limit(words));
            },
        ))
}

/// The offered limits, with one saved elsewhere (`hex settings`) in order
/// among them so the control still shows it.
fn limits(saved: u32) -> Vec<u32> {
    let mut limits = LIMITS.to_vec();
    if !limits.contains(&saved) {
        limits.push(saved);
        limits.sort_unstable();
    }
    limits
}

#[cfg(test)]
mod tests {
    use super::limits;

    #[test]
    fn a_limit_saved_elsewhere_still_shows() {
        assert_eq!(limits(5), [5, 10, 20, 30]);
        assert_eq!(limits(25), [5, 10, 20, 25, 30]);
    }
}
