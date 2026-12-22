//! VibeHex's own Labs: which features VibeHex added and which of Hex's it
//! reworked (their cards carry a star), which of Hex's labs a stable
//! VibeHex leaves out, the English copy of VibeHex's cards, where feedback
//! goes, and the runtime switches of VibeHex's labs. Kept apart from Hex's
//! registry files so an upstream sync only touches one arm per match there.
//!
//! VibeHex's switches are not read from Hex's switch bank ([`super::BANK`]):
//! each has its own atomic here, so a lab Hex adds can never land on one.
//! (The bank gives every row of the registry its own bit by its place in
//! the table, so the fork's rows hold bank bits too; no gate reads them.)

use std::sync::atomic::{AtomicBool, Ordering};

use super::Feature;
use crate::app_settings::LabsSettings;

/// Where feedback on VibeHex goes.
pub const FEEDBACK_EMAIL: &str = "zelenpro@gmail.com";

/// A `mailto:` link that opens a new message to [`FEEDBACK_EMAIL`] whose
/// subject names the running version.
pub fn feedback_mailto(version: &str) -> String {
    format!(
        "mailto:{FEEDBACK_EMAIL}?subject={}",
        mailto_encode(&format!("VibeHex feedback (version {version})"))
    )
}

/// Percent-encodes a `mailto:` query value: everything but unreserved
/// characters, so spaces become `%20` (not `+`, which mail apps show as is).
fn mailto_encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                out.push(byte as char)
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

impl Feature {
    /// Whether VibeHex added this feature: Hex itself (anomalyco/hex) has
    /// no such lab. Settings › Labs marks these rows with a star.
    pub const fn vibehex(self) -> bool {
        matches!(
            self,
            Self::AiCleanupServer
                | Self::CleanupProgress
                | Self::CollapsibleSidebar
                | Self::Files
                | Self::LowerEveryApp
                | Self::Playback
                | Self::RussianVibeCoding
                | Self::StopShortcut
                | Self::VocabularyPasteList
                | Self::VocabularyQuickAdd
        )
    }

    /// Whether VibeHex reworked this feature: Hex has the lab, and VibeHex
    /// changed how it works. Settings › Labs gives these rows the same star,
    /// said "Reworked in VibeHex" (the owner's request of 2026-11-17).
    ///
    /// - Rewrite reads nearby text (Hex's name): works on every cleanup
    ///   engine, not only OpenCode, and cuts keys and tokens out
    ///   (`dictation::caret_prompt`).
    ///
    /// Enhanced screen vocabulary, the other one, is no lab any more: Hex
    /// graduated it into Output (`screen_vocabulary`).
    pub const fn vibehex_reworked(self) -> bool {
        matches!(self, Self::CursorContext)
    }

    /// The fork's card title for a Hex lab it reworked, in place of Hex's
    /// ([`Feature::hex_title`]), so the name says it is the improved one
    /// (the owner's request of 2026-11-17). Its `hex labs` name, settings
    /// keys and Hex's website stay Hex's.
    pub(super) const fn vibehex_renamed(self) -> Option<&'static str> {
        match self {
            Self::CursorContext => Some("Enhanced cursor context"),
            _ => None,
        }
    }

    /// The fork's one line for a Hex lab's card where Hex's no longer says
    /// what happens: Hex's rewrite was OpenCode's, and here every cleanup
    /// engine reads the nearby text; Hex's limit for short dictations sat in
    /// the Modes editor, which VibeHex hides.
    pub(super) const fn vibehex_reworded(self) -> Option<&'static str> {
        match self {
            Self::CursorContext => Some(
                "AI cleanup uses the text around the cursor to spell names and terms right and fit where it pastes.",
            ),
            // The limit is on the card, and any engine may clean up.
            Self::SkipShortRewrites => {
                Some("Dictations under a few words paste right away, without AI cleanup")
            }
            _ => None,
        }
    }

    /// The labs that are part of VibeHex itself: on for everyone and left
    /// out of Settings › Labs (the owner's answers of 2026-12-22,
    /// `docs/upstream-sync.md`). `LabsSettings::default()` still has them
    /// off, as Hex's tests expect; `app_settings::vibehex_base` switches
    /// them on once. Those with a switch have a row in ordinary settings.
    pub const fn vibehex_base(self) -> bool {
        matches!(
            self,
            Self::AiCleanupServer
                | Self::CancelAnyMode
                | Self::CleanupProgress
                | Self::CollapsibleSidebar
                | Self::CursorContext
                | Self::Files
                | Self::FillerWords
                | Self::HistoryStats
                | Self::LowerEveryApp
                | Self::MeetingExcludeDictation
                | Self::MeetingPause
                | Self::MeetingRetranscribe
                | Self::OutputFixes
                | Self::PauseBrowser
                | Self::Playback
                | Self::RecentDictations
                | Self::SmartSpacing
                | Self::VocabularyPasteList
                | Self::VocabularyQuickAdd
                | Self::VocabularySpellings
        )
    }

    /// Hex labs VibeHex leaves out of a stable build, as Hex does its
    /// developer tools (the owner's answers of 2026-11-09, 2026-11-16,
    /// 2026-11-30 and the whole "Removed" list of 2026-12-22,
    /// `docs/upstream-sync.md`): not listed, refused by `hex settings`, and
    /// off in memory even where the saved file says on; the file keeps its
    /// value (`app_settings::vibehex_base::hold_hidden_off`). A dev build
    /// keeps them, as it keeps Hex's developer labs.
    pub const fn vibehex_hides(self) -> bool {
        matches!(
            self,
            Self::AnnotateAgentInstall
                | Self::AnnotateAgentTools
                | Self::AnnotateArrowSuggestions
                | Self::AnnotateLastSession
                | Self::AnnotateRepeatSend
                | Self::AnnotateReplay
                | Self::AnnotateShortcutPastes
                | Self::ClassicIndicator
                | Self::CleanUpWithAppleIntelligence
                | Self::ClipboardPhrase
                | Self::CopyCaptureZip
                | Self::CopyDictationAudio
                | Self::CopyOnly
                | Self::DictationMic
                | Self::DictationStyle
                | Self::DropTranscribe
                | Self::HistoryStatsStrip
                | Self::HorizonTyping
                | Self::HudHeight
                | Self::IndicatorFollowsMouse
                | Self::ItalianCleanup
                | Self::KQuantModels
                | Self::MeetingImportCli
                | Self::MiddleMouseDictation
                | Self::ModelInPlace
                | Self::ModesEditor
                | Self::NeutralVoice
                | Self::PasteDictationAudio
                | Self::PauseMenu
                | Self::PickerDownloaded
                | Self::PromptRewrite
                | Self::SecondDictationShortcut
                | Self::SectionKeyAlone
                | Self::ShortcutPicksMode
                | Self::Signature
                | Self::StopPhrase
                | Self::Translate
                | Self::VocabularyMenu
                | Self::VoicePrompt
        )
    }

    /// A hidden lab whose saved "on" still counts: a K-quant speech model
    /// can only have been imported with K-quant models on, and turning that
    /// off would take the model away from someone dictating with it.
    pub const fn vibehex_keeps_saved(self) -> bool {
        matches!(self, Self::KQuantModels)
    }

    /// Whether a switch saved on takes effect in this build: it ships the
    /// lab ([`Feature::shipped`]), or VibeHex hides one it keeps running.
    pub fn runs(self) -> bool {
        self.shipped()
            || (self.vibehex_keeps_saved()
                && self.audience().reaches(crate::dev_build::is_dev_build()))
    }

    /// Whether Settings › Labs lists it: this build ships it and it isn't
    /// part of VibeHex itself.
    pub fn listed(self) -> bool {
        self.shipped() && !self.vibehex_base()
    }

    /// A base lab with no row of its own in ordinary settings. Turned off
    /// (Assistant and `hex settings` can), it gets its Labs card back, or
    /// nothing in the window could turn it on again.
    pub const fn vibehex_base_without_row(self) -> bool {
        matches!(
            self,
            Self::AiCleanupServer
                | Self::CollapsibleSidebar
                | Self::Files
                | Self::MeetingPause
                | Self::MeetingRetranscribe
                | Self::Playback
                | Self::VocabularyPasteList
        )
    }

    /// A VibeHex lab's card title ([`Feature::title`]).
    pub(super) const fn vibehex_title(self) -> &'static str {
        match self {
            Self::AiCleanupServer => "Clean up on your own server",
            Self::VocabularyPasteList => "Vocabulary text view",
            Self::RussianVibeCoding => "Russian vibe coding",
            Self::VocabularyQuickAdd => "Add to vocabulary from a selection",
            Self::CleanupProgress => "Cleanup progress",
            Self::Files => "Files",
            Self::StopShortcut => "Stop shortcut",
            Self::CollapsibleSidebar => "Collapsible sidebar",
            Self::Playback => "Listen to the recording",
            Self::LowerEveryApp => "Lower every app",
            _ => "",
        }
    }

    /// A VibeHex lab's card line ([`Feature::summary`]).
    pub(super) const fn vibehex_summary(self) -> &'static str {
        match self {
            Self::AiCleanupServer => {
                "Rewrite dictations with OpenRouter or a local server such as LM Studio or Ollama, set up in Output"
            }
            Self::VocabularyPasteList => {
                "Edit the whole Vocabulary as text, one term per line as Term | sounds like, to paste, fix, or delete many terms at once"
            }
            Self::RussianVibeCoding => {
                "Adds 91 terms such as Claude Code, GitHub, and MCP, Russian word fixes, and cleanup instructions to your settings, and turns on Clean up with AI. Off takes back the terms, fixes, and instructions"
            }
            Self::VocabularyQuickAdd => {
                "Select a misheard word in any app and press a shortcut to add it to Vocabulary with its right spelling, which also replaces the selection where the text can be edited"
            }
            Self::CleanupProgress => {
                "While AI cleanup takes a while, a bar in place of the HUD shows how far it is, with Paste now to paste the part already cleaned and the rest as transcribed"
            }
            Self::Files => {
                "Drop audio and video files to transcribe them, clean them up, and rework the text with your own requests"
            }
            Self::StopShortcut => {
                "Another key, such as Return, finishes a dictation and pastes it, while your shortcut starts it"
            }
            Self::CollapsibleSidebar => {
                "A button beside the logo folds the sidebar into a narrow column of icons, so the pane gets the room"
            }
            Self::Playback => {
                "Play a meeting or a file from its transcript: Play beside the requests opens a player, the line playing lights up, and a click on a line plays from there"
            }
            Self::LowerEveryApp => {
                "Mute and Lower audio turn down every app, Podcasts and browsers too, when macOS can't set your output's volume, such as a monitor's. Needs system audio access"
            }
            _ => "",
        }
    }

    /// A VibeHex lab's one-line description for the CLI
    /// ([`Feature::description`]).
    pub(super) const fn vibehex_description(self) -> &'static str {
        match self {
            Self::AiCleanupServer => {
                "Clean up dictations with OpenRouter or your own OpenAI-compatible server, such as LM Studio or Ollama, instead of OpenCode"
            }
            Self::VocabularyPasteList => {
                "The Vocabulary sheet's Text view shows the whole list as text, one term per line as Term | sounds like, sounds like, to paste, fix, or delete many at once"
            }
            Self::RussianVibeCoding => {
                "Adds the Russian vibe-coding vocabulary, word fixes, and AI cleanup instructions to your settings and turns on Clean up with AI; off takes back what it added and you haven't changed"
            }
            Self::VocabularyQuickAdd => {
                "Select a misheard word in any app and press a shortcut to add it to Vocabulary with its right spelling, which also replaces the selection where the text can be edited"
            }
            Self::CleanupProgress => {
                "While AI cleanup takes a while, a bar beside the HUD shows how far it is, with Paste now to paste the part already cleaned and the rest as transcribed"
            }
            Self::Files => {
                "Drop audio and video files to transcribe them, clean them up, and rework the text with your own requests"
            }
            Self::StopShortcut => {
                "Another key, such as Return, finishes a dictation and pastes it, while your shortcut starts it (stop_hotkey)"
            }
            Self::CollapsibleSidebar => {
                "A button beside the logo folds the sidebar into a narrow column of icons, so the pane gets the room"
            }
            Self::LowerEveryApp => {
                "Mute and Lower audio turn down every other app through a system audio tap when macOS can't set the output's volume, such as a monitor's; needs system audio access"
            }
            Self::Playback => {
                "Play a meeting or a file from its transcript: Play beside the requests opens a player, the line playing lights up, and a click on a line plays from there"
            }
            _ => "",
        }
    }
}

/// VibeHex's labs a worker reads at run time, each with its own switch in
/// [`SWITCHES`], in this order. The rest (Vocabulary text view, Russian vibe
/// coding, Stop shortcut, Collapsible sidebar, Listen to the recording) are
/// read from the settings where they act.
const SWITCHED: [Feature; 5] = [
    Feature::AiCleanupServer,
    Feature::VocabularyQuickAdd,
    Feature::CleanupProgress,
    Feature::Files,
    Feature::LowerEveryApp,
];

/// This process's switch of each [`SWITCHED`] lab, written by [`store`]
/// beside Hex's state word.
static SWITCHES: [AtomicBool; SWITCHED.len()] = [const { AtomicBool::new(false) }; SWITCHED.len()];

/// Enhanced screen vocabulary's terms go to AI cleanup too: VibeHex's switch
/// under Hex's setting, written by [`store`] beside [`SWITCHES`].
static SCREEN_VOCABULARY_CLEANUP: AtomicBool = AtomicBool::new(false);

/// Whether `settings` hold `feature`'s switch on.
fn saved(settings: &LabsSettings, feature: Feature) -> bool {
    match feature {
        Feature::AiCleanupServer => settings.ai_cleanup_server,
        Feature::VocabularyQuickAdd => settings.vocabulary_quick_add,
        Feature::CleanupProgress => settings.cleanup_progress,
        Feature::Files => settings.files,
        Feature::LowerEveryApp => settings.lower_every_app,
        _ => false,
    }
}

/// The switches `settings` hold for the [`SWITCHED`] labs `reaches` admits,
/// in [`SWITCHED`]'s order.
pub(super) fn switches_where(
    settings: &LabsSettings,
    reaches: impl Fn(Feature) -> bool,
) -> [bool; SWITCHED.len()] {
    SWITCHED.map(|feature| saved(settings, feature) && reaches(feature))
}

/// Records the switches the loaded or saved settings hold, as
/// [`super::apply`] records Hex's: this build ships the lab and no
/// organization locks it.
pub(super) fn store(settings: &LabsSettings) {
    let policy = crate::policy::Policy::current();
    let on = switches_where(settings, |feature| {
        feature.shipped() && policy.labs_lock(feature).is_none()
    });
    for (switch, on) in SWITCHES.iter().zip(on) {
        switch.store(on, Ordering::Release);
    }
    SCREEN_VOCABULARY_CLEANUP.store(settings.screen_vocabulary_cleanup, Ordering::Release);
}

/// `feature`'s switch in this process, loading the saved settings first in
/// a process that never applied them.
fn switch(feature: Feature) -> bool {
    super::ensure_loaded();
    SWITCHED
        .iter()
        .position(|known| *known == feature)
        .is_some_and(|index| SWITCHES[index].load(Ordering::Acquire))
}

/// Labs › Add to vocabulary from a selection: the shortcut that adds a
/// selected misheard word to Vocabulary (macOS).
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn vocabulary_quick_add() -> bool {
    switch(Feature::VocabularyQuickAdd)
}

/// Labs › Cleanup progress: AI cleanup reports how far it is, which a plate
/// beside the HUD shows with Paste now (macOS).
pub fn cleanup_progress() -> bool {
    switch(Feature::CleanupProgress)
}

/// Labs › Files: the Files pane, its queue, and its worker (macOS).
pub fn files() -> bool {
    switch(Feature::Files)
}

/// Labs › Lower every app: Mute and Lower audio turn every other app down
/// through a system audio tap when the output has no volume (macOS).
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn lower_every_app() -> bool {
    switch(Feature::LowerEveryApp)
}

/// Enhanced screen vocabulary › Also give them to AI cleanup: a dictation's
/// screen terms reach its cleanup too, and the window is read for them
/// whatever the speech model (macOS; read as the capture becomes real and as
/// its cleanup starts). Only while `screen_vocabulary` itself is on.
pub fn screen_vocabulary_cleanup() -> bool {
    super::ensure_loaded();
    crate::app_settings::screen_vocabulary() && SCREEN_VOCABULARY_CLEANUP.load(Ordering::Acquire)
}

/// Dictation cleanup may run on OpenRouter or the person's own
/// OpenAI-compatible server instead of OpenCode (read as each dictation's
/// rewrite starts).
pub fn ai_cleanup_server() -> bool {
    switch(Feature::AiCleanupServer)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_settings::AppSettings;

    /// VibeHex hides only Hex's labs, never its own or one it made part of
    /// itself, and a stable build leaves the hidden ones out (a dev build
    /// keeps them, as tests do).
    #[test]
    fn vibehex_hides_only_hex_labs_and_only_from_a_stable_build() {
        for feature in Feature::ALL {
            assert!(
                !((feature.vibehex() || feature.vibehex_base()) && feature.vibehex_hides()),
                "{feature:?}"
            );
        }
        assert!(Feature::YoloMode.shipped());
        let _stable = crate::dev_build::pretend_stable();
        for feature in Feature::ALL.into_iter().filter(|f| f.vibehex_hides()) {
            assert!(!feature.shipped() && !feature.listed(), "{feature:?}");
            assert_eq!(feature.runs(), feature == Feature::KQuantModels);
        }
        assert!(Feature::Files.shipped());
    }

    /// The base is VibeHex itself, so Labs doesn't list it, and every lab in
    /// it ships in a stable build on a Mac.
    #[test]
    fn the_base_runs_everywhere_and_labs_never_lists_it() {
        let base: Vec<Feature> = Feature::ALL
            .into_iter()
            .filter(|feature| feature.vibehex_base())
            .collect();
        assert_eq!(base.len(), 20);
        let _stable = crate::dev_build::pretend_stable();
        for feature in base {
            assert!(feature.shipped() && !feature.listed(), "{feature:?}");
            assert!(feature.oses().contains(&super::super::Os::Macos));
        }
        assert!(Feature::StopShortcut.listed());
    }

    /// Giving the screen's terms to AI cleanup is off by default and does
    /// nothing without Enhanced screen vocabulary itself.
    #[test]
    fn screen_terms_reach_cleanup_only_with_screen_vocabulary_on() {
        assert!(!LabsSettings::default().screen_vocabulary_cleanup);
        let mut settings = AppSettings::default();
        for (vocabulary, cleanup) in [(true, false), (false, true), (true, true), (false, false)] {
            settings.screen_vocabulary = vocabulary;
            settings.labs.screen_vocabulary_cleanup = cleanup;
            super::super::apply(&settings.labs);
            crate::app_settings::apply_dictation_defaults(&settings);
            assert_eq!(screen_vocabulary_cleanup(), vocabulary && cleanup);
        }
        super::super::apply(&LabsSettings::default());
        crate::app_settings::apply_dictation_defaults(&AppSettings::default());
        assert!(!screen_vocabulary_cleanup());
    }

    /// A lab is VibeHex's own or one of Hex's it reworked, never both, and
    /// a reworked one stays in a stable build.
    #[test]
    fn no_lab_is_both_added_and_reworked() {
        for feature in Feature::ALL {
            assert!(
                !(feature.vibehex() && feature.vibehex_reworked()),
                "{feature:?}"
            );
            if feature.vibehex_reworked() {
                assert!(!feature.vibehex_hides(), "{feature:?}");
            }
        }
        let reworked: Vec<&str> = Feature::ALL
            .into_iter()
            .filter(|feature| feature.vibehex_reworked())
            .map(Feature::name)
            .collect();
        assert_eq!(reworked, ["cursor-context"]);
    }

    /// Only a reworked lab takes the fork's name, and it says so; Hex's
    /// name stays for Hex's website.
    #[test]
    fn a_reworked_lab_has_the_forks_name() {
        for feature in Feature::ALL {
            match feature.vibehex_renamed() {
                Some(title) => {
                    assert!(feature.vibehex_reworked(), "{feature:?}");
                    assert!(title.starts_with("Enhanced "), "{title}");
                    assert_eq!(feature.title(), title);
                }
                None => assert_eq!(feature.title(), feature.hex_title()),
            }
        }
        assert_eq!(
            Feature::CursorContext.hex_title(),
            "Rewrite reads nearby text"
        );
    }

    /// Rewrite reads nearby text shows in a stable build now that it runs
    /// on every cleanup engine.
    #[test]
    fn the_nearby_text_lab_is_not_hidden() {
        assert!(!Feature::CursorContext.vibehex_hides());
    }

    #[test]
    fn feedback_mailto_names_the_version_in_the_subject() {
        assert_eq!(
            feedback_mailto("0.0.0-dev-12"),
            "mailto:zelenpro@gmail.com?subject=VibeHex%20feedback%20%28version%200.0.0-dev-12%29"
        );
    }

    /// Every VibeHex lab has its card's words, and only VibeHex's labs take
    /// them from here.
    #[test]
    fn vibehex_labs_carry_their_own_copy() {
        for feature in Feature::ALL {
            let own = !feature.vibehex_title().is_empty()
                && !feature.vibehex_summary().is_empty()
                && !feature.vibehex_description().is_empty();
            assert_eq!(own, feature.vibehex(), "{feature:?}");
            if feature.vibehex() {
                assert_eq!(feature.title(), feature.vibehex_title());
                assert_eq!(feature.summary(), feature.vibehex_summary());
                assert_eq!(feature.description(), feature.vibehex_description());
            }
        }
    }

    /// No two labs share a runtime switch: turned on alone, each lab sets
    /// only its own bit of Hex's switch bank (the bank gives every row its
    /// own by construction) and at most one of VibeHex's own switches, which
    /// no other lab sets.
    #[test]
    fn no_two_labs_share_a_switch() {
        let mut seen: Vec<(Feature, [bool; SWITCHED.len()])> = Vec::new();
        for feature in Feature::ALL {
            let mut settings = AppSettings::default();
            // Russian vibe coding writes its preset too; its own switch is
            // the one under test.
            if feature == Feature::RussianVibeCoding {
                settings.labs.russian_vibe_coding = true;
            } else {
                feature.set(&mut settings, true);
            }
            let bank = super::super::encode_where(&settings.labs, |_| true);
            if feature.on_labs(&settings.labs) {
                assert!(bank.is_on(feature), "{feature:?} has no bank bit");
            }
            let own = switches_where(&settings.labs, |_| true);
            for (other, other_own) in &seen {
                assert!(
                    !own.iter().zip(other_own).any(|(a, b)| *a && *b),
                    "{feature:?} and {other:?} share a VibeHex switch"
                );
            }
            seen.push((feature, own));
        }
        for feature in SWITCHED {
            let (_, own) = seen.iter().find(|(known, _)| *known == feature).unwrap();
            assert_eq!(own.iter().filter(|on| **on).count(), 1, "{feature:?}");
        }
    }
}
