//! The rewrite's request: the protocol, the mode's instructions, the
//! Vocabulary, and the context, then the transcript. VibeHex: in two parts,
//! so a chat server takes them as its system and user messages.

use super::{PROTOCOL_PROMPT, Profile, Source};
use crate::dictation::context::ContextSnapshot;
use crate::dictation::vocabulary::VocabularyEntry;

/// The whole request as one prompt, for OpenCode.
pub(super) fn prompt(
    profile: &Profile,
    transcript: &str,
    context: &ContextSnapshot,
    vocabulary: &[VocabularyEntry],
    source: Source,
) -> String {
    // Labs › Cursor context: the text around the caret, which VibeHex's
    // `prompt_parts` carries ahead of the transcript for every engine.
    let context = crate::dictation::caret_prompt::cleanup::for_source(context, source);
    let (instructions, transcript) = prompt_parts(profile, transcript, &context, vocabulary);
    format!("{instructions}\n\n{transcript}")
}

/// The prompt as its instructions (protocol, profile instructions,
/// vocabulary, and context) and the transcript block, which a chat server
/// takes as the system and user messages. VibeHex: the text around the caret
/// leads the transcript's part, as in Hex's one prompt.
pub(super) fn prompt_parts(
    profile: &Profile,
    transcript: &str,
    context: &ContextSnapshot,
    vocabulary: &[VocabularyEntry],
) -> (String, String) {
    let application = context.application.as_deref().unwrap_or("unknown");
    let host = context.browser_host().unwrap_or("none");
    (
        format!(
            "{PROTOCOL_PROMPT}\n\nProfile instructions:\n{}\n\n{}{}Foreground application: {application}\nBrowser host: {host}",
            profile.prompt,
            vocabulary_lines(vocabulary),
            // VibeHex: the screen terms cleanup is given, if any.
            crate::dictation::screen_vocabulary::cleanup::lines(&context.screen_terms)
        ),
        format!(
            "{}Raw transcript:\n<transcript>\n{transcript}\n</transcript>",
            crate::dictation::caret_prompt::cleanup::section_in(context)
        ),
    )
}

/// The vocabulary as prompt lines, so a rewrite spells its terms right;
/// nothing when it is empty (or its experiment is off). A term's "sounds
/// like" spellings point at it (`Лэбс → Labs`), as a replacement rule reads:
/// small local models kept a listed spelling as acceptable when it read
/// "Labs (may be transcribed as Лэбс)", and wrote the term far more often
/// from the arrow (Gemma 4 E2B: 36 of 44 misheard forms against 23, on a
/// person's own History).
pub(crate) fn vocabulary_lines(vocabulary: &[VocabularyEntry]) -> String {
    if vocabulary.is_empty() {
        return String::new();
    }
    let terms = vocabulary
        .iter()
        .map(|entry| match entry.sounds_like.as_slice() {
            [] => format!("- {}", entry.term),
            spellings => format!("- {} → {}", spellings.join(", "), entry.term),
        })
        .collect::<Vec<_>>()
        .join("\n");
    format!(
        "Vocabulary: the speaker's names and terms, spelled exactly as they must be written. \
         Where the transcript has a form on the left of \"→\" and the speaker means the term, \
         write the term on the right instead:\n{terms}\n{VOCABULARY_LIMIT}\n\n"
    )
}

/// What closes the vocabulary's lines: a small model told to spell a term
/// also wrote it for words that only resemble it and swallowed the word
/// beside it ("barn owl" as NightOwl). `vocabulary_guard` undoes what still
/// gets through.
pub(super) const VOCABULARY_LIMIT: &str = "Write a vocabulary term only where the transcript has that term \
     or one of its forms listed above, never in place of other words, and keep the words \
     around it.";
