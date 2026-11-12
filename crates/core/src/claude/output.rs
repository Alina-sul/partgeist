use serde::Deserialize;

use crate::{Error, Result};

/// The parts of the CLI's final `result` object we use (same shape in `json` and
/// `stream-json` modes).
#[derive(Debug, Clone, Deserialize)]
pub struct CliOutput {
    #[serde(default)]
    pub is_error: bool,
    #[serde(default)]
    pub result: String,
    pub session_id: Option<String>,
    pub total_cost_usd: Option<f64>,
    #[serde(default)]
    pub usage: Usage,
    /// Present when `--json-schema` was given.
    pub structured_output: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Usage {
    #[serde(default)]
    pub input_tokens: i64,
    #[serde(default)]
    pub output_tokens: i64,
    #[serde(default)]
    pub cache_read_input_tokens: i64,
    #[serde(default)]
    pub cache_creation_input_tokens: i64,
}

impl Usage {
    /// Everything the model read, cached or not.
    pub fn total_input(&self) -> i64 {
        self.input_tokens + self.cache_read_input_tokens + self.cache_creation_input_tokens
    }
}

impl CliOutput {
    /// Structured payload: prefers the validated `structured_output`, falls back to parsing the
    /// text result (with or without ``` fences).
    pub fn structured<T: serde::de::DeserializeOwned>(&self) -> Result<T> {
        if let Some(v) = &self.structured_output {
            return Ok(serde_json::from_value(v.clone())?);
        }
        let text = strip_fences(&self.result);
        serde_json::from_str(text).map_err(|e| Error::Claude(format!("unparseable result ({e}): {text}")))
    }
}

/// Parses what `claude` wrote to stdout. In `json` mode that is one (possibly pretty-printed)
/// object; in `stream-json` mode it is one event per line and the last one is
/// `{"type":"result",...}`. A stream log without a result line is an error (still running or
/// killed), never a half-parsed success.
pub fn parse_cli_output(raw: &str) -> Result<CliOutput> {
    let value = single_object(raw).or_else(|| result_line(raw)).ok_or_else(|| {
        Error::Claude(format!(
            "claude produced no result: {}",
            raw.trim().chars().take(300).collect::<String>()
        ))
    })?;
    let out: CliOutput =
        serde_json::from_value(value).map_err(|e| Error::Claude(format!("bad claude output: {e}")))?;
    if out.is_error {
        return Err(Error::Claude(out.result));
    }
    Ok(out)
}

/// `json` mode: the whole output (minus any leading log noise) is one object.
fn single_object(raw: &str) -> Option<serde_json::Value> {
    let start = raw.find('{')?;
    serde_json::from_str::<serde_json::Value>(raw[start..].trim()).ok().filter(|v| v.is_object())
}

/// `stream-json` mode: the last line whose `type` is `result`.
fn result_line(raw: &str) -> Option<serde_json::Value> {
    raw.lines()
        .rev()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l.trim()).ok())
        .find(|v| v["type"] == "result")
}

/// Text generated so far from a `stream-json` log with `--include-partial-messages`.
/// Falls back to complete assistant messages when no deltas are present.
pub fn partial_text(raw: &str) -> String {
    let mut deltas = String::new();
    let mut last_message = String::new();
    for line in raw.lines() {
        let Ok(v) = serde_json::from_str::<serde_json::Value>(line) else { continue };
        match v["type"].as_str() {
            Some("stream_event") => {
                if let Some(t) = v["event"]["delta"]["text"].as_str() {
                    deltas.push_str(t);
                }
            }
            Some("assistant") => {
                if let Some(blocks) = v["message"]["content"].as_array() {
                    last_message =
                        blocks.iter().filter_map(|b| b["text"].as_str()).collect::<Vec<_>>().join("");
                }
            }
            _ => {}
        }
    }
    if deltas.is_empty() {
        last_message
    } else {
        deltas
    }
}

fn strip_fences(s: &str) -> &str {
    let t = s.trim();
    let t = t.strip_prefix("```json").or_else(|| t.strip_prefix("```")).unwrap_or(t);
    let t = t.strip_suffix("```").unwrap_or(t);
    t.trim()
}
