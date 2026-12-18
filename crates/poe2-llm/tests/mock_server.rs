//! Talks to a tiny in-process HTTP server to check streaming, errors,
//! redirects and cancellation without any real model.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;

use poe2_llm::{
    stream_chat, test_connection, ChatMessage, LlmConfig, LlmError, LlmEvent, Provider,
};

struct Mock {
    base: String,
    requests: Arc<Mutex<Vec<String>>>,
}

fn read_request(s: &mut TcpStream) -> String {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 1024];
    loop {
        let n = s.read(&mut tmp).unwrap_or(0);
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&tmp[..n]);
        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            let head = String::from_utf8_lossy(&buf[..pos]).to_string();
            let len = head
                .lines()
                .find_map(|l| {
                    l.to_ascii_lowercase()
                        .strip_prefix("content-length:")
                        .map(|v| v.trim().parse::<usize>().unwrap_or(0))
                })
                .unwrap_or(0);
            let chunked = head
                .to_ascii_lowercase()
                .contains("transfer-encoding: chunked");
            while chunked && !buf.ends_with(b"0\r\n\r\n") {
                let n = s.read(&mut tmp).unwrap_or(0);
                if n == 0 {
                    break;
                }
                buf.extend_from_slice(&tmp[..n]);
            }
            while buf.len() < pos + 4 + len {
                let n = s.read(&mut tmp).unwrap_or(0);
                if n == 0 {
                    break;
                }
                buf.extend_from_slice(&tmp[..n]);
            }
            break;
        }
    }
    String::from_utf8_lossy(&buf).to_string()
}

/// Serves one canned response per connection, in order.
fn serve(responses: Vec<String>) -> Mock {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
    let requests = Arc::new(Mutex::new(Vec::new()));
    let log = requests.clone();
    thread::spawn(move || {
        for resp in responses {
            let Ok((mut s, _)) = listener.accept() else {
                return;
            };
            let req = read_request(&mut s);
            log.lock().unwrap().push(req);
            let _ = s.write_all(resp.as_bytes());
            let _ = s.flush();
        }
    });
    Mock { base, requests }
}

fn http(status: &str, headers: &str, body: &str) -> String {
    format!("HTTP/1.1 {status}\r\n{headers}Connection: close\r\n\r\n{body}")
}

fn cfg(provider: Provider, base: &str) -> LlmConfig {
    LlmConfig {
        provider,
        endpoint: base.to_string(),
        model_id: "test-model".into(),
        timeout_secs: 10,
        ..Default::default()
    }
}

fn msgs() -> Vec<ChatMessage> {
    vec![ChatMessage {
        role: "user".into(),
        content: "hi".into(),
    }]
}

fn run(cfg: &LlmConfig, cancel: &AtomicBool) -> Vec<LlmEvent> {
    let mut events = Vec::new();
    stream_chat(cfg, &msgs(), cancel, &mut |e| events.push(e));
    events
}

fn text(events: &[LlmEvent]) -> String {
    events
        .iter()
        .filter_map(|e| {
            if let LlmEvent::TextDelta(t) = e {
                Some(t.as_str())
            } else {
                None
            }
        })
        .collect()
}

#[test]
fn ollama_stream_roundtrip() {
    let body = concat!(
        "{\"message\":{\"content\":\"가나\"},\"done\":false}\n",
        "{\"message\":{\"content\":\"다\"},\"done\":false}\n",
        "{\"message\":{\"content\":\"\"},\"done\":true,\"eval_count\":7}\n"
    );
    let mock = serve(vec![http(
        "200 OK",
        "Content-Type: application/x-ndjson\r\n",
        body,
    )]);
    let ev = run(&cfg(Provider::Ollama, &mock.base), &AtomicBool::new(false));
    assert_eq!(ev.first(), Some(&LlmEvent::Started));
    assert_eq!(text(&ev), "가나다");
    assert_eq!(ev.last(), Some(&LlmEvent::Completed { tokens: Some(7) }));
    let req = mock.requests.lock().unwrap()[0].clone();
    assert!(req.starts_with("POST /api/chat"));
    let body: serde_json::Value =
        serde_json::from_str(req.split("\r\n\r\n").nth(1).unwrap()).unwrap();
    assert_eq!(body["stream"], true);
    assert_eq!(body["model"], "test-model");
    assert_eq!(body["options"]["num_predict"], 400);
}

#[test]
fn openai_compatible_sse_roundtrip() {
    let body = concat!(
        "data: {\"choices\":[{\"delta\":{\"content\":\"A\"}}]}\n\n",
        "data: {\"choices\":[{\"delta\":{\"content\":\"B\"},\"finish_reason\":null}]}\n\n",
        "data: [DONE]\n\n"
    );
    let mock = serve(vec![http(
        "200 OK",
        "Content-Type: text/event-stream\r\n",
        body,
    )]);
    let ev = run(
        &cfg(Provider::OpenAiCompatible, &mock.base),
        &AtomicBool::new(false),
    );
    assert_eq!(text(&ev), "AB");
    assert!(matches!(ev.last(), Some(LlmEvent::Completed { .. })));
    assert!(mock.requests.lock().unwrap()[0].starts_with("POST /v1/chat/completions"));
}

fn error_text(ev: &[LlmEvent]) -> String {
    match ev.last() {
        Some(LlmEvent::Error(e)) => e.clone(),
        other => panic!("expected error, got {other:?}"),
    }
}

#[test]
fn http_errors_are_reported_and_not_retried() {
    for (status, needle) in [
        ("401 Unauthorized", "인증"),
        ("403 Forbidden", "인증"),
        ("429 Too Many Requests", "429"),
        ("404 Not Found", "모델"),
        ("500 Internal Server Error", "서버 오류"),
    ] {
        let mock = serve(vec![http(status, "Content-Length: 0\r\n", "")]);
        let ev = run(&cfg(Provider::Ollama, &mock.base), &AtomicBool::new(false));
        assert!(error_text(&ev).contains(needle), "{status}: {ev:?}");
        assert!(!ev.contains(&LlmEvent::Started));
        assert_eq!(mock.requests.lock().unwrap().len(), 1);
    }
}

#[test]
fn redirects_are_not_followed() {
    // If the redirect were followed, the second mock would receive a request.
    let target = serve(vec![http(
        "200 OK",
        "",
        "{\"message\":{\"content\":\"x\"},\"done\":true}\n",
    )]);
    let loc = format!(
        "Location: {}/api/chat\r\nContent-Length: 0\r\n",
        target.base
    );
    let mock = serve(vec![http("307 Temporary Redirect", &loc, "")]);
    let ev = run(&cfg(Provider::Ollama, &mock.base), &AtomicBool::new(false));
    assert!(error_text(&ev).contains("리디렉션"));
    thread::sleep(std::time::Duration::from_millis(200));
    assert!(target.requests.lock().unwrap().is_empty());
}

#[test]
fn malformed_json_stream_is_an_error() {
    let mock = serve(vec![http("200 OK", "", "this is not json\n")]);
    let ev = run(&cfg(Provider::Ollama, &mock.base), &AtomicBool::new(false));
    assert!(error_text(&ev).contains("JSON"));
}

#[test]
fn server_error_line_is_surfaced() {
    let mock = serve(vec![http(
        "200 OK",
        "",
        "{\"error\":\"model 'x' not found\"}\n",
    )]);
    let ev = run(&cfg(Provider::Ollama, &mock.base), &AtomicBool::new(false));
    assert!(error_text(&ev).contains("not found"));
}

#[test]
fn cancel_before_start_sends_nothing() {
    let mock = serve(vec![http("200 OK", "", "")]);
    let cancel = AtomicBool::new(true);
    let ev = run(&cfg(Provider::Ollama, &mock.base), &cancel);
    assert_eq!(ev, vec![LlmEvent::Cancelled]);
    thread::sleep(std::time::Duration::from_millis(100));
    assert!(mock.requests.lock().unwrap().is_empty());
}

#[test]
fn cancel_midstream_stops_reading() {
    let body = "{\"message\":{\"content\":\"a\"},\"done\":false}\n".repeat(50);
    let mock = serve(vec![http("200 OK", "", &body)]);
    let cancel = Arc::new(AtomicBool::new(false));
    let c2 = cancel.clone();
    let mut seen = Vec::new();
    stream_chat(
        &cfg(Provider::Ollama, &mock.base),
        &msgs(),
        &cancel,
        &mut |e| {
            if matches!(e, LlmEvent::TextDelta(_)) {
                c2.store(true, Ordering::Relaxed);
            }
            seen.push(e);
        },
    );
    assert_eq!(seen.last(), Some(&LlmEvent::Cancelled));
    assert_eq!(text(&seen), "a");
}

#[test]
fn public_or_invalid_endpoints_never_connect() {
    let mut c = cfg(Provider::Ollama, "http://8.8.8.8:11434");
    let ev = run(&c, &AtomicBool::new(false));
    assert!(error_text(&ev).contains("사설망"));
    c.endpoint = "http://example.com".into();
    assert!(error_text(&run(&c, &AtomicBool::new(false))).contains("도메인"));
    c.provider = Provider::Disabled;
    assert!(error_text(&run(&c, &AtomicBool::new(false))).contains("제공자"));
}

#[test]
fn connection_test_lists_models() {
    let ollama = serve(vec![http(
        "200 OK",
        "Content-Type: application/json\r\n",
        "{\"models\":[{\"name\":\"qwen2.5:1.5b\"},{\"name\":\"llama3.2:3b\"}]}",
    )]);
    assert_eq!(
        test_connection(&cfg(Provider::Ollama, &ollama.base)).unwrap(),
        ["qwen2.5:1.5b", "llama3.2:3b"]
    );
    let oa = serve(vec![http("200 OK", "", "{\"data\":[{\"id\":\"qwen\"}]}")]);
    assert_eq!(
        test_connection(&cfg(Provider::OpenAiCompatible, &oa.base)).unwrap(),
        ["qwen"]
    );
    let closed = serve(vec![]); // listener dropped after the thread exits
    drop(closed);
    let err = test_connection(&cfg(Provider::Ollama, "http://127.0.0.1:1")).unwrap_err();
    assert!(matches!(err, LlmError::Connect(_)));
}
