//! VibeHex: speech recognition in the cloud with OpenAI's gpt-transcribe,
//! chosen in the picker's Cloud section beside the local models.
//!
//! It runs wherever the chosen speech model runs: dictation (through the
//! engine's warm transcriber), Files and meetings (their own transcriber,
//! chunk by chunk), and the local API. A clip goes up as a 16-bit WAV, cut
//! at quiet points into requests of at most ten minutes, under the 25 MB
//! OpenAI takes in one. With it go the vocabulary terms the run hears
//! (Vocabulary's own rule, with the window's names in a dictation while
//! Enhanced screen vocabulary reads them), the recognition prompt while it
//! is on, and the dictation language unless it is Auto ([`request`]). The
//! text arrives once the whole clip is sent: there is no live text.
//!
//! The API key is AI cleanup's OpenAI key, kept in the OS credential store
//! (`dictation::cleanup_server::keys`), never in settings.json or a log.
//! When a request fails, the clip is transcribed by a downloaded local model
//! instead ([`or_local`]) and the dictation says why. Only macOS's
//! transcriber runs it; elsewhere its code is built and tested only.

#![cfg_attr(not(target_os = "macos"), allow(dead_code))]

pub(crate) mod request;
#[cfg(target_os = "macos")]
mod transcriber;

use std::sync::RwLock;
use std::time::Duration;

use color_eyre::eyre::{Result, eyre};

pub(crate) use request::Hints;
#[cfg(target_os = "macos")]
pub(crate) use transcriber::CloudTranscriber;

use crate::app_settings::CloudSpeechSettings;
use crate::dictation::cleanup_server::{self, Provider, keys};
use crate::transcription::models::{TranscriptionSelection, definition};

/// What OpenAI charges for a minute of gpt-transcribe's audio.
pub(crate) const PRICE_PER_MINUTE: &str = "$0.0045";
/// The longest audio in one request: ten minutes of 16 kHz audio, 19.2 MB
/// as a 16-bit WAV, under the 25 MB OpenAI takes.
pub(crate) const MAX_REQUEST_SAMPLES: usize = 16_000 * 600;
/// How every failure of the cloud model starts, so a notice can tell it.
pub(crate) const FAILURE: &str = "OpenAI couldn't transcribe it";
/// The name a failure gives the service.
const SERVICE: &str = "OpenAI";

static SAVED: RwLock<Option<CloudSpeechSettings>> = RwLock::new(None);

/// Records the saved settings (`AppSettings::apply_runtime`).
pub fn set_saved(settings: &CloudSpeechSettings) {
    if let Ok(mut saved) = SAVED.write() {
        *saved = Some(settings.clone());
    }
}

fn saved() -> CloudSpeechSettings {
    SAVED
        .read()
        .ok()
        .and_then(|saved| saved.clone())
        .unwrap_or_default()
}

/// Whether the OpenAI key is saved: the cloud model is ready then.
pub(crate) fn key_saved() -> bool {
    keys::has(Provider::OpenAi)
}

/// What a run of `selection` on this thread sends besides its audio: the
/// prompt while it is on, the vocabulary terms the run hears, and the
/// language unless it is Auto.
pub(crate) fn hints(selection: &TranscriptionSelection) -> Hints {
    let settings = saved();
    let terms =
        crate::dictation::vocabulary::transcription_terms(request::MAX_KEYWORDS, usize::MAX);
    let model = definition(selection.model);
    Hints::new(
        settings.prompt_on.then_some(settings.prompt.as_str()),
        &terms,
        model.runtime_language_hint(&selection.language),
    )
}

/// How long one request may take: 20 seconds, and a quarter of its audio's
/// length for the upload and the answer, at most four minutes.
fn deadline(samples: usize) -> Duration {
    let audio = Duration::from_millis((samples / 16) as u64);
    (Duration::from_secs(20) + audio / 4).min(Duration::from_secs(240))
}

/// `samples` (16 kHz mono) transcribed by OpenAI at `base` with `key`.
pub(crate) fn transcribe(base: &str, key: &str, samples: &[f32], hints: &Hints) -> Result<String> {
    transcribe_pieces(samples, MAX_REQUEST_SAMPLES, |piece| {
        send(base, key, piece, hints)
    })
    .map_err(|error| eyre!("{}", plain(&without_key(&format!("{error:#}"), key))))
}

/// OpenAI's refusal for an account with no credits left said as what to do;
/// any other reason as it came.
fn plain(reason: &str) -> String {
    let out_of_credits = reason.contains("HTTP 429")
        && ["credits", "quota", "billing"]
            .iter()
            .any(|word| reason.to_ascii_lowercase().contains(word));
    if out_of_credits {
        crate::desktop::i18n::tr(
            "your OpenAI account has no credits left, add some at platform.openai.com/settings/organization/billing",
        )
        .to_owned()
    } else {
        reason.to_owned()
    }
}

/// `samples` cut at quiet points into pieces of at most `max` samples (the
/// cut every long GGUF clip gets), each piece's text from `send` in order,
/// joined. In a clip of several pieces, a piece the speech detector hears
/// no speech in is not sent. The first failure ends it.
pub(crate) fn transcribe_pieces(
    samples: &[f32],
    max: usize,
    mut send: impl FnMut(&[f32]) -> Result<String>,
) -> Result<String> {
    let ranges = crate::transcription::gguf_session::chunk_ranges(samples, max);
    let several = ranges.len() > 1;
    let mut texts = Vec::new();
    for range in ranges {
        let piece = &samples[range];
        if crate::transcription::gguf_session::job_cancel()
            .is_some_and(|cancel| cancel.is_cancelled())
        {
            return Err(eyre!("transcription was cancelled"));
        }
        if several && !crate::transcription::gguf_session::chunk_may_hold_speech(piece) {
            continue;
        }
        let text = send(piece)?;
        if !text.trim().is_empty() {
            texts.push(text.trim().to_owned());
        }
    }
    Ok(crate::transcription::cjk_spacing::tidy(
        &crate::transcription::cjk_spacing::join_pieces(texts.iter().map(String::as_str)),
    ))
}

fn send(base: &str, key: &str, piece: &[f32], hints: &Hints) -> Result<String> {
    let wav = wav(piece)?;
    let (content_type, body) = request::form(&wav, hints);
    let url = format!("{}/audio/transcriptions", base.trim_end_matches('/'));
    // What goes with the audio, as counts: never the words, the prompt or the key.
    tracing::info!(
        audio_ms = piece.len() / 16,
        keywords = hints.keywords.len(),
        prompt_chars = hints
            .prompt
            .as_ref()
            .map_or(0, |prompt| prompt.chars().count()),
        language = hints.language.as_deref().unwrap_or("auto"),
        "sending a clip to OpenAI {}",
        request::MODEL
    );
    let started = std::time::Instant::now();
    let answer = cleanup_server::post(
        &url,
        key,
        content_type,
        body,
        deadline(piece.len()),
        SERVICE,
    )?;
    tracing::info!(
        answer_ms = started.elapsed().as_millis() as u64,
        "OpenAI {} answered",
        request::MODEL
    );
    request::text(&answer)
}

/// `samples` as a 16 kHz mono 16-bit WAV, half the size of the float WAV
/// the app keeps, which OpenAI hears the same.
fn wav(samples: &[f32]) -> Result<Vec<u8>> {
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: 16_000,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut bytes = std::io::Cursor::new(Vec::with_capacity(44 + samples.len() * 2));
    let mut writer = hound::WavWriter::new(&mut bytes, spec)?;
    for sample in samples {
        writer.write_sample((sample.clamp(-1.0, 1.0) * f32::from(i16::MAX)) as i16)?;
    }
    writer.finalize()?;
    Ok(bytes.into_inner())
}

/// `message` with the key, and anything else shaped like a secret, cut
/// out: a refusal may quote the key it was sent.
fn without_key(message: &str, key: &str) -> String {
    let message = if key.trim().len() >= 8 {
        message.replace(key.trim(), crate::dictation::caret_prompt::secrets::REMOVED)
    } else {
        message.to_owned()
    };
    crate::dictation::caret_prompt::secrets::cut(&message).into_owned()
}

/// Why a clip fell back on a local model, and the model that transcribed it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct FellBack {
    /// The local model's name.
    pub model: String,
    /// Why the cloud failed, as its error said.
    pub reason: String,
}

impl FellBack {
    /// The notice beside the HUD for the dictation it stood in for.
    pub(crate) fn notice(&self) -> String {
        crate::desktop::i18n::tr_named(
            "OpenAI couldn't transcribe it, so {model} did: {reason}",
            &[("model", &self.model), ("reason", &self.reason)],
        )
    }

    /// History's speech model line for that dictation.
    pub(crate) fn history_label(&self) -> String {
        crate::desktop::i18n::tr_named(
            "{model}, in place of OpenAI: {reason}",
            &[("model", &self.model), ("reason", &self.reason)],
        )
    }
}

/// The cloud's result, or, when it failed, the local model's from `local`,
/// which is asked only then: `None` from it means no local model is
/// downloaded, and the clip fails with the cloud's reason.
pub(crate) fn or_local<T>(
    cloud: Result<T>,
    local: impl FnOnce() -> Option<Result<(T, String)>>,
) -> Result<(T, Option<FellBack>)> {
    let error = match cloud {
        Ok(result) => return Ok((result, None)),
        Err(error) => error,
    };
    let reason = format!("{error:#}");
    tracing::warn!(%reason, "the cloud speech model failed; trying a local one");
    match local() {
        Some(Ok((result, model))) => Ok((result, Some(FellBack { model, reason }))),
        Some(Err(local)) => Err(eyre!(
            "{FAILURE} ({reason}), and the local model failed too: {local:#}"
        )),
        None => Err(eyre!(
            "{FAILURE} ({reason}), and no speech model is downloaded to use instead"
        )),
    }
}

/// The key for a request, or why there is none.
fn key() -> Result<String> {
    keys::get(Provider::OpenAi).ok_or_else(|| eyre!("add your OpenAI API key"))
}

#[cfg(test)]
mod tests;
