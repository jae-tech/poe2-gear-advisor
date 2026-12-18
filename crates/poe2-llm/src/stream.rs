//! Parsers for the two streaming formats. Pure functions, no I/O.

use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Chunk {
    pub delta: String,
    pub done: bool,
    pub tokens: Option<u64>,
}

/// One line of Ollama's `/api/chat` NDJSON stream.
pub fn parse_ollama_line(line: &str) -> Result<Option<Chunk>, String> {
    let line = line.trim();
    if line.is_empty() {
        return Ok(None);
    }
    let v: Value = serde_json::from_str(line).map_err(|e| format!("잘못된 JSON 응답: {e}"))?;
    if let Some(err) = v.get("error").and_then(Value::as_str) {
        return Err(err.to_string());
    }
    Ok(Some(Chunk {
        delta: v["message"]["content"].as_str().unwrap_or("").to_string(),
        done: v["done"].as_bool().unwrap_or(false),
        tokens: v["eval_count"].as_u64(),
    }))
}

/// One line of an OpenAI-compatible server-sent-events stream.
pub fn parse_sse_line(line: &str) -> Result<Option<Chunk>, String> {
    let line = line.trim();
    let Some(data) = line.strip_prefix("data:") else {
        return Ok(None); // comments, event names, blank lines
    };
    let data = data.trim();
    if data == "[DONE]" {
        return Ok(Some(Chunk {
            done: true,
            ..Default::default()
        }));
    }
    let v: Value = serde_json::from_str(data).map_err(|e| format!("잘못된 JSON 응답: {e}"))?;
    if let Some(err) = v.get("error") {
        let msg = err["message"]
            .as_str()
            .or_else(|| err.as_str())
            .unwrap_or("서버 오류");
        return Err(msg.to_string());
    }
    let choice = &v["choices"][0];
    Ok(Some(Chunk {
        delta: choice["delta"]["content"]
            .as_str()
            .unwrap_or("")
            .to_string(),
        done: choice["finish_reason"].is_string(),
        tokens: v["usage"]["completion_tokens"].as_u64(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ollama_delta_and_done() {
        let c =
            parse_ollama_line(r#"{"message":{"role":"assistant","content":"안녕"},"done":false}"#)
                .unwrap()
                .unwrap();
        assert_eq!((c.delta.as_str(), c.done), ("안녕", false));
        let c = parse_ollama_line(r#"{"message":{"content":""},"done":true,"eval_count":42}"#)
            .unwrap()
            .unwrap();
        assert!(c.done);
        assert_eq!(c.tokens, Some(42));
    }

    #[test]
    fn ollama_error_blank_and_garbage() {
        assert_eq!(
            parse_ollama_line(r#"{"error":"model not found"}"#),
            Err("model not found".into())
        );
        assert_eq!(parse_ollama_line("  "), Ok(None));
        assert!(parse_ollama_line("not json").is_err());
    }

    #[test]
    fn sse_delta_done_and_ignored_lines() {
        let c = parse_sse_line(
            r#"data: {"choices":[{"delta":{"content":"hi"},"finish_reason":null}]}"#,
        )
        .unwrap()
        .unwrap();
        assert_eq!((c.delta.as_str(), c.done), ("hi", false));
        let c = parse_sse_line(r#"data: {"choices":[{"delta":{},"finish_reason":"stop"}]}"#)
            .unwrap()
            .unwrap();
        assert!(c.done);
        assert!(parse_sse_line("data: [DONE]").unwrap().unwrap().done);
        assert_eq!(parse_sse_line(": keep-alive"), Ok(None));
        assert_eq!(parse_sse_line(""), Ok(None));
        assert!(parse_sse_line("data: {oops").is_err());
    }

    #[test]
    fn sse_error_object() {
        assert_eq!(
            parse_sse_line(r#"data: {"error":{"message":"overloaded"}}"#),
            Err("overloaded".into())
        );
    }
}
