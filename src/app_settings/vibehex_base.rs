//! VibeHex's own word on Hex's labs, where settings are read and written
//! (the owner's decisions of 2026-12-22, `docs/upstream-sync.md`): the base
//! labs switch on once for everyone, and the labs VibeHex hides stay off in
//! memory while the file keeps what it saved. Here too: screenshots stay in
//! the folder they were going to when the default folder changed.

use super::AppSettings;
use crate::labs::Feature;
use std::path::PathBuf;

/// The base labs ([`Feature::vibehex_base`]) were switched on. Among
/// `MIGRATIONS`, so `AppSettings::default()` keeps them off as Hex's tests
/// expect; a new install goes through [`AppSettings::vibehex_new_install`].
pub(super) const BASE_MIGRATION: &str = "vibehex-base-labs";

/// Screenshots went to the Desktop, or to Hex's `~/Pictures/Hex`, before
/// `~/Pictures/VibeHex` became the default; whoever had one keeps it.
pub(super) const SCREENSHOT_FOLDER_MIGRATION: &str = "vibehex-screenshot-folder";

/// The folders screenshots went to by default before.
pub(super) struct OldFolders {
    /// Hex's, `~/Pictures/Hex`.
    hex: PathBuf,
    /// The fork's, `~/Desktop`; `None` where no home folder is known.
    desktop: Option<PathBuf>,
}

impl OldFolders {
    /// This computer's. Tests get folders that aren't there, so none reads
    /// the real home.
    pub(super) fn of_this_mac() -> Self {
        if cfg!(test) {
            return Self {
                hex: PathBuf::from("/nonexistent/Pictures/Hex"),
                desktop: None,
            };
        }
        Self {
            hex: crate::app_paths::pictures_dir().join("Hex"),
            desktop: dirs::desktop_dir()
                .or_else(|| crate::app_paths::home_dir().map(|home| home.join("Desktop"))),
        }
    }
}

impl AppSettings {
    /// Saves the old default folder as the chosen one, once, where no folder
    /// was chosen: Hex's where it exists, else the Desktop for whoever takes
    /// screenshots or records the screen.
    pub(super) fn keep_screenshot_folder_once(&mut self, old: &OldFolders) {
        if self.has_migration(SCREENSHOT_FOLDER_MIGRATION) {
            return;
        }
        self.migrations.push(SCREENSHOT_FOLDER_MIGRATION.into());
        if self.screenshots.folder.is_some() {
            return;
        }
        if old.hex.is_dir() {
            self.screenshots.folder = Some(old.hex.clone());
        } else if self.labs.screenshots || self.labs.screen_recording {
            self.screenshots.folder = old.desktop.clone();
        }
    }

    /// What settings hold where no file was ever saved.
    pub(super) fn vibehex_new_install() -> Self {
        let mut settings = Self::default();
        settings.turn_on_vibehex_base();
        settings
    }

    /// Switches the whole base on the first time this version reads a file,
    /// a saved `false` included: until now `false` couldn't say whether
    /// anyone had chosen it. After that nobody's choice is touched.
    pub(super) fn turn_on_vibehex_base_once(&mut self) {
        if !self.has_migration(BASE_MIGRATION) {
            self.turn_on_vibehex_base();
            self.migrations.push(BASE_MIGRATION.into());
        }
    }

    /// Whether the person turned off `feature`, a base lab with no row of its
    /// own: Labs lists it until it is on again.
    pub fn base_turned_off(&self, feature: Feature) -> bool {
        feature.vibehex_base_without_row()
            && self.has_migration(BASE_MIGRATION)
            && !feature.on(self)
    }

    fn turn_on_vibehex_base(&mut self) {
        for feature in Feature::ALL {
            if feature.vibehex_base() {
                feature.set_field(self, true);
            }
        }
    }
}

/// Whether this build holds `feature` off whatever is saved: a stable one,
/// for the labs VibeHex hides, except one that keeps running.
fn held_off(feature: Feature) -> bool {
    feature.vibehex_hides() && !feature.runs()
}

/// Whether this build holds any lab off, so a save must put the file's own
/// values back ([`keep_saved_hidden`]).
pub(super) fn holds_any_off() -> bool {
    Feature::ALL.into_iter().any(held_off)
}

/// Whether a shortcut saved in `settings` works only through `feature`, so
/// holding it off would take the shortcut away: § alone. A shortcut on the
/// middle button needs Mouse shortcuts, which Labs lists; Middle mouse
/// dictation is a gesture of its own that leaves such a shortcut alone.
fn needed(feature: Feature, settings: &AppSettings) -> bool {
    feature == Feature::SectionKeyAlone && settings.section_key_allowed()
}

/// Turns the labs VibeHex hides off in memory, as `Policy::enforce` does
/// for managed ones, so code reading `settings.labs` directly never runs
/// one that has no switch to turn it off with. One a saved shortcut needs
/// stays as saved.
pub(super) fn hold_hidden_off(settings: &mut AppSettings) {
    for feature in Feature::ALL {
        if held_off(feature) && !needed(feature, settings) {
            feature.set_field(settings, false);
        }
    }
}

/// Puts the file's own values of those labs back before `settings` are
/// written, as `Policy::keep_saved` does.
pub(super) fn keep_saved_hidden(settings: &mut AppSettings, saved: &AppSettings) {
    for feature in Feature::ALL {
        if held_off(feature) {
            feature.set_field(settings, feature.on(saved));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_settings::SETTINGS_TEMP_SEQUENCE;
    use crate::policy::{Lock, Policy};
    use serde_json::{Value, json};
    use std::path::PathBuf;
    use std::sync::atomic::Ordering;

    struct Folder(PathBuf);

    impl Folder {
        fn new() -> Self {
            let sequence = SETTINGS_TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
            let folder = std::env::temp_dir().join(format!(
                "vibehex-base-labs-{}-{sequence}",
                std::process::id()
            ));
            std::fs::create_dir_all(&folder).unwrap();
            Self(folder)
        }

        fn with(settings: &Value) -> Self {
            let folder = Self::new();
            std::fs::write(folder.file(), settings.to_string()).unwrap();
            folder
        }

        fn file(&self) -> PathBuf {
            self.0.join("settings.json")
        }

        fn saved(&self) -> Value {
            serde_json::from_slice(&std::fs::read(self.file()).unwrap()).unwrap()
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn base() -> impl Iterator<Item = Feature> {
        Feature::ALL
            .into_iter()
            .filter(|feature| feature.vibehex_base())
    }

    #[test]
    fn screenshots_stay_in_the_folder_they_went_to() {
        let home = Folder::new();
        let old = OldFolders {
            hex: home.0.join("Pictures/Hex"),
            desktop: Some(home.0.join("Desktop")),
        };
        let before = |screenshots: bool, recording: bool| {
            let mut settings = AppSettings::default();
            settings
                .migrations
                .retain(|id| id != SCREENSHOT_FOLDER_MIGRATION);
            settings.labs.screenshots = screenshots;
            settings.labs.screen_recording = recording;
            settings
        };
        let after = |mut settings: AppSettings| {
            settings.keep_screenshot_folder_once(&old);
            settings.screenshots.folder
        };

        assert_eq!(after(before(false, false)), None);
        assert_eq!(after(before(true, false)), old.desktop);
        assert_eq!(after(before(false, true)), old.desktop);

        std::fs::create_dir_all(&old.hex).unwrap();
        assert_eq!(after(before(false, false)), Some(old.hex.clone()));
        assert_eq!(after(before(true, true)), Some(old.hex.clone()));
        let mut chosen = before(true, true);
        chosen.screenshots.folder = Some("/tmp/shots".into());
        assert_eq!(after(chosen), Some("/tmp/shots".into()));

        // A new install, and anyone it already ran for, keeps the default.
        let mut settings = AppSettings::default();
        settings.labs.screenshots = true;
        assert_eq!(after(settings), None);
    }

    /// Files has no row of its own: turned off by Assistant or the command
    /// line it gets its Labs card back; Smart spacing has a row and doesn't.
    #[test]
    fn a_part_without_a_row_is_offered_again_once_it_is_off() {
        // A file from before the base: off, and nobody turned it off.
        let mut settings = AppSettings::default();
        settings.migrations.retain(|name| name != BASE_MIGRATION);
        assert!(!settings.base_turned_off(Feature::Files), "before the base");
        settings.turn_on_vibehex_base_once();
        assert!(!settings.base_turned_off(Feature::Files));
        Feature::Files.set_field(&mut settings, false);
        Feature::SmartSpacing.set_field(&mut settings, false);
        assert!(settings.base_turned_off(Feature::Files));
        assert!(!settings.base_turned_off(Feature::SmartSpacing));
        for feature in Feature::ALL {
            assert!(!feature.vibehex_base_without_row() || feature.vibehex_base());
        }
    }

    #[test]
    fn a_new_install_starts_with_the_whole_base_on() {
        let folder = Folder::new();
        let settings = AppSettings::load_from(&folder.file()).unwrap();
        assert!(base().all(|feature| feature.on(&settings)));
        assert!(
            base().all(|feature| !feature.on(&AppSettings::default())),
            "the defaults stay Hex's"
        );
        // The first save keeps it, and the next start reads the same.
        let mut edit = settings.clone();
        edit.sound_effects = false;
        settings
            .update_at(&edit, &folder.file(), Policy::default())
            .unwrap();
        let reloaded = AppSettings::load_from(&folder.file()).unwrap();
        assert!(!reloaded.sound_effects);
        assert!(base().all(|feature| feature.on(&reloaded)));
    }

    #[test]
    fn a_saved_off_turns_on_once_and_a_later_off_stays() {
        let folder = Folder::with(&json!({
            "labs": {"files": false, "smart_spacing": false, "live_text": false},
            "pause_browser_media": false,
        }));
        let settings = AppSettings::load_from(&folder.file()).unwrap();
        assert!(base().all(|feature| feature.on(&settings)));
        assert!(!settings.labs.live_text, "an option stays as saved");
        assert_eq!(
            folder.saved()["labs"]["files"],
            json!(true),
            "and it is saved"
        );

        let mut edit = settings.clone();
        edit.labs.files = false;
        edit.pause_browser_media = false;
        settings
            .update_at(&edit, &folder.file(), Policy::default())
            .unwrap();
        let second = AppSettings::load_from(&folder.file()).unwrap();
        for feature in base() {
            let off = matches!(feature, Feature::Files | Feature::PauseBrowser);
            assert_eq!(feature.on(&second), !off, "{feature:?}");
        }
    }

    /// Under the Labs lock the base reads off, and the file still gets it
    /// on, so it is there once the lock goes.
    #[test]
    fn a_lock_holds_the_base_off_without_losing_it() {
        let folder = Folder::with(&json!({"labs": {"files": false}}));
        let policy = Policy::default().with(Lock::Labs);
        let (locked, _) = AppSettings::read_managed_from(&folder.file(), policy).unwrap();
        assert!(!locked.labs.files);
        let mut edit = locked.clone();
        edit.sound_effects = !locked.sound_effects;
        locked.update_at(&edit, &folder.file(), policy).unwrap();
        assert_eq!(folder.saved()["labs"]["files"], json!(true));
    }

    /// A stable build runs no lab it hides, whatever is saved, and leaves
    /// the saved value in the file.
    #[test]
    fn a_hidden_lab_is_off_in_memory_and_kept_in_the_file() {
        let folder = Folder::with(&json!({
            "labs": {"signature": true, "copy_only": true, "k_quant_models": true, "yolo_mode": true},
        }));
        let _stable = crate::dev_build::pretend_stable();
        let settings = AppSettings::load_from(&folder.file()).unwrap();
        assert!(!settings.labs.signature && !settings.labs.copy_only);
        assert!(settings.labs.yolo_mode, "an option is not held");
        assert!(
            settings.labs.k_quant_models,
            "a model in use keeps the lab that lets it load"
        );
        let mut edit = settings.clone();
        edit.sound_effects = !settings.sound_effects;
        let saved = settings
            .update_at(&edit, &folder.file(), Policy::default())
            .unwrap();
        assert!(!saved.labs.signature);
        let file = folder.saved();
        assert_eq!(file["labs"]["signature"], json!(true));
        assert_eq!(file["labs"]["copy_only"], json!(true));
    }

    /// § alone and the middle button, bound while their labs were on, keep
    /// working in a stable build that hides them; without such a shortcut
    /// the labs are off. A bound second dictation shortcut goes off.
    #[cfg(target_os = "macos")]
    #[test]
    fn a_hidden_lab_never_takes_away_a_saved_shortcut() {
        use crate::app_settings::hotkeys::ISO_SECTION_KEY_CODE;
        use crate::app_settings::{ExtraDictationHotkey, HotkeyBinding, HotkeyKey};
        let alone = |key: HotkeyKey| HotkeyBinding {
            modifiers: Default::default(),
            key: Some(key),
        };
        let section = alone(HotkeyKey {
            code: ISO_SECTION_KEY_CODE,
            label: "§".into(),
        });
        let load = |settings: &AppSettings| {
            let folder = Folder::with(&serde_json::to_value(settings).unwrap());
            (AppSettings::load_from(&folder.file()).unwrap(), folder)
        };
        let mut labs_on = AppSettings::default();
        labs_on.labs.section_key_alone = true;
        labs_on.labs.middle_mouse_dictation = true;
        labs_on.labs.second_dictation_shortcut = true;
        let _stable = crate::dev_build::pretend_stable();

        // Nothing needs them.
        let (settings, _folder) = load(&labs_on);
        assert!(!settings.labs.section_key_alone && !settings.labs.middle_mouse_dictation);

        // § alone, in a required slot, an optional one, and a row.
        let mut dictation = labs_on.clone();
        dictation.dictation_hotkey = section.clone();
        let mut paste = labs_on.clone();
        paste.paste_last_hotkey = Some(section.clone());
        let mut row = labs_on.clone();
        row.extra_dictation_hotkeys.push(ExtraDictationHotkey {
            binding: Some(section.clone()),
            ..Default::default()
        });
        for saved in [&dictation, &paste, &row] {
            let (settings, _folder) = load(saved);
            assert!(settings.labs.section_key_alone);
            assert!(!settings.labs.middle_mouse_dictation);
            assert_eq!(settings.dictation_hotkey, saved.dictation_hotkey);
            assert_eq!(settings.paste_last_hotkey, saved.paste_last_hotkey);
            assert_eq!(
                settings.extra_dictation_hotkeys,
                saved.extra_dictation_hotkeys
            );
        }

        // Another save keeps the shortcut; giving it up lets the lab go, and
        // the file keeps the switch as it was.
        let (settings, folder) = load(&paste);
        let mut edit = settings.clone();
        edit.sound_effects = !settings.sound_effects;
        let settings = settings
            .update_at(&edit, &folder.file(), Policy::default())
            .unwrap();
        assert!(settings.labs.section_key_alone);
        assert_eq!(settings.paste_last_hotkey, Some(section));
        let mut edit = settings.clone();
        edit.paste_last_hotkey = None;
        let settings = settings
            .update_at(&edit, &folder.file(), Policy::default())
            .unwrap();
        assert!(!settings.labs.section_key_alone);
        assert_eq!(folder.saved()["labs"]["section_key_alone"], json!(true));

        // The middle button is Mouse shortcuts' key, not the hidden lab's.
        let middle = alone(HotkeyKey::mouse(crate::middle_mouse_dictation::MIDDLE_BUTTON).unwrap());
        let mut mouse = labs_on.clone();
        mouse.labs.mouse_shortcuts = true;
        mouse.dictation_hotkey = middle.clone();
        let (settings, _folder) = load(&mouse);
        assert_eq!(settings.dictation_hotkey, middle);
        assert!(settings.labs.mouse_shortcuts && !settings.labs.middle_mouse_dictation);

        let mut second = labs_on;
        second.second_dictation_hotkey = Some(HotkeyBinding::capture_default());
        let (settings, _folder) = load(&second);
        assert!(!settings.labs.second_dictation_shortcut);
        assert_eq!(settings.active_second_dictation_hotkey(), None);
    }

    /// A file that can't be read or parsed leaves a session with the base
    /// on, as in a new install, and the file as it is.
    #[test]
    fn a_broken_file_still_runs_with_the_base_on() {
        for broken in [&b"{\"labs\": "[..], b"[]", b""] {
            let folder = Folder::new();
            std::fs::write(folder.file(), broken).unwrap();
            let (settings, issue) = AppSettings::load_checked_from(&folder.file()).unwrap();
            assert!(issue.is_some());
            assert!(base().all(|feature| feature.on(&settings)));
            let mut edit = settings.clone();
            edit.sound_effects = !settings.sound_effects;
            assert!(
                settings
                    .update_at(&edit, &folder.file(), Policy::default())
                    .is_err()
            );
            assert_eq!(std::fs::read(folder.file()).unwrap(), broken);
        }
        // A folder in its place can't be read at all.
        let folder = Folder::new();
        std::fs::create_dir(folder.file()).unwrap();
        let (settings, issue) = AppSettings::load_checked_from(&folder.file()).unwrap();
        assert!(issue.is_some());
        assert!(base().all(|feature| feature.on(&settings)));
        assert!(folder.file().is_dir());
    }
}
