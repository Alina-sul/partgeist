use serde::Deserialize;

use crate::{Error, Result};

/// The parts of `claude -p --output-format json` we use.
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

/// Parses the file `claude` wrote. The CLI prints exactly one JSON object in `json` mode, but
/// we tolerate leading log lines by scanning for the first `{`.
pub fn parse_cli_output(raw: &str) -> Result<CliOutput> {
    let start =
        raw.find('{').ok_or_else(|| Error::Claude(format!("claude produced no JSON: {}", raw.trim())))?;
    let out: CliOutput = serde_json::from_str(raw[start..].trim()).map_err(|e| {
        Error::Claude(format!(
            "bad claude output ({e}): {}",
            raw[start..].chars().take(400).collect::<String>()
        ))
    })?;
    if out.is_error {
        return Err(Error::Claude(out.result));
    }
    Ok(out)
}

fn strip_fences(s: &str) -> &str {
    let t = s.trim();
    let t = t.strip_prefix("```json").or_else(|| t.strip_prefix("```")).unwrap_or(t);
    let t = t.strip_suffix("```").unwrap_or(t);
    t.trim()
}
