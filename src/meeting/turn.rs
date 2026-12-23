use super::TranscriptEntry;

/// Adjacent entries on the same track from the same speaker within this
/// pause form one turn.
pub(crate) const TURN_GAP_MS: u64 = 3_000;

/// Adjacent same-speaker entries separated by less than this pause abut across
/// a mid-clause breath, soft valley, or hard-cut seam, so `pause_casing::join`
/// strips dangling clause-break periods and clip-initial mid-sentence capitals.
const SEAM_PAUSE_CASING_MS: u64 = 500;

/// Approximate per-turn prefix overhead (`[mm:ss · HH:MM:SS] Them: `) used
/// when budgeting rendered transcript pages by character count.
const TURN_PREFIX_CHARS: usize = 26;

/// Limits applied while coalescing adjacent same-speaker transcript entries.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct TurnOptions {
    /// Start a new turn rather than merging when adding an entry would exceed
    /// this many whitespace-delimited words.
    pub max_words: Option<usize>,
    /// Stop accepting further entries once at least one turn exists and adding
    /// the next entry would exceed this character budget.
    pub max_chars: Option<usize>,
}

/// Coalesced turns plus the index of the first entry excluded by
/// `TurnOptions::max_chars`, if any.
pub(crate) struct CoalescedTurns {
    pub turns: Vec<TranscriptEntry>,
    pub stopped_at: Option<usize>,
    /// VibeHex: the input entries each turn joins, by index.
    pub entries: Vec<std::ops::Range<usize>>,
    /// VibeHex: where each joined entry's words (trimmed) land in the turns
    /// joined by a line break, as the window shows them; one per entry taken.
    pub ranges: Vec<std::ops::Range<usize>>,
}

/// Coalesces adjacent same-speaker entries within `TURN_GAP_MS` (3 s) using
/// the canonical spacing/punctuation join rules.
pub fn coalesce_transcript(
    entries: impl IntoIterator<Item = TranscriptEntry>,
) -> Vec<TranscriptEntry> {
    coalesce_with_options(entries, TurnOptions::default()).turns
}

/// VibeHex: where each entry's words (trimmed) land in the transcript as the
/// window shows it: [`coalesce_transcript`]'s turns joined by a line break.
pub fn coalesced_ranges(entries: &[TranscriptEntry]) -> Vec<std::ops::Range<usize>> {
    coalesce_with_options(entries.iter().cloned(), TurnOptions::default()).ranges
}

/// VibeHex: `words` when it times each of `text`'s words, else none.
pub fn word_starts<'a>(text: &str, words: &'a [u64]) -> Option<&'a [u64]> {
    (!words.is_empty() && words.len() == text.split_whitespace().count()).then_some(words)
}

/// Coalesces adjacent same-speaker entries within `TURN_GAP_MS` (3 s),
/// optionally bounding words per turn or total rendered characters. A turn
/// keeps its word times while every entry it joins has them (VibeHex).
pub(crate) fn coalesce_with_options(
    entries: impl IntoIterator<Item = TranscriptEntry>,
    options: TurnOptions,
) -> CoalescedTurns {
    let mut turns: Vec<TranscriptEntry> = Vec::new();
    let mut joined: Vec<std::ops::Range<usize>> = Vec::new();
    let mut ranges = Vec::new();
    // Where the last turn starts in the turns joined by line breaks.
    let mut base = 0;
    let mut current_words: usize = 0;
    let mut used_chars: usize = 0;
    let mut stopped_at = None;

    for (index, mut entry) in entries.into_iter().enumerate() {
        let trimmed = entry.text.trim();
        let entry_words = trimmed.split_whitespace().count();
        let cost = trimmed.len() + 1;
        if let Some(max_chars) = options.max_chars
            && !turns.is_empty()
            && used_chars + cost > max_chars
        {
            stopped_at = Some(index);
            break;
        }
        let can_merge = turns.last().is_some_and(|turn| {
            turn.source == entry.source
                && turn.speaker == entry.speaker
                && entry.start_ms.saturating_sub(turn.end_ms) <= TURN_GAP_MS
                && options
                    .max_words
                    .is_none_or(|limit| current_words + entry_words <= limit)
        });
        if can_merge {
            let turn = turns.last_mut().expect("checked above");
            let gap_ms = entry.start_ms.saturating_sub(turn.end_ms);
            let recased;
            let addition = if gap_ms < SEAM_PAUSE_CASING_MS
                && !turn.text.is_empty()
                && !trimmed.is_empty()
                && !turn.text.trim_end().ends_with([')', ']', '}'])
            {
                recased =
                    crate::transcription::engine::pause_casing::join(&mut turn.text, trimmed, &[]);
                recased.as_str()
            } else {
                trimmed
            };
            // VibeHex: ranges are measured after the repair, which can take a
            // period off the lines before.
            let before = turn.text.len();
            shorten(&mut ranges, base + before);
            append_text(&mut turn.text, addition);
            let after = turn.text.len();
            ranges.push(base + after - (after - before).min(addition.len())..base + after);
            if !trimmed.is_empty() {
                join_words(turn, before, &entry);
            }
            turn.end_ms = turn.end_ms.max(entry.end_ms);
            current_words += entry_words;
            used_chars += cost;
            if let Some(last) = joined.last_mut() {
                last.end = index + 1;
            }
        } else {
            if let Some(last) = turns.last() {
                base += last.text.len() + 1;
            }
            let timed = word_starts(trimmed, &entry.words).is_some();
            entry.text = trimmed.to_string();
            if !timed {
                entry.words.clear();
            }
            ranges.push(base..base + entry.text.len());
            turns.push(entry);
            joined.push(index..index + 1);
            current_words = entry_words;
            used_chars += cost + TURN_PREFIX_CHARS;
        }
    }

    CoalescedTurns {
        turns,
        stopped_at,
        entries: joined,
        ranges,
    }
}

/// VibeHex: `entry`'s word times onto `turn`, whose text was `before` bytes
/// long before `entry` joined it; cleared once either part is untimed. A
/// piece glued without a space (a comma) adds no word of its own.
fn join_words(turn: &mut TranscriptEntry, before: usize, entry: &TranscriptEntry) {
    let previous = &turn.text[..before];
    let timed = word_starts(previous, &turn.words).is_some()
        && word_starts(&entry.text, &entry.words).is_some();
    if !timed {
        turn.words.clear();
        return;
    }
    let glued = before > 0 && !turn.text[before..].starts_with(char::is_whitespace);
    turn.words
        .extend(entry.words.iter().skip(usize::from(glued)).copied());
    if word_starts(&turn.text, &turn.words).is_none() {
        turn.words.clear();
    }
}

/// VibeHex: cuts the last turn's ranges at `end`, where its text now stops.
fn shorten(ranges: &mut [std::ops::Range<usize>], end: usize) {
    for range in ranges.iter_mut().rev().take_while(|range| range.end > end) {
        range.start = range.start.min(end);
        range.end = end;
    }
}

fn append_text(target: &mut String, addition: &str) {
    let addition = addition.trim();
    if addition.is_empty() {
        return;
    }
    if target.is_empty() {
        target.push_str(addition);
        return;
    }
    let needs_space = target
        .chars()
        .next_back()
        .is_some_and(|ch| !ch.is_whitespace() && !is_opening_punctuation(ch))
        && addition
            .chars()
            .next()
            .is_some_and(|ch| !ch.is_whitespace() && !is_closing_punctuation(ch));
    if needs_space {
        target.push(' ');
    }
    target.push_str(addition);
}

fn is_opening_punctuation(ch: char) -> bool {
    matches!(ch, '(' | '[' | '{')
}

fn is_closing_punctuation(ch: char) -> bool {
    matches!(ch, ',' | '.' | '?' | '!' | ';' | ':' | ')' | ']' | '}')
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::meeting::MeetingSource;

    fn entry(source: MeetingSource, start_ms: u64, end_ms: u64, text: &str) -> TranscriptEntry {
        TranscriptEntry::new(source, start_ms, end_ms, text)
    }

    /// One track carries everyone remote, so a turn ends where the speaker
    /// changes: between two named people, and between a named person and
    /// speech nobody was named for.
    #[test]
    fn a_turn_splits_where_the_speaker_changes() {
        let mut speakers = crate::meeting::Speakers::default();
        let from = crate::meeting::NameSource::CallApp;
        let mut add = |name| {
            let name = crate::meeting::SpeakerName::parse(name).unwrap();
            Some(speakers.add(name, from))
        };
        let priya = add("Priya Nair");
        let marcus = add("Marcus Webb");
        let said = |speaker: &Option<crate::meeting::SpeakerId>, start_ms, text| TranscriptEntry {
            speaker: speaker.clone(),
            ..entry(MeetingSource::System, start_ms, start_ms + 900, text)
        };
        let turns = coalesce_transcript([
            said(&priya, 0, "Thursday works"),
            said(&priya, 1_000, "if the migration lands."),
            said(&None, 2_000, "Yeah."),
            said(&marcus, 3_000, "I can take it."),
            said(&priya, 4_000, "Thanks."),
        ]);
        let heard = turns
            .iter()
            .map(|turn| (turn.speaker.clone(), turn.text.as_str()))
            .collect::<Vec<_>>();
        assert_eq!(
            heard,
            [
                (priya.clone(), "Thursday works if the migration lands."),
                (None, "Yeah."),
                (marcus, "I can take it."),
                (priya, "Thanks."),
            ]
        );
    }

    #[test]
    fn coalesces_within_three_seconds_and_splits_after() {
        let turns = coalesce_transcript([
            entry(MeetingSource::Microphone, 0, 1_000, "First."),
            entry(MeetingSource::Microphone, 4_000, 5_000, "At boundary."),
            entry(MeetingSource::Microphone, 8_001, 9_000, "Past boundary."),
            entry(MeetingSource::System, 9_500, 10_000, "Other speaker."),
        ]);
        assert_eq!(turns.len(), 3);
        assert_eq!(turns[0].text, "First. At boundary.");
        assert_eq!(turns[0].start_ms, 0);
        assert_eq!(turns[0].end_ms, 5_000);
        assert_eq!(turns[1].text, "Past boundary.");
        assert_eq!(turns[2].text, "Other speaker.");
    }

    #[test]
    fn trims_whitespace_and_avoids_double_or_dangling_spaces() {
        let turns = coalesce_transcript([
            entry(MeetingSource::Microphone, 0, 500, "  First.  "),
            entry(MeetingSource::Microphone, 600, 1_000, "   "),
            entry(MeetingSource::Microphone, 1_100, 1_500, "\tSecond.\n"),
        ]);
        assert_eq!(turns.len(), 1);
        assert_eq!(turns[0].text, "First. Second.");
        assert_eq!(turns[0].end_ms, 1_500);

        let leading_empty = coalesce_transcript([
            entry(MeetingSource::System, 0, 400, "   "),
            entry(MeetingSource::System, 500, 1_000, "  Hello. "),
        ]);
        assert_eq!(leading_empty.len(), 1);
        assert_eq!(leading_empty[0].text, "Hello.");
    }

    #[test]
    fn joins_punctuation_without_spurious_spaces() {
        let turns = coalesce_transcript([
            entry(MeetingSource::System, 0, 500, "Hello"),
            entry(MeetingSource::System, 600, 1_000, ", world"),
            entry(MeetingSource::System, 1_100, 1_500, "!"),
            entry(MeetingSource::System, 1_600, 2_000, "("),
            entry(MeetingSource::System, 2_100, 2_500, "aside"),
            entry(MeetingSource::System, 2_600, 3_000, ")"),
            entry(MeetingSource::System, 3_100, 3_500, "Next sentence."),
        ]);
        assert_eq!(turns.len(), 1);
        assert_eq!(turns[0].text, "Hello, world! (aside) Next sentence.");
    }

    #[test]
    fn respects_max_words_cap_without_dropping_entries() {
        let result = coalesce_with_options(
            [
                entry(MeetingSource::Microphone, 0, 500, "one two three"),
                entry(MeetingSource::Microphone, 600, 1_000, "four five"),
                entry(MeetingSource::Microphone, 1_100, 1_500, "six seven"),
            ],
            TurnOptions {
                max_words: Some(5),
                max_chars: None,
            },
        );
        assert_eq!(result.stopped_at, None);
        assert_eq!(result.turns.len(), 2);
        assert_eq!(result.turns[0].text, "one two three four five");
        assert_eq!(result.turns[1].text, "six seven");
    }

    #[test]
    fn respects_max_chars_budget_and_reports_cursor_index() {
        let result = coalesce_with_options(
            [
                entry(MeetingSource::System, 0, 500, "First line here."),
                entry(MeetingSource::System, 600, 1_000, "Second line here."),
                entry(MeetingSource::System, 1_100, 1_500, "Third line overflows."),
            ],
            TurnOptions {
                max_words: None,
                max_chars: Some(65),
            },
        );
        assert_eq!(result.turns.len(), 1);
        assert_eq!(result.turns[0].text, "First line here. Second line here.");
        assert_eq!(result.stopped_at, Some(2));
    }

    /// VibeHex: a piece glued on without a space (a comma) adds no word of
    /// its own, so the turn's word times still match its words, and each
    /// entry's range lands on its words in the joined text.
    #[test]
    fn glued_punctuation_keeps_word_times_and_ranges() {
        let timed = |start_ms, text: &str, words: Vec<u64>| TranscriptEntry {
            words,
            ..entry(MeetingSource::System, start_ms, start_ms + 400, text)
        };
        let entries = [
            timed(0, "Hello", vec![0]),
            timed(500, ", world", vec![500, 600]),
            timed(1_500, "Again.", vec![1_500]),
        ];
        let turns = coalesce_transcript(entries.clone());
        assert_eq!(turns[0].text, "Hello, world Again.");
        assert_eq!(turns[0].words, vec![0, 600, 1_500]);
        let ranges = coalesced_ranges(&entries);
        let shown: Vec<&str> = ranges.into_iter().map(|at| &turns[0].text[at]).collect();
        assert_eq!(shown, ["Hello", ", world", "Again."]);
    }

    /// VibeHex: a period the seam repair takes away shortens its line's
    /// range, later ranges start where the words now are, and every word
    /// keeps its time.
    #[test]
    fn a_repaired_seam_keeps_word_times_and_ranges() {
        let timed = |start_ms, end_ms, text: &str, words: Vec<u64>| TranscriptEntry {
            words,
            ..entry(MeetingSource::System, start_ms, end_ms, text)
        };
        let entries = [
            timed(0, 1_000, "Finish it because.", vec![0, 300, 600]),
            timed(1_100, 2_000, "The client waits.", vec![1_100, 1_300, 1_600]),
            timed(9_000, 9_500, "Next turn.", vec![9_000, 9_200]),
        ];
        let turns = coalesce_transcript(entries.clone());
        assert_eq!(turns[0].text, "Finish it because the client waits.");
        assert_eq!(turns[0].words, [0, 300, 600, 1_100, 1_300, 1_600]);
        let text = format!("{}\n{}", turns[0].text, turns[1].text);
        let shown: Vec<&str> = coalesced_ranges(&entries)
            .into_iter()
            .map(|at| &text[at])
            .collect();
        assert_eq!(
            shown,
            ["Finish it because", "the client waits.", "Next turn."]
        );
    }

    #[test]
    fn repairs_dangling_periods_and_mid_sentence_capitals_across_tight_same_speaker_seams() {
        let mut speakers = crate::meeting::Speakers::default();
        let from = crate::meeting::NameSource::CallApp;
        let priya = Some(speakers.add(
            crate::meeting::SpeakerName::parse("Priya Nair").unwrap(),
            from,
        ));
        let marcus = Some(speakers.add(
            crate::meeting::SpeakerName::parse("Marcus Webb").unwrap(),
            from,
        ));
        let said = |speaker: &Option<crate::meeting::SpeakerId>, start_ms, end_ms, text: &str| {
            TranscriptEntry {
                speaker: speaker.clone(),
                ..entry(MeetingSource::System, start_ms, end_ms, text)
            }
        };

        // Tight (<500 ms) same-speaker seams drop fake trailing periods on
        // dangling words and lowercase clip-initial words mid-sentence, while
        // keeping proper nouns, acronyms, "I", real sentence breaks, >=500 ms
        // pauses, and speaker switches intact.
        let turns = coalesce_transcript([
            said(&priya, 0, 8_000, "We should finish the rollout because."),
            said(&priya, 8_200, 14_000, "The client needs"),
            said(
                &priya,
                14_000,
                18_500,
                "GitHub webhooks by Monday and I'm on call.",
            ),
            said(&priya, 18_700, 21_000, "So let's test staging."),
            said(&priya, 21_700, 24_000, "Also check logs"),
            said(&priya, 24_600, 26_500, "Before launch."),
            said(&marcus, 26_600, 28_500, "Sounds good."),
        ]);
        assert_eq!(turns.len(), 2);
        assert_eq!(
            turns[0].text,
            "We should finish the rollout because the client needs GitHub webhooks by Monday and I'm on call. So let's test staging. Also check logs Before launch."
        );
        assert_eq!(turns[1].text, "Sounds good.");
    }
}
