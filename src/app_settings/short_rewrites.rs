//! VibeHex: Labs › Paste short dictations fast keeps one word limit for
//! every mode. Hex saves it per mode (`post_processing.skip_under_words`)
//! and sets it in the Modes editor, which VibeHex hides; its zero means no
//! limit, so the switch alone did nothing.

use super::{AppSettings, DictationMode};

/// The limit the switch starts with, in words.
const START: u32 = 5;

impl AppSettings {
    fn every_mode(&mut self) -> impl Iterator<Item = &mut DictationMode> {
        let processing = &mut self.dictation_processing;
        std::iter::once(&mut processing.default_mode).chain(processing.modes.iter_mut())
    }

    /// The limit the lab's card shows: Global's.
    pub(crate) fn short_rewrite_limit(&self) -> u32 {
        let global = &self.dictation_processing.default_mode;
        global.post_processing.skip_under_words
    }

    /// Dictations under `words` skip AI cleanup, in every mode.
    pub(crate) fn set_short_rewrite_limit(&mut self, words: u32) {
        for mode in self.every_mode() {
            mode.post_processing.skip_under_words = words;
        }
    }

    /// Gives the lab a limit as it turns on, unless some mode has one.
    pub(crate) fn start_short_rewrite_limit(&mut self) {
        if self
            .every_mode()
            .all(|mode| mode.post_processing.skip_under_words == 0)
        {
            self.set_short_rewrite_limit(START);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::labs::Feature;

    #[test]
    fn turning_it_on_gives_a_working_limit_and_keeps_a_chosen_one() {
        let mut settings = AppSettings::default();
        let chat = settings.dictation_processing.default_mode.clone();
        settings.dictation_processing.modes.push(chat);
        Feature::SkipShortRewrites.set(&mut settings, true);
        assert_eq!(settings.short_rewrite_limit(), START);
        assert!(
            settings
                .every_mode()
                .all(|mode| mode.post_processing.skip_under_words == START)
        );

        settings.set_short_rewrite_limit(20);
        Feature::SkipShortRewrites.set(&mut settings, false);
        Feature::SkipShortRewrites.set(&mut settings, true);
        assert_eq!(settings.short_rewrite_limit(), 20);
    }
}
