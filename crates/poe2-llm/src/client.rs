//! Blocking HTTP client for Ollama and OpenAI-compatible local servers.
//!
//! System proxies and redirects are disabled, the base URL has already been
//! checked by `validate_endpoint`, and responses are size-limited. Call it
//! from a background thread.

use std::io::{BufRead, BufReader, Read};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use serde_json::{json, Value};
use thiserror::Error;
use ureq::Agent;

use crate::config::{ConfigError, LlmConfig, Provider};
use crate::prompt::ChatMessage;
use crate::stream::{parse_ollama_line, parse_sse_line, Chunk};

/// Upper bounds so a misbehaving server cannot fill memory.
const MAX_RESPONSE_BYTES: u64 = 2 * 1024 * 1024;
const MAX_TEXT_CHARS: usize = 8000;

#[derive(Debug, Error)]
pub enum LlmError {
    #[error(transparent)]
    Config(#[from] ConfigError),
    #[error("서버에 연결하지 못했습니다: {0}")]
    Connect(String),
    #[error("인증이 필요하거나 거부되었습니다 (HTTP {0}).")]
    Auth(u16),
    #[error("요청이 너무 많습니다 (HTTP 429). 잠시 후 다시 시도하세요.")]
    RateLimited,
    #[error("모델을 찾을 수 없거나 이 서버가 지원하지 않는 요청입니다 (HTTP {0}).")]
    NotFound(u16),
    #[error("서버가 리디렉션을 요청했지만 따라가지 않습니다 (HTTP {0}).")]
    Redirect(u16),
    #[error("서버 오류 (HTTP {0}).")]
    Server(u16),
    #[error("{0}")]
    Protocol(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LlmEvent {
    Started,
    TextDelta(String),
    Completed { tokens: Option<u64> },
    Cancelled,
    Error(String),
}

fn agent(timeout_secs: u64) -> Agent {
    let timeout = Some(Duration::from_secs(timeout_secs.clamp(5, 600)));
    Agent::config_builder()
        .proxy(None) // never route a LAN request through a system proxy
        .max_redirects(0)
        .http_status_as_error(false)
        .timeout_connect(Some(Duration::from_secs(5)))
        .timeout_global(timeout)
        .build()
        .into()
}

fn check_status(status: u16) -> Result<(), LlmError> {
    match status {
        200..=299 => Ok(()),
        301 | 302 | 303 | 307 | 308 => Err(LlmError::Redirect(status)),
        401 | 403 => Err(LlmError::Auth(status)),
        429 => Err(LlmError::RateLimited),
        404 | 400 | 405 | 422 => Err(LlmError::NotFound(status)),
        s => Err(LlmError::Server(s)),
    }
}

fn map_transport(e: ureq::Error) -> LlmError {
    LlmError::Connect(e.to_string())
}

/// Connection test: returns the model names the server reports.
pub fn test_connection(cfg: &LlmConfig) -> Result<Vec<String>, LlmError> {
    let base = cfg.validated_base()?;
    let url = match cfg.provider {
        Provider::Ollama => format!("{base}/api/tags"),
        Provider::OpenAiCompatible => format!("{base}/v1/models"),
        Provider::Disabled => return Err(ConfigError::Disabled.into()),
    };
    let mut resp = agent(cfg.timeout_secs)
        .get(&url)
        .call()
        .map_err(map_transport)?;
    check_status(resp.status().as_u16())?;
    let body = resp
        .body_mut()
        .with_config()
        .limit(MAX_RESPONSE_BYTES)
        .read_to_string()
        .map_err(|e| LlmError::Protocol(e.to_string()))?;
    let v: Value = serde_json::from_str(&body).map_err(|_| {
        LlmError::Protocol(
            "모델 목록 응답이 JSON이 아닙니다. 제공자 종류가 맞는지 확인하세요.".into(),
        )
    })?;
    let names: Vec<String> = match cfg.provider {
        Provider::Ollama => v["models"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|m| m["name"].as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default(),
        _ => v["data"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|m| m["id"].as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default(),
    };
    Ok(names)
}

/// Streams a chat completion. `on_event` receives `Started`, any number of
/// `TextDelta`, then exactly one of `Completed`, `Cancelled` or `Error`.
/// `cancel` is checked between lines; a read that is already blocked ends at
/// the configured timeout.
pub fn stream_chat(
    cfg: &LlmConfig,
    messages: &[ChatMessage],
    cancel: &AtomicBool,
    on_event: &mut dyn FnMut(LlmEvent),
) {
    match run_stream(cfg, messages, cancel, on_event) {
        Ok(Outcome::Done(tokens)) => on_event(LlmEvent::Completed { tokens }),
        Ok(Outcome::Cancelled) => on_event(LlmEvent::Cancelled),
        Err(e) => on_event(LlmEvent::Error(e.to_string())),
    }
}

enum Outcome {
    Done(Option<u64>),
    Cancelled,
}

fn run_stream(
    cfg: &LlmConfig,
    messages: &[ChatMessage],
    cancel: &AtomicBool,
    on_event: &mut dyn FnMut(LlmEvent),
) -> Result<Outcome, LlmError> {
    let base = cfg.validate_for_chat()?;
    let (url, body) = match cfg.provider {
        Provider::Ollama => (
            format!("{base}/api/chat"),
            json!({
                "model": cfg.model_id,
                "messages": messages,
                "stream": true,
                "options": { "num_predict": cfg.max_output_tokens }
            }),
        ),
        Provider::OpenAiCompatible => (
            format!("{base}/v1/chat/completions"),
            json!({
                "model": cfg.model_id,
                "messages": messages,
                "stream": true,
                "max_tokens": cfg.max_output_tokens
            }),
        ),
        Provider::Disabled => return Err(ConfigError::Disabled.into()),
    };
    if cancel.load(Ordering::Relaxed) {
        return Ok(Outcome::Cancelled);
    }
    let resp = agent(cfg.timeout_secs)
        .post(&url)
        .send_json(&body)
        .map_err(map_transport)?;
    check_status(resp.status().as_u16())?;
    on_event(LlmEvent::Started);

    let reader = resp.into_body().into_reader().take(MAX_RESPONSE_BYTES);
    let mut lines = BufReader::new(reader);
    let mut line = String::new();
    let mut total_chars = 0usize;
    let mut tokens = None;
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Ok(Outcome::Cancelled);
        }
        line.clear();
        let n = lines
            .read_line(&mut line)
            .map_err(|e| LlmError::Connect(e.to_string()))?;
        if n == 0 {
            return Ok(Outcome::Done(tokens)); // server closed the stream
        }
        let parsed: Result<Option<Chunk>, String> = match cfg.provider {
            Provider::Ollama => parse_ollama_line(&line),
            _ => parse_sse_line(&line),
        };
        match parsed.map_err(LlmError::Protocol)? {
            None => {}
            Some(chunk) => {
                if !chunk.delta.is_empty() {
                    total_chars += chunk.delta.chars().count();
                    on_event(LlmEvent::TextDelta(chunk.delta));
                    if total_chars > MAX_TEXT_CHARS {
                        return Ok(Outcome::Done(tokens));
                    }
                }
                if chunk.tokens.is_some() {
                    tokens = chunk.tokens;
                }
                if chunk.done {
                    return Ok(Outcome::Done(tokens));
                }
            }
        }
    }
}
