//! Word times in a meeting's transcript: an entry keeps when each of its
//! words starts once the model timed them, so Listen to the recording can
//! light the word playing (Labs › Listen to the recording). Turns keep them
//! through `turn::coalesce_with_options`.

use super::entry::WordTiming;

/// When each of a line's words starts, from the model's timed pieces: one
/// start per word between spaces (a piece the model spaced inside counts
/// once per word). A line whose pieces were joined without spaces (CJK)
/// counts fewer words than this, and `turn::word_starts` then rejects it.
pub(super) fn word_times<'a>(pieces: impl IntoIterator<Item = &'a WordTiming>) -> Vec<u64> {
    pieces
        .into_iter()
        .flat_map(|piece| {
            std::iter::repeat_n(piece.start_ms, piece.text.split_whitespace().count())
        })
        .collect()
}
