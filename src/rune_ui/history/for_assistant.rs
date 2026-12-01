//! VibeHex: what Assistant reads of History: how many entries it keeps,
//! and which dictations went through AI cleanup, never a word of them.

use super::HistoryPane;
use crate::history::{HistoryEntry, HistoryKind};

impl HistoryPane {
    /// How many entries History keeps, up to `most`: a count only, for
    /// Assistant's returning setup.
    pub(in crate::rune_ui) fn kept(&self, most: usize) -> usize {
        match &self.store {
            Some(store) => store.recent(most).len(),
            None => self.entries.len().min(most),
        }
    }

    /// The newest `most` entries History keeps, newest first, read from
    /// the store whatever the pane shows: its own list is stale off the
    /// pane and narrowed by a search.
    pub(super) fn newest(&self, most: usize) -> Vec<HistoryEntry> {
        match &self.store {
            Some(store) => store.recent(most),
            None => self.entries.iter().take(most).cloned().collect(),
        }
    }

    /// What Assistant's start page reads of the newest `most` entries
    /// (`assistant::suggest`): each dictation that went through AI cleanup,
    /// newest first, when, and the engine's reason when it fell back.
    /// Never a word of what was said.
    pub(in crate::rune_ui) fn cleanups(
        &self,
        most: usize,
    ) -> Vec<crate::assistant::suggest::Cleaned> {
        self.newest(most)
            .iter()
            .filter(|entry| entry.kind == HistoryKind::Dictation)
            .filter_map(|entry| {
                let processing = entry.processing.as_ref()?;
                Some(crate::assistant::suggest::Cleaned {
                    at_ms: entry.timestamp_ms,
                    fallback: processing.fallback.clone(),
                })
            })
            .collect()
    }
}
