//! A 16 kHz track cut into chunks that end at pauses when possible, for a
//! meeting's rolling and final transcripts and for Labs › Files. How long
//! the chunks run depends on the speech model ([`ChunkSizes`]).

use std::collections::VecDeque;

use super::super::MeetingSource;
use super::super::chunk_level;
use super::{FRAME, RATE};
use crate::transcription::models::{ModelRuntime, TranscriptionSelection, definition};
use crate::transcription::pause_segmenter::PauseSegmenter;

const MIN_TAIL: usize = RATE * 3 / 10;

/// How a track is cut: pause cuts closer than `min` to the chunk start are
/// ignored, the first pause after `target` ends a chunk, and without a pause
/// a chunk is cut at `max` and the next one overlaps it by `overlap`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::meeting) struct ChunkSizes {
    min: usize,
    target: usize,
    max: usize,
    overlap: usize,
}

impl ChunkSizes {
    /// A local model's: short chunks keep the in-call transcript a few
    /// seconds behind the call.
    pub(in crate::meeting) const LOCAL: Self = Self {
        min: RATE * 3,
        target: RATE * 6,
        max: RATE * 10,
        overlap: RATE * 2,
    };

    /// VibeHex: the cloud speech model's (`transcription::cloud`), the
    /// owner's decision of 2026-12-01. OpenAI bills every second it hears,
    /// and the local models' 2 s overlaps on 3-10 s chunks are heard twice
    /// (about a quarter more), so a piece runs about 30 s to a pause (20 to
    /// 40 s), overlapping the next by 1 s only when 40 s passed with no
    /// pause. The in-call transcript then updates about every 30 s.
    pub(in crate::meeting) const CLOUD: Self = Self {
        min: RATE * 20,
        target: RATE * 30,
        max: RATE * 40,
        overlap: RATE,
    };

    /// The sizes for chunks `selection` transcribes: the cloud model's
    /// pieces, else a local model's chunks.
    pub(in crate::meeting) fn for_selection(selection: &TranscriptionSelection) -> Self {
        match definition(selection.model).runtime {
            ModelRuntime::Cloud => Self::CLOUD,
            _ => Self::LOCAL,
        }
    }
}

#[derive(Debug)]
pub(in crate::meeting) struct Chunk {
    /// 16 kHz offset of `samples[0]` within the track.
    pub(in crate::meeting) start: usize,
    /// Leading samples shared with the previous chunk.
    pub(in crate::meeting) overlap: usize,
    /// Trailing samples the next chunk transcribes again.
    pub(in crate::meeting) tail: usize,
    pub(in crate::meeting) samples: Vec<f32>,
}

impl Chunk {
    pub(in crate::meeting) fn is_silent(&self) -> bool {
        chunk_level::silent(&self.samples)
    }
}

/// Splits a 16 kHz track into chunks that end at pauses when possible.
pub(in crate::meeting) struct Chunker {
    buffer: Vec<f32>,
    buffer_start: usize,
    chunk_start: usize,
    overlap: usize,
    segmenter: PauseSegmenter,
    pauses: VecDeque<usize>,
    /// The track this chunker splits: only the microphone's chunks are
    /// raised, and only while its own recent level says it is quiet.
    source: MeetingSource,
    /// The microphone's recent loudness on its captured audio, which decides
    /// that raise; a system chunker never hears it.
    level: chunk_level::TrackLevel,
    sizes: ChunkSizes,
}

impl Chunker {
    /// Splits `source`'s track in a local model's chunks.
    #[cfg(test)]
    pub(in crate::meeting) fn new(source: MeetingSource) -> Self {
        Self::sized(source, ChunkSizes::LOCAL)
    }

    /// Splits `source`'s track in chunks of `sizes`. Only microphone chunks
    /// are raised, and only while the track's own recent level says it is
    /// quiet; the system track is transcribed as it plays.
    pub(in crate::meeting) fn sized(source: MeetingSource, sizes: ChunkSizes) -> Self {
        Self {
            buffer: Vec::new(),
            buffer_start: 0,
            chunk_start: 0,
            overlap: 0,
            segmenter: PauseSegmenter::default(),
            pauses: VecDeque::new(),
            source,
            level: chunk_level::TrackLevel::default(),
            sizes,
        }
    }

    /// Whether this track's chunks can be raised at all.
    fn raises(&self) -> bool {
        self.source == MeetingSource::Microphone
    }

    pub(in crate::meeting) fn push(&mut self, samples: &[f32]) -> Vec<Chunk> {
        for frame in samples.chunks(FRAME) {
            if let Some(cut) = self.segmenter.push(frame) {
                self.pauses.push_back(cut);
            }
            if self.raises() {
                self.level.hear(frame);
            }
        }
        self.buffer.extend_from_slice(samples);
        std::iter::from_fn(|| self.next_chunk()).collect()
    }

    /// Queues the rest of the audio as one last chunk and closes the track.
    /// A later push, after a gap, starts a fresh chunker at zero — the pause
    /// segmenter reports cuts from the first sample it ever heard, so it must
    /// not carry over — while the level window keeps what it heard.
    pub(in crate::meeting) fn finish(&mut self) -> Option<Chunk> {
        let chunk = self.rest(MIN_TAIL);
        let level = std::mem::take(&mut self.level);
        let (source, sizes) = (self.source, self.sizes);
        *self = Self {
            level,
            ..Self::sized(source, sizes)
        };
        chunk
    }

    /// The audio not yet in a chunk, as one last chunk, when at least
    /// `min_tail` samples follow the previous chunk; leaves the chunker as
    /// it was.
    fn rest(&self, min_tail: usize) -> Option<Chunk> {
        (self.end() >= self.chunk_start + min_tail.max(1))
            .then(|| self.chunk(self.chunk_start - self.overlap, self.end(), 0))
    }

    fn end(&self) -> usize {
        self.buffer_start + self.buffer.len()
    }

    /// The track's audio from `begin` to `cut`, raised while the track's own
    /// recent level says its microphone is quiet. A chunk the silence gate
    /// will skip is left as captured: raising silence would hand the model
    /// audio to invent words for.
    fn chunk(&self, begin: usize, cut: usize, tail: usize) -> Chunk {
        let mut samples = self.buffer[begin - self.buffer_start..cut - self.buffer_start].to_vec();
        if self.raises() && !chunk_level::silent(&samples) {
            chunk_level::raise(&mut samples, self.level.gain());
        }
        Chunk {
            start: begin,
            overlap: self.overlap,
            tail,
            samples,
        }
    }

    fn next_chunk(&mut self) -> Option<Chunk> {
        let ChunkSizes {
            min,
            target,
            max,
            overlap,
        } = self.sizes;
        let start = self.chunk_start;
        let end = self.end();
        self.pauses.retain(|&cut| cut >= start + min);
        let limit = start + max;
        let preferred = self
            .pauses
            .iter()
            .copied()
            .find(|&cut| cut >= start + target && cut <= limit.min(end));
        let (cut, next_overlap) = match preferred {
            Some(cut) => (cut, 0),
            None if end >= limit => self
                .pauses
                .iter()
                .copied()
                .rfind(|&cut| cut <= limit)
                .map_or((limit, overlap), |cut| (cut, 0)),
            None => return None,
        };
        let chunk = self.chunk(start - self.overlap, cut, next_overlap);
        let keep_from = cut - next_overlap;
        self.buffer.drain(..keep_from - self.buffer_start);
        self.buffer_start = keep_from;
        self.chunk_start = cut;
        self.overlap = next_overlap;
        Some(chunk)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transcription::models::TranscriptionModelId;

    /// `seconds` of a tone that stops for 0.8 s every `every` seconds: speech
    /// with a pause to cut at every `every` seconds.
    fn speech_with_pauses(seconds: usize, every: usize) -> Vec<f32> {
        (0..seconds * RATE)
            .map(|n| {
                let into = n % (every * RATE);
                if into >= every * RATE - RATE * 4 / 5 {
                    0.0
                } else {
                    (n as f32 * 0.05).sin() * 0.3
                }
            })
            .collect()
    }

    /// The chunks of `audio` cut with `sizes`, as (start, length) seconds.
    fn cut(audio: &[f32], sizes: ChunkSizes) -> Vec<(f32, f32, usize)> {
        let mut chunker = Chunker::sized(MeetingSource::System, sizes);
        let mut chunks: Vec<Chunk> = audio
            .chunks(RATE)
            .flat_map(|block| chunker.push(block))
            .collect();
        chunks.extend(chunker.finish());
        chunks
            .iter()
            .map(|chunk| {
                (
                    chunk.start as f32 / RATE as f32,
                    chunk.samples.len() as f32 / RATE as f32,
                    chunk.overlap,
                )
            })
            .collect()
    }

    #[test]
    fn the_cloud_model_gets_pieces_of_about_thirty_seconds_and_local_models_keep_their_chunks() {
        let selection = |model| TranscriptionSelection {
            model,
            language: "en".into(),
        };
        assert_eq!(
            ChunkSizes::for_selection(&selection(TranscriptionModelId::OpenAiTranscribe)),
            ChunkSizes::CLOUD
        );
        for model in [
            TranscriptionModelId::ParakeetV3,
            TranscriptionModelId::WhisperLargeV3Turbo,
            TranscriptionModelId::GigaAmV3,
        ] {
            assert_eq!(
                ChunkSizes::for_selection(&selection(model)),
                ChunkSizes::LOCAL
            );
        }
        // Two minutes of speech with a pause every 7 s.
        let audio = speech_with_pauses(120, 7);
        let cloud = cut(&audio, ChunkSizes::CLOUD);
        // Every piece but the last ends at a pause after about 30 s, with no
        // overlap to pay for twice.
        for &(_, length, overlap) in &cloud[..cloud.len() - 1] {
            assert!((28.0..=36.0).contains(&length), "{cloud:?}");
            assert_eq!(overlap, 0, "{cloud:?}");
        }
        assert!(cloud.len() <= 5, "{cloud:?}");
        // A local model keeps its 6-10 s chunks.
        let local = cut(&audio, ChunkSizes::LOCAL);
        assert!(local.len() >= 12, "{local:?}");
        for &(_, length, _) in &local[..local.len() - 1] {
            assert!((3.0..=10.0).contains(&length), "{local:?}");
        }
    }

    #[test]
    fn with_no_pause_the_cloud_piece_is_cut_at_forty_seconds_with_a_one_second_overlap() {
        let audio: Vec<f32> = (0..90 * RATE)
            .map(|n| (n as f32 * 0.05).sin() * 0.3)
            .collect();
        let cloud = cut(&audio, ChunkSizes::CLOUD);
        assert_eq!(cloud[0], (0.0, 40.0, 0), "{cloud:?}");
        assert_eq!(cloud[1], (39.0, 41.0, RATE), "{cloud:?}");
        let local = cut(&audio, ChunkSizes::LOCAL);
        assert_eq!(local[0], (0.0, 10.0, 0), "{local:?}");
        assert_eq!(local[1], (8.0, 12.0, 2 * RATE), "{local:?}");
    }
}
