//! Labs › Files: an audio file's 16 kHz WAV transcribed in meeting chunks.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use color_eyre::eyre::{Result, eyre};

use super::super::echo::EchoEnvelope;
use super::super::{MeetingSource, TranscriptEntry};
use super::finalize::{FinalChunk, transcribe_file_at};
use super::{Chunk, ChunkModel, ChunkSizes, TrackTranscript, samples_ms};
use crate::transcription::models::TranscriptionSelection;

/// A file's lines, and the pieces the model failed on. One failed piece
/// never loses the rest of a long file, so its caller says what is missing.
#[derive(Debug, Default)]
pub(crate) struct Transcribed {
    pub(crate) entries: Vec<TranscriptEntry>,
    /// The failed pieces' places in the file, neighbours joined.
    missing_ms: Vec<(u64, u64)>,
    /// Why the first of them failed.
    reason: Option<String>,
}

impl Transcribed {
    /// What to tell the person when parts of the file are missing from its
    /// text; `None` when every piece was transcribed.
    pub(crate) fn missing(&self) -> Option<String> {
        let reason = self.reason.as_ref()?;
        let clock = |ms: u64| {
            let seconds = ms / 1_000;
            let (hours, minutes, seconds) = (seconds / 3_600, seconds / 60 % 60, seconds % 60);
            if hours > 0 {
                format!("{hours}:{minutes:02}:{seconds:02}")
            } else {
                format!("{minutes}:{seconds:02}")
            }
        };
        let parts = self
            .missing_ms
            .iter()
            .map(|&(start, end)| format!("{}–{}", clock(start), clock(end)))
            .collect::<Vec<_>>()
            .join(", ");
        Some(crate::desktop::i18n::tr_named(
            "These parts couldn't be transcribed and are missing from the text: {parts}. {reason}",
            &[("parts", &parts), ("reason", reason)],
        ))
    }

    fn miss(&mut self, chunk: &Chunk, error: &color_eyre::Report) {
        let start = samples_ms(chunk.start + chunk.overlap);
        let end = samples_ms(chunk.start + chunk.samples.len());
        match self.missing_ms.last_mut() {
            Some(last) if last.1 >= start => last.1 = end,
            _ => self.missing_ms.push((start, end)),
        }
        self.reason.get_or_insert_with(|| format!("{error:#}"));
    }
}

/// Labs › Files: transcribes the 16 kHz mono WAV at `path` as one track in
/// meeting chunks, yielding to dictation like a meeting. `selection` is a
/// model of its own; `None` shares dictation's. `progress` hears how many
/// milliseconds are done; `cancelled` ends it between chunks. Fails when the
/// model could not run or every piece with speech failed.
pub(crate) fn transcribe_wav(
    path: &Path,
    selection: Option<TranscriptionSelection>,
    vocabulary: bool,
    cancelled: &AtomicBool,
    progress: &mut dyn FnMut(u64),
) -> Result<Transcribed> {
    let fixed = selection.is_some();
    let selection = selection.unwrap_or_else(|| crate::app_settings::transcription_selection().1);
    // The cloud model's pieces of about 30 s, as a meeting's.
    let sizes = ChunkSizes::for_selection(&selection);
    let mut model = ChunkModel {
        fixed,
        vocabulary,
        ..ChunkModel::new(selection)
    };
    transcribe_wav_with(path, sizes, cancelled, progress, |chunk| {
        model.transcribe_blocking_chunk(chunk)
    })
}

fn transcribe_wav_with(
    path: &Path,
    sizes: ChunkSizes,
    cancelled: &AtomicBool,
    progress: &mut dyn FnMut(u64),
    mut transcribe: impl FnMut(&Chunk) -> FinalChunk,
) -> Result<Transcribed> {
    let mut done = Transcribed::default();
    let track = transcribe_file_at(
        |chunk| {
            if cancelled.load(Ordering::Acquire) {
                return FinalChunk::Fatal(eyre!("cancelled"));
            }
            let result = transcribe(chunk);
            if let FinalChunk::Failed(error) = &result {
                done.miss(chunk, error);
            }
            progress(samples_ms(chunk.start + chunk.samples.len()));
            result
        },
        path,
        TrackTranscript::new(MeetingSource::System, 0),
        0,
        sizes,
        &mut EchoEnvelope::default(),
    )?;
    if track.succeeded_speech == 0
        && let Some(error) = track.first_error
    {
        return Err(error);
    }
    done.entries = track.transcript.entries;
    Ok(done)
}

#[cfg(test)]
mod tests {
    use super::super::{RATE, SpokenTranscript};
    use super::*;
    use crate::transcription::transcript::Transcript;

    /// 45 s of unbroken speech, so a local model's chunks end at 14, 28, and
    /// 42 s, saved with whole-number samples as a decoder may.
    fn wav(name: &str) -> std::path::PathBuf {
        let path =
            std::env::temp_dir().join(format!("hex-files-{name}-{}.wav", std::process::id()));
        let spec = hound::WavSpec {
            channels: 1,
            sample_rate: RATE as u32,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let mut writer = hound::WavWriter::create(&path, spec).unwrap();
        for sample in crate::transcription::pause_segmenter::tests::utterance(&[(45_000, 0)], -70.0)
        {
            writer
                .write_sample((sample * f32::from(i16::MAX)) as i16)
                .unwrap();
        }
        writer.finalize().unwrap();
        path
    }

    fn said(text: &str) -> FinalChunk {
        FinalChunk::Done(SpokenTranscript::from(Transcript {
            text: text.into(),
            ..Transcript::default()
        }))
    }

    #[test]
    fn a_failed_piece_is_skipped_and_named() {
        let path = wav("skipped");
        let mut calls = 0;
        let done = transcribe_wav_with(
            &path,
            ChunkSizes::LOCAL,
            &AtomicBool::new(false),
            &mut |_| {},
            |_| {
                calls += 1;
                if calls == 2 {
                    FinalChunk::Failed(eyre!("no memory"))
                } else {
                    said(&format!("Piece {calls}."))
                }
            },
        )
        .unwrap();
        let texts: Vec<&str> = done.entries.iter().map(|e| e.text.as_str()).collect();
        assert_eq!(texts.first(), Some(&"Piece 1."));
        assert!(!texts.contains(&"Piece 2."), "{texts:?}");
        assert!(texts.len() >= 2, "{texts:?}");
        assert_eq!(done.missing_ms, [(14_000, 28_000)]);
        let said = done.missing().unwrap();
        assert!(
            said.contains("0:14–0:28") && said.contains("no memory"),
            "{said}"
        );
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn a_file_with_no_piece_transcribed_or_cancelled_fails() {
        let path = wav("failed");
        let run = |cancelled: bool| {
            transcribe_wav_with(
                &path,
                ChunkSizes::LOCAL,
                &AtomicBool::new(cancelled),
                &mut |_| {},
                |_| FinalChunk::Failed(eyre!("no memory")),
            )
        };
        assert_eq!(run(false).unwrap_err().to_string(), "no memory");
        assert_eq!(run(true).unwrap_err().to_string(), "cancelled");
        let _ = std::fs::remove_file(path);
    }
}
