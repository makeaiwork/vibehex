use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::mpsc;
use std::thread;

use super::*;

/// A one-request server on loopback: answers `status` and `body`, and
/// hands back the request it read.
fn serve_once(status: u16, body: &'static str) -> (String, mpsc::Receiver<Vec<u8>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/v1", listener.local_addr().unwrap());
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        let mut reader = BufReader::new(stream.try_clone().unwrap());
        let mut head = String::new();
        let mut length = 0;
        loop {
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            if let Some(value) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                length = value.trim().parse().unwrap();
            }
            head.push_str(&line);
            if line == "\r\n" {
                break;
            }
        }
        let mut payload = vec![0; length];
        reader.read_exact(&mut payload).unwrap();
        let mut request = head.into_bytes();
        request.extend_from_slice(&payload);
        let _ = sender.send(request);
        let mut stream = stream;
        write!(
            stream,
            "HTTP/1.1 {status} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )
        .unwrap();
    });
    (url, receiver)
}

/// Seconds of a steady tone: speech enough for any check.
fn tone(seconds: usize) -> Vec<f32> {
    (0..seconds * 16_000)
        .map(|n| (n as f32 * 0.05).sin() * 0.3)
        .collect()
}

#[test]
fn a_clip_is_one_request_with_the_audio_hints_and_key() {
    let (url, request) = serve_once(200, r#"{"text":" Claude Code is ready. "}"#);
    let hints = Hints::new(
        Some("Speech about Codex."),
        &["Claude Code".into()],
        Some("en"),
    );
    let text = transcribe(&url, "sk-test-key-0001", &tone(2), &hints).unwrap();
    assert_eq!(text, "Claude Code is ready.");
    let request = request.recv().unwrap();
    let head = String::from_utf8_lossy(&request);
    assert!(head.starts_with("POST /v1/audio/transcriptions "), "{head}");
    assert!(
        head.contains("authorization: Bearer sk-test-key-0001")
            || head.contains("Authorization: Bearer sk-test-key-0001")
    );
    assert!(head.contains("multipart/form-data; boundary=vibehex-"));
    assert!(head.contains("name=\"model\"\r\n\r\ngpt-transcribe\r\n"));
    assert!(head.contains("name=\"prompt\"\r\n\r\nSpeech about Codex.\r\n"));
    assert!(head.contains("name=\"keywords[]\"\r\n\r\nClaude Code\r\n"));
    assert!(head.contains("name=\"languages[]\"\r\n\r\nen\r\n"));
    // Two seconds of 16-bit audio, with its 44-byte header.
    assert!(request.len() > 2 * 16_000 * 2 + 44);
    assert!(request.windows(4).any(|window| window == b"RIFF"));
}

#[test]
fn a_refusal_names_why_and_never_repeats_the_key() {
    let (url, _request) = serve_once(
        401,
        r#"{"error":{"message":"Incorrect API key provided: sk-test-key-0002."}}"#,
    );
    let error = transcribe(&url, "sk-test-key-0002", &tone(1), &Hints::default())
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("OpenAI refused the API key (HTTP 401)"),
        "{error}"
    );
    assert!(!error.contains("sk-test-key-0002"), "{error}");
}

#[test]
fn an_unreachable_service_fails_quickly_with_its_host() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/v1", listener.local_addr().unwrap());
    drop(listener);
    let error = transcribe(&url, "sk-test-key-0003", &tone(1), &Hints::default())
        .unwrap_err()
        .to_string();
    assert!(error.contains("Couldn't reach 127.0.0.1"), "{error}");
}

#[test]
fn long_audio_goes_in_pieces_under_the_request_limit_and_in_order() {
    let max = 16_000 * 4;
    let clip = tone(10);
    let mut sizes = Vec::new();
    let text = transcribe_pieces(&clip, max, |piece| {
        sizes.push(piece.len());
        Ok(format!("piece{}", sizes.len()))
    })
    .unwrap();
    // Each cut lands at the quietest point of its window's end, so a
    // 10 s clip in 4 s windows makes three or four pieces, in order.
    assert!((3..=4).contains(&sizes.len()), "{sizes:?}");
    let expected: Vec<String> = (1..=sizes.len()).map(|n| format!("piece{n}")).collect();
    assert_eq!(text, expected.join(" "));
    assert!(sizes.iter().all(|&size| size <= max));
    assert_eq!(sizes.iter().sum::<usize>(), clip.len());
    // A short clip is one piece, sent whole.
    let mut sent = 0;
    transcribe_pieces(&tone(2), max, |piece| {
        sent += 1;
        assert_eq!(piece.len(), 32_000);
        Ok(String::new())
    })
    .unwrap();
    assert_eq!(sent, 1);
}

#[test]
fn a_failed_piece_ends_the_clip() {
    let mut sent = 0;
    let error = transcribe_pieces(&tone(10), 16_000 * 4, |_| {
        sent += 1;
        if sent == 2 {
            Err(eyre!("OpenAI answered HTTP 500"))
        } else {
            Ok("piece".into())
        }
    })
    .unwrap_err();
    assert_eq!(sent, 2);
    assert!(error.to_string().contains("HTTP 500"));
}

#[test]
fn the_longest_request_stays_under_openais_25_mb() {
    let wav = wav(&vec![0.25; MAX_REQUEST_SAMPLES]).unwrap();
    assert!(wav.len() < 25 * 1024 * 1024, "{}", wav.len());
    let read = hound::WavReader::new(std::io::Cursor::new(&wav)).unwrap();
    assert_eq!(read.spec().sample_rate, 16_000);
    assert_eq!(read.spec().bits_per_sample, 16);
    assert_eq!(read.duration() as usize, MAX_REQUEST_SAMPLES);
}

#[test]
fn a_request_waits_longer_for_more_audio_within_bounds() {
    assert_eq!(deadline(16_000), Duration::from_millis(20_250));
    assert!(deadline(MAX_REQUEST_SAMPLES) <= Duration::from_secs(240));
    assert!(deadline(MAX_REQUEST_SAMPLES) > deadline(16_000 * 60));
}

#[test]
fn a_failure_falls_back_on_a_local_model_and_says_why() {
    let (text, fell_back) = or_local(Err(eyre!("Couldn't reach api.openai.com")), || {
        Some(Ok(("from Parakeet".to_owned(), "Parakeet v3".to_owned())))
    })
    .unwrap();
    assert_eq!(text, "from Parakeet");
    assert_eq!(
        fell_back,
        Some(FellBack {
            model: "Parakeet v3".into(),
            reason: "Couldn't reach api.openai.com".into(),
        })
    );
}

#[test]
fn a_success_never_asks_the_local_model() {
    let (text, fell_back) = or_local(Ok("from OpenAI".to_owned()), || -> Option<Result<_>> {
        panic!("the local model is asked only after a failure")
    })
    .unwrap();
    assert_eq!((text.as_str(), fell_back), ("from OpenAI", None));
}

#[test]
fn without_a_local_model_the_clip_fails_with_the_reason() {
    let error = or_local::<String>(Err(eyre!("add your OpenAI API key")), || None)
        .unwrap_err()
        .to_string();
    assert!(error.starts_with(FAILURE), "{error}");
    assert!(error.contains("add your OpenAI API key"), "{error}");
    assert!(error.contains("no speech model is downloaded"), "{error}");
    let failed = or_local::<String>(Err(eyre!("timed out")), || {
        Some(Err(eyre!("Parakeet v3 is not installed")))
    })
    .unwrap_err()
    .to_string();
    assert!(
        failed.contains("timed out") && failed.contains("not installed"),
        "{failed}"
    );
}

#[test]
fn the_key_and_secrets_are_cut_from_a_message() {
    let key = "sk-test-0123456789";
    let message = format!("refused {key} and Bearer abcdefghijklmnop0123456789");
    let cut = without_key(&message, key);
    assert!(!cut.contains(key), "{cut}");
    assert!(!cut.contains("abcdefghijklmnop0123456789"), "{cut}");
}

#[test]
fn the_cloud_model_is_ready_only_with_a_key_and_reads_the_vocabulary() {
    let model = definition(crate::transcription::models::TranscriptionModelId::OpenAiTranscribe);
    assert!(matches!(
        model.runtime,
        crate::transcription::models::ModelRuntime::Cloud
    ));
    assert!(model.uses_vocabulary());
    assert!(!model.streams);
    assert_eq!(model.download_bytes(), None);
    assert!(model.supports_language("ru") && model.supports_language("auto"));
    // Tests have an empty support folder and no Keychain: no key.
    assert!(!crate::transcription::models::is_installed(&model, "en"));
    // Never among the local models the picker and the first run list.
    assert!(
        crate::transcription::models::picker_models("en")
            .iter()
            .all(|(listed, _)| listed.id != model.id)
    );
}

#[test]
fn an_account_with_no_credits_is_told_where_to_add_them() {
    let refused = "OpenAI answered HTTP 429: You have no credits remaining. Add credits to continue using the API.";
    let said = super::plain(refused);
    assert!(said.contains("no credits left"), "{said}");
    assert!(said.contains("platform.openai.com/settings/organization/billing"));
    // A rate limit or any other refusal stays as OpenAI said it.
    let busy = "OpenAI answered HTTP 429: Rate limit reached for requests";
    assert_eq!(super::plain(busy), busy);
    let key = "OpenAI refused the API key (HTTP 401)";
    assert_eq!(super::plain(key), key);
}
