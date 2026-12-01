//! VibeHex: one gpt-transcribe request, as OpenAI's API reference and
//! speech-to-text guide describe `POST /v1/audio/transcriptions` (read
//! 2026-12-01): a multipart form with `file`, `model`, an optional
//! `prompt` (context about the recording), `keywords[]` (literal terms
//! expected, each one line without `<` or `>`), and `languages[]`
//! (gpt-transcribe's list of ISO 639-1 codes, in place of the older
//! models' single `language`). The answer is `{"text": …}`. Every field
//! name lives here, so a change on OpenAI's side is corrected in one place.

use color_eyre::eyre::{Result, eyre};
use serde::Deserialize;

use crate::dictation::vocabulary::VocabularyEntry;

/// The model every request names.
pub(crate) const MODEL: &str = "gpt-transcribe";
/// The most keywords one request carries: the vocabulary's 128 terms and
/// the names a window gives.
pub(crate) const MAX_KEYWORDS: usize = 160;
/// The most characters the keywords add up to.
const MAX_KEYWORD_CHARS: usize = 4_000;
/// The most characters of the recognition prompt sent.
pub(crate) const MAX_PROMPT_CHARS: usize = 600;

/// What goes with the audio besides the audio.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct Hints {
    /// The recognition prompt, secrets cut out; `None` when it is off or
    /// empty.
    pub prompt: Option<String>,
    /// Vocabulary terms and names read from the window, in order.
    pub keywords: Vec<String>,
    /// The dictation language when one is chosen and OpenAI takes its code.
    pub language: Option<String>,
}

impl Hints {
    /// The hints from what the person set and what the run hears: the
    /// prompt when on, `terms` as keywords, and `language` when it is a code
    /// OpenAI takes. Nothing shaped like a key or a token is kept.
    pub(crate) fn new(prompt: Option<&str>, terms: &[String], language: Option<&str>) -> Self {
        let prompt = prompt
            .map(|prompt| crate::dictation::caret_prompt::secrets::cut(prompt.trim()).into_owned())
            .filter(|prompt| !prompt.is_empty())
            .map(|prompt| match prompt.char_indices().nth(MAX_PROMPT_CHARS) {
                Some((cut, _)) => prompt[..cut].to_owned(),
                None => prompt,
            });
        Self {
            prompt,
            keywords: keywords(terms),
            language: language.and_then(language_code),
        }
    }
}

/// `terms` as keywords OpenAI accepts: trimmed, one line, no `<` or `>`,
/// nothing shaped like a secret, each once, within [`MAX_KEYWORDS`] and
/// [`MAX_KEYWORD_CHARS`].
pub(crate) fn keywords(terms: &[String]) -> Vec<String> {
    let mut kept: Vec<String> = Vec::new();
    let mut chars = 0;
    for term in terms {
        let term = term.trim();
        if term.is_empty()
            || term.contains(['<', '>', '\r', '\n'])
            || crate::dictation::caret_prompt::secrets::cut(term) != term
            || kept.iter().any(|seen| seen.eq_ignore_ascii_case(term))
        {
            continue;
        }
        chars += term.chars().count();
        if kept.len() == MAX_KEYWORDS || chars > MAX_KEYWORD_CHARS {
            break;
        }
        kept.push(term.to_owned());
    }
    kept
}

/// How many of `entries` a request would carry as keywords.
pub(crate) fn keywords_read(entries: &[VocabularyEntry]) -> usize {
    let terms: Vec<String> = entries.iter().map(|entry| entry.term.clone()).collect();
    keywords(&terms).len()
}

/// `language` as OpenAI's language code: a two-letter ISO 639-1 code, or a
/// regional Chinese one. Others (Hex's `fil`, `haw`) are left out, since
/// OpenAI refuses the whole request for a code it doesn't take.
fn language_code(language: &str) -> Option<String> {
    let language = language.trim().to_ascii_lowercase();
    let two_letters = language.len() == 2 && language.bytes().all(|byte| byte.is_ascii_lowercase());
    (two_letters || matches!(language.as_str(), "zh-cn" | "zh-tw" | "zh-hk")).then_some(language)
}

/// The multipart form for `wav` and `hints`, and its content type.
pub(crate) fn form(wav: &[u8], hints: &Hints) -> (String, Vec<u8>) {
    let boundary = boundary(wav);
    let mut body = Vec::with_capacity(wav.len() + 1_024);
    let mut field = |name: &str, value: &str| {
        body.extend_from_slice(
            format!(
                "--{boundary}\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n{value}\r\n"
            )
            .as_bytes(),
        );
    };
    field("model", MODEL);
    field("response_format", "json");
    if let Some(prompt) = &hints.prompt {
        field("prompt", prompt);
    }
    for keyword in &hints.keywords {
        field("keywords[]", keyword);
    }
    if let Some(language) = &hints.language {
        field("languages[]", language);
    }
    body.extend_from_slice(
        format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"audio.wav\"\r\nContent-Type: audio/wav\r\n\r\n"
        )
        .as_bytes(),
    );
    body.extend_from_slice(wav);
    body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    (format!("multipart/form-data; boundary={boundary}"), body)
}

/// A boundary that appears nowhere in the audio.
fn boundary(wav: &[u8]) -> String {
    let mut seed = wav.len() as u64 ^ 0x5649_4245_4845_5821;
    loop {
        let boundary = format!("vibehex-{seed:016x}");
        if !wav
            .windows(boundary.len())
            .any(|window| window == boundary.as_bytes())
        {
            return boundary;
        }
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
    }
}

#[derive(Deserialize)]
struct Answer {
    text: String,
}

/// The transcript in OpenAI's answer.
pub(crate) fn text(body: &[u8]) -> Result<String> {
    let answer: Answer = serde_json::from_slice(body)
        .map_err(|error| eyre!("OpenAI sent an answer VibeHex can't read: {error}"))?;
    Ok(answer.text.trim().to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn terms(list: &[&str]) -> Vec<String> {
        list.iter().map(|term| (*term).to_owned()).collect()
    }

    fn fields(hints: &Hints) -> String {
        let (content_type, body) = form(b"RIFF....WAVEdata", hints);
        assert!(content_type.starts_with("multipart/form-data; boundary=vibehex-"));
        String::from_utf8_lossy(&body).into_owned()
    }

    #[test]
    fn a_request_names_the_model_and_carries_the_audio_as_a_wav_file() {
        let body = fields(&Hints::default());
        assert!(
            body.contains("name=\"model\"\r\n\r\ngpt-transcribe\r\n"),
            "{body}"
        );
        assert!(body.contains("name=\"response_format\"\r\n\r\njson\r\n"));
        assert!(body.contains(
            "name=\"file\"; filename=\"audio.wav\"\r\nContent-Type: audio/wav\r\n\r\nRIFF....WAVEdata\r\n"
        ));
        // No hints, no fields for them, and never the old single `language`.
        for absent in ["prompt", "keywords[]", "languages[]", "\"language\""] {
            assert!(!body.contains(&format!("name=\"{absent}\"")), "{absent}");
        }
        assert!(body.trim_end().ends_with("--"));
    }

    #[test]
    fn keywords_go_one_field_each_and_the_language_as_a_list() {
        let hints = Hints::new(None, &terms(&["Claude Code", "MCP"]), Some("ru"));
        let body = fields(&hints);
        assert!(body.contains("name=\"keywords[]\"\r\n\r\nClaude Code\r\n"));
        assert!(body.contains("name=\"keywords[]\"\r\n\r\nMCP\r\n"));
        assert!(body.contains("name=\"languages[]\"\r\n\r\nru\r\n"));
        assert!(!body.contains("name=\"prompt\""));
    }

    #[test]
    fn the_prompt_goes_only_when_on_and_without_secrets() {
        let off = Hints::new(None, &[], None);
        assert_eq!(off.prompt, None);
        let empty = Hints::new(Some("   "), &[], None);
        assert_eq!(empty.prompt, None);
        let on = Hints::new(Some(" Speech about Codex. "), &[], None);
        assert_eq!(on.prompt.as_deref(), Some("Speech about Codex."));
        assert!(fields(&on).contains("name=\"prompt\"\r\n\r\nSpeech about Codex.\r\n"));
        let key = "sk-proj-4f9aZq81LmXw20vB7tKe3sYh6uPdNcRj";
        let secret = Hints::new(Some(&format!("Use {key} here")), &[], None);
        assert!(!secret.prompt.unwrap().contains(key));
        let long = "a".repeat(MAX_PROMPT_CHARS * 2);
        let cut = Hints::new(Some(&long), &[], None).prompt.unwrap();
        assert_eq!(cut.chars().count(), MAX_PROMPT_CHARS);
    }

    #[test]
    fn auto_and_codes_openai_does_not_take_send_no_language() {
        assert_eq!(Hints::new(None, &[], None).language, None);
        assert_eq!(Hints::new(None, &[], Some("fil")).language, None);
        assert_eq!(Hints::new(None, &[], Some("haw")).language, None);
        assert_eq!(
            Hints::new(None, &[], Some("EN")).language.as_deref(),
            Some("en")
        );
        assert_eq!(
            Hints::new(None, &[], Some("zh-tw")).language.as_deref(),
            Some("zh-tw")
        );
    }

    #[test]
    fn keywords_openai_would_refuse_or_that_look_secret_are_left_out() {
        let kept = keywords(&terms(&[
            " Claude Code ",
            "",
            "claude code",
            "<tag>",
            "two\nlines",
            "ghp_0123456789abcdefABCDEF0123456789abcd",
            "GitHub",
        ]));
        assert_eq!(kept, ["Claude Code", "GitHub"]);
    }

    #[test]
    fn keywords_stop_at_their_count_and_length() {
        let many: Vec<String> = (0..MAX_KEYWORDS + 20).map(|n| format!("term{n}")).collect();
        assert_eq!(keywords(&many).len(), MAX_KEYWORDS);
        let long: Vec<String> = (0..20).map(|n| format!("{n:0>300}")).collect();
        let kept = keywords(&long);
        assert!(kept.iter().map(String::len).sum::<usize>() <= MAX_KEYWORD_CHARS);
        assert_eq!(kept.len(), MAX_KEYWORD_CHARS / 300);
    }

    #[test]
    fn the_boundary_never_appears_in_the_audio() {
        // Audio that holds the boundary its own length would first pick.
        let length = 40_u64;
        let first = format!("vibehex-{:016x}", length ^ 0x5649_4245_4845_5821);
        let audio = format!("{first:x<40}");
        assert_eq!(audio.len() as u64, length);
        let chosen = boundary(audio.as_bytes());
        assert_ne!(chosen, first);
        assert!(!audio.contains(&chosen));
    }

    #[test]
    fn the_answer_is_its_text() {
        let body = br#"{"text":" Bonjour, pouvez-vous m'entendre ? ","languages":[{"code":"fr"}]}"#;
        assert_eq!(text(body).unwrap(), "Bonjour, pouvez-vous m'entendre ?");
        assert!(text(b"<html>").is_err());
    }
}
