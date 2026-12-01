//! After an update, a way into what changed: for two weeks a new
//! conversation offers "Updated to <version>" among its suggestions, over
//! "Set VibeHex up for me" (`suggestions`), and a press asks what's new
//! since the version run before, from the release notes
//! (`assistant::releases`). Asked once, it goes. There is no
//! first-launch bubble on the face to show it in; the Start screen is
//! where the Assistant's other ways in are. The sidebar's dot after an
//! update is What's new's (`rune_ui::whats_new`), not Assistant's.

use super::super::Ui;
use crate::assistant::intent;
use crate::desktop::i18n::tr;

/// The question a press asks, in the window's language.
const QUESTION: &str = "What's new since my last version?";

/// The version updated to, while it hasn't been asked about since: the
/// start page's Updated to suggestion (`suggestions`).
pub(super) fn offered(ui: &Ui) -> Option<&str> {
    let (version, at) = ui.assistant.updated.as_ref()?;
    let asked = ui
        .assistant
        .store
        .conversations()
        .iter()
        .any(|conversation| {
            conversation.turns.iter().any(|turn| {
                turn.created_ms >= *at
                    && (turn.question == tr(QUESTION) || intent::releases(&turn.question).is_some())
            })
        });
    (!asked).then_some(version.as_str())
}

/// What the Updated to row does: asks what's new since the version run
/// before, in Assistant's language, from the release notes.
pub(super) fn ask(ui: &mut Ui) -> bool {
    let question = crate::assistant::language::within(&ui.settings, || tr(QUESTION).to_owned());
    super::composer::ask_releases(ui, question)
}
