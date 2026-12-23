//! VibeHex: the switches of the features that are part of the app from the
//! start (the owner's base list of 2026-12-22) and no longer Labs cards.
//! General groups its own by key (`page_v2::GROUPS`); Output draws the ones
//! that change the text ([`text_rows`]). Each switch keeps its feature's
//! name, line, settings key and `lab-` row key, so Search, Assistant's place
//! links and `hex settings` find it as before.

use super::*;
use crate::labs::Feature;

/// Whether the window's OS has `feature` and no organization locks it:
/// otherwise there is nothing to switch.
pub(in crate::rune_ui) fn offered(ui: &Ui, feature: Feature) -> bool {
    let os = match ui.platform.caps.os {
        super::super::platform::Os::Linux => crate::labs::Os::Linux,
        super::super::platform::Os::Macos => crate::labs::Os::Macos,
        super::super::platform::Os::Windows => crate::labs::Os::Windows,
    };
    feature.oses().contains(&os) && feature.managed().is_none()
}

/// A base feature's switch: its own title and line, on where it is on.
pub(in crate::rune_ui) fn switch(
    ui: &Ui,
    p: Paint,
    glyph: &'static rune::Icon,
    feature: Feature,
    key: &str,
) -> Option<CardRow> {
    if !offered(ui, feature) {
        return None;
    }
    Some(
        icon_toggle_row(
            p,
            key,
            glyph,
            tr(feature.title()),
            tr(feature.summary()),
            feature.on(&ui.settings),
            move |ui: &mut Ui| {
                let on = !feature.on(&ui.settings);
                ui.update(|settings| feature.set(settings, on));
                // Both work through macOS's system audio tap: ask for it
                // now, not while the person dictates.
                if match feature {
                    Feature::PauseBrowser => on && !ui.platform.system_audio,
                    Feature::LowerEveryApp => lowers_without_permission(ui),
                    _ => false,
                } {
                    ui.ask(PlatformRequest::SystemAudio);
                }
            },
        )
        .into(),
    )
}

/// General's: what a dictation does around the text.
pub(super) fn rows(ui: &Ui, p: Paint) -> Vec<CardRow> {
    let mut rows = Vec::new();
    rows.extend(switch(
        ui,
        p,
        &CIRCLE_X,
        Feature::CancelAnyMode,
        "lab-cancel-any-mode",
    ));
    rows.extend(switch(
        ui,
        p,
        &BOOK,
        Feature::VocabularySpellings,
        "lab-vocabulary-spellings",
    ));
    rows.extend(switch(
        ui,
        p,
        &PEN,
        Feature::VocabularyQuickAdd,
        "lab-vocabulary-quick-add",
    ));
    rows.extend(names_to_cleanup(ui, p));
    rows.extend(switch(
        ui,
        p,
        &WAVE,
        Feature::LowerEveryApp,
        "lab-lower-every-app",
    ));
    rows.extend(system_audio(ui, p));
    rows.extend(switch(
        ui,
        p,
        &CLOCK,
        Feature::RecentDictations,
        "lab-recent-dictations",
    ));
    rows.extend(switch(
        ui,
        p,
        &LIST,
        Feature::HistoryStats,
        "lab-history-stats",
    ));
    rows
}

/// Output's: what is done to the text before it is pasted.
pub(in crate::rune_ui) fn text_rows(ui: &Ui, p: Paint) -> Vec<CardRow> {
    let mut rows = Vec::new();
    rows.extend(switch(
        ui,
        p,
        &PEN,
        Feature::FillerWords,
        "lab-filler-words",
    ));
    rows.extend(switch(
        ui,
        p,
        &PEN,
        Feature::OutputFixes,
        "lab-output-fixes",
    ));
    rows.extend(switch(
        ui,
        p,
        &PASTE,
        Feature::SmartSpacing,
        "lab-smart-spacing",
    ));
    rows
}

/// The names read on screen go to AI cleanup too
/// (`labs.screen_vocabulary_cleanup`), under Use names on screen while that
/// is on; its line says what a cloud engine receives.
fn names_to_cleanup(ui: &Ui, p: Paint) -> Option<CardRow> {
    if !ui.platform.caps.screen_vocabulary || !ui.settings.screen_vocabulary {
        return None;
    }
    Some(
        icon_toggle_row(
            p,
            "screen-vocabulary-cleanup",
            &SPARKLES,
            tr("Also give them to AI cleanup"),
            tr("Cleanup can fix a name the speech model misheard. With a cloud engine these names are sent to it with the dictation."),
            ui.settings.labs.screen_vocabulary_cleanup,
            |ui: &mut Ui| {
                ui.update(|settings| {
                    settings.labs.screen_vocabulary_cleanup =
                        !settings.labs.screen_vocabulary_cleanup;
                });
            },
        )
        .into(),
    )
}

/// Lower every app is on and dictation mutes or lowers other audio, but
/// macOS hasn't allowed the system audio tap it works through.
pub(in crate::rune_ui) fn lowers_without_permission(ui: &Ui) -> bool {
    use RecordingAudioBehavior as Behavior;
    offered(ui, Feature::LowerEveryApp)
        && Feature::LowerEveryApp.on(&ui.settings)
        && !ui.platform.system_audio
        && matches!(
            ui.settings.recording_audio_behavior,
            Behavior::Mute | Behavior::Duck
        )
}

/// Lower every app turns the others down through macOS's system audio tap:
/// until macOS allows it, a row asks. Also pause the browser has the same
/// row of its own (`pause_browser_rows`), so one of them shows.
fn system_audio(ui: &Ui, p: Paint) -> Option<CardRow> {
    if !lowers_without_permission(ui) {
        return None;
    }
    let control = if ui.platform.asked(PermissionKind::SystemAudio) {
        PermissionControl::Waiting
    } else {
        PermissionControl::Allow
    };
    Some(
        icon_row(
            p,
            "lower-every-app-audio",
            &SPEAKER,
            tr("Screen & System Audio Recording"),
            Some(tr(
                "Lets VibeHex turn down apps macOS can't, such as on a monitor",
            )),
            permission_control(
                p,
                "lower-every-app-allow",
                control,
                ButtonKind::Secondary,
                |ui: &mut Ui| ui.ask(PlatformRequest::SystemAudio),
            ),
        )
        .into(),
    )
}
