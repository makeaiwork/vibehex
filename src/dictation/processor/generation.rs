//! The wire side of one OpenCode generation: the request, its route fallback,
//! the startup retry, and the shared deadline. The parent module decides which
//! model, if any, a request names.

use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use color_eyre::eyre::{Result, WrapErr, eyre};
use serde::{Deserialize, Serialize};

use super::Model;
use crate::desktop::opencode_service::Service;

/// Newest one-shot generation route first; older OpenCode V2 builds only serve
/// the later names (`/api/experimental/generate` is a deprecated alias of the
/// first since OpenCode 2.4).
const GENERATE_ENDPOINTS: [&str; 3] = [
    "/api/experimental/generate/text",
    "/api/experimental/generate",
    "/api/generate",
];

#[derive(Serialize)]
pub(super) struct Request<'a> {
    pub(super) prompt: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) model: Option<&'a Model>,
}

#[derive(Deserialize)]
#[serde(untagged)]
pub(super) enum Response {
    Success { data: ResponseData },
    Error { message: String },
}

#[derive(Deserialize)]
pub(super) struct ResponseData {
    pub(super) text: String,
}

pub(super) fn remaining_generation_deadline(
    started: Instant,
    deadline: Duration,
) -> Result<Duration> {
    let remaining = deadline.saturating_sub(started.elapsed());
    if remaining.is_zero() {
        Err(eyre!(
            "OpenCode generation exceeded {} seconds",
            deadline.as_secs()
        ))
    } else {
        Ok(remaining)
    }
}

pub(super) fn generate_single_model(
    prompt: &str,
    model: Option<&Model>,
    started: Instant,
    deadline: Duration,
    cancelled: &AtomicBool,
    mut post: impl FnMut(&str, Duration, &AtomicBool) -> Result<Response>,
) -> Result<String> {
    let request = Request { prompt, model };
    let data = serde_json::to_string(&request)?;
    for attempt in 0..2 {
        let remaining = remaining_generation_deadline(started, deadline)?;
        match post(&data, remaining, cancelled)? {
            Response::Success { data } => return Ok(data.text),
            Response::Error { message } if attempt == 0 && retryable_generation_error(&message) => {
                tracing::warn!(%message, "OpenCode model unavailable during startup; retrying");
                wait_for_generation_retry(started, deadline, cancelled)?;
            }
            Response::Error { message } => {
                return Err(eyre!("OpenCode generation failed: {message}"));
            }
        }
    }
    unreachable!("generation loop returns on its second attempt")
}

/// Posts to the newest generation route and falls back to the older names only
/// when the server reports that route missing (a 404 that isn't OpenCode's
/// own error). Every attempt shares one deadline.
pub(super) fn post_generation(
    service: &Service,
    data: &str,
    deadline: Duration,
    cancelled: &AtomicBool,
) -> Result<Response> {
    let started = Instant::now();
    let mut response = None;
    for path in GENERATE_ENDPOINTS {
        let attempt = service.request(
            "POST",
            path,
            Some(data.as_bytes()),
            None,
            deadline.saturating_sub(started.elapsed()),
            cancelled,
        )?;
        let missing = route_missing(&attempt);
        response = Some(attempt);
        if !missing {
            break;
        }
    }
    let response = response.expect("at least one generation route");
    if route_missing(&response) {
        return Err(eyre!("OpenCode does not serve a generation route"));
    }
    serde_json::from_slice(&response.body)
        .wrap_err("OpenCode returned an invalid generation response")
}

/// A 404 means the route is missing only when it isn't OpenCode's own tagged
/// error (such as "Model not found"), which the route answered.
fn route_missing(response: &crate::desktop::opencode_service::Response) -> bool {
    response.status == 404
        && !serde_json::from_slice::<serde_json::Value>(&response.body).is_ok_and(|value| {
            value.get("_tag").is_some()
                && value
                    .get("message")
                    .is_some_and(serde_json::Value::is_string)
        })
}

/// OpenCode answers a model it is still loading with "Model unavailable", and
/// a model whose provider hasn't finished loading with "Model not found"
/// (#2849); either is asked once more within the same deadline. A request
/// that names no model sees the latter too: OpenCode resolves its own default
/// model while a workspace it evicted when idle boots again (#3048).
pub(super) fn retryable_generation_error(message: &str) -> bool {
    message.starts_with("Model unavailable:") || message.starts_with("Model not found:")
}

pub(super) fn wait_for_generation_retry(
    started: Instant,
    deadline: Duration,
    cancelled: &AtomicBool,
) -> Result<()> {
    let wait_started = Instant::now();
    while wait_started.elapsed() < Duration::from_millis(1_500) {
        if cancelled.load(Ordering::Acquire) {
            return Err(eyre!("OpenCode generation was cancelled"));
        }
        if started.elapsed() >= deadline {
            return Err(eyre!(
                "OpenCode generation exceeded {} seconds",
                deadline.as_secs()
            ));
        }
        thread::sleep(Duration::from_millis(20));
    }
    Ok(())
}

// VibeHex: upstream's observation helpers live here with the rest of a
// generation's wire side, beside `processor.rs`'s size cap.
/// Runs one generation and reports it as a processing observation. The text is
/// `None` whenever the caller must fall back, with the reason recorded in the
/// observation.
pub(super) fn generate_observed(
    prompt: &str,
    model: Option<&Model>,
    deadline: Duration,
    cancelled: &AtomicBool,
    profile_name: &str,
    started: Instant,
) -> (Option<String>, super::ProcessingObservation) {
    observed(
        super::generate_cancellable(prompt, model, deadline, cancelled),
        model,
        profile_name,
        started.elapsed(),
    )
}

/// The text and observation for one generation. The observation names the
/// model that answered, or the one the request asked for when nothing did, so
/// logs and retained events say which model rewrote the text.
pub(super) fn observed(
    result: Result<super::Generated>,
    requested: Option<&Model>,
    profile_name: &str,
    elapsed: Duration,
) -> (Option<String>, super::ProcessingObservation) {
    let (text, model, fallback) = match result {
        Ok(generated) => {
            let trimmed = generated.text.trim();
            let text = (!trimmed.is_empty()).then(|| trimmed.to_owned());
            let fallback = text
                .is_none()
                .then(|| "processor returned empty text".to_owned());
            (text, generated.model, fallback)
        }
        Err(error) => (None, requested.cloned(), Some(error.to_string())),
    };
    let observation = super::ProcessingObservation {
        profile: profile_name.into(),
        latency_ms: elapsed.as_millis() as u64,
        model: model
            .as_ref()
            .map(|model| format!("{}/{}", model.provider, model.id)),
        fallback,
    };
    (text, observation)
}

/// What a processing log line names for the model that ran: the named model
/// that answered, or on failure the one the request asked for; OpenCode's own
/// default when no model was named and it answered; and Hex's automatic
/// choice when no named model answered at all.
pub(super) fn model_label(observation: &super::ProcessingObservation) -> &str {
    match observation.model.as_deref() {
        Some(model) => model,
        None if observation.fallback.is_some() => AUTOMATIC_MODEL,
        None => OPENCODE_DEFAULT_MODEL,
    }
}

/// What a processing log line names when the request named no model and
/// Hex's automatic ranked choice had no model answer.
const AUTOMATIC_MODEL: &str = "automatic";

/// What a processing log line names when the request asked for no model:
/// OpenCode picked its own default.
const OPENCODE_DEFAULT_MODEL: &str = "opencode default";
