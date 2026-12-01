//! What writes a meeting's notes now, and the progress line that names it:
//! one rule for the Meetings pane and the finished-meeting capsule, which
//! both say notes are being written (#2062, #1151).

use crate::app_settings::MeetingSummaries;
use crate::desktop::i18n::{tr, tr_fill};
use crate::meeting::generator::NotesConfig;

/// The notes writer, as `meeting::generator` picks it: Apple Intelligence
/// where it can write, otherwise OpenCode. VibeHex: or the engine that
/// writes them (Codex, OpenRouter, your server, a built-in model, OpenCode
/// through Notes), by its model's name.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum NotesWriter {
    AppleIntelligence,
    OpenCode,
    Engine(String),
}

impl NotesWriter {
    /// The writer for a Summaries choice on a computer with (or without)
    /// Apple Intelligence. Summaries › OpenCode always uses OpenCode.
    pub(super) fn for_choice(summaries: MeetingSummaries, apple_intelligence: bool) -> Self {
        if summaries != MeetingSummaries::OpenCode && apple_intelligence {
            Self::AppleIntelligence
        } else {
            Self::OpenCode
        }
    }

    /// VibeHex: the writer the generator uses now. The engine Meetings ›
    /// Settings › Notes chose comes first, and AI cleanup's engine writes
    /// what was left to Apple Intelligence on a Mac without it.
    /// `engine_name` is `NotesConfig::writing_name` (or the generator's).
    pub(super) fn now(
        summaries: MeetingSummaries,
        apple_intelligence: bool,
        engine_name: impl FnOnce(bool) -> Option<String>,
    ) -> Self {
        let apple_left = summaries == MeetingSummaries::Mac && !apple_intelligence;
        match engine_name(apple_left) {
            Some(name) => Self::Engine(name),
            None => Self::for_choice(summaries, apple_intelligence),
        }
    }

    /// VibeHex: [`NotesWriter::now`] from the window's settings.
    pub(super) fn from_settings(
        settings: &crate::app_settings::AppSettings,
        apple_intelligence: bool,
    ) -> Self {
        let config = NotesConfig::from_settings(settings);
        Self::now(settings.meetings.summaries, apple_intelligence, |left| {
            config.writing_name(left)
        })
    }

    /// What a pane or capsule says while this writer writes the notes.
    pub(super) fn running_label(&self) -> String {
        match self {
            Self::AppleIntelligence => {
                tr("Writing a title and summary with Apple Intelligence…").to_owned()
            }
            Self::OpenCode => tr("Writing a title and summary with OpenCode…").to_owned(),
            Self::Engine(name) => tr_fill("Writing notes with {}…", name),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use MeetingSummaries::{Mac, Off, OpenCode};

    /// The progress line names the writer the generator picks: Apple
    /// Intelligence where it can write, unless Summaries sends notes to
    /// OpenCode.
    #[test]
    fn the_progress_line_names_the_writer_the_generator_picks() {
        for summaries in [Mac, Off] {
            let writer = NotesWriter::for_choice(summaries, true);
            assert_eq!(writer, NotesWriter::AppleIntelligence, "{summaries:?}");
            assert!(writer.running_label().contains("Apple Intelligence"));
        }
        for (summaries, apple_intelligence) in [
            (Mac, false),
            (Off, false),
            (OpenCode, false),
            (OpenCode, true),
        ] {
            let writer = NotesWriter::for_choice(summaries, apple_intelligence);
            assert_eq!(
                writer,
                NotesWriter::OpenCode,
                "{summaries:?}, Apple Intelligence {apple_intelligence}"
            );
            assert!(writer.running_label().contains("OpenCode"));
        }
    }

    /// VibeHex: the engine Notes chose is named, whatever Summaries says,
    /// and AI cleanup's engine stands in only for a missing Apple
    /// Intelligence.
    #[test]
    fn the_progress_line_names_the_engine_that_writes() {
        let codex = |_: bool| Some("GPT-5.5 Codex".to_owned());
        for summaries in [Mac, Off, OpenCode] {
            let writer = NotesWriter::now(summaries, true, codex);
            assert_eq!(writer, NotesWriter::Engine("GPT-5.5 Codex".into()));
            assert!(writer.running_label().contains("GPT-5.5 Codex"));
        }
        let left = |left: bool| left.then(|| "Qwen3 4B".to_owned());
        assert_eq!(
            NotesWriter::now(Mac, false, left),
            NotesWriter::Engine("Qwen3 4B".into())
        );
        assert_eq!(
            NotesWriter::now(Mac, true, left),
            NotesWriter::AppleIntelligence
        );
        assert_eq!(
            NotesWriter::now(OpenCode, false, left),
            NotesWriter::OpenCode
        );
    }
}
