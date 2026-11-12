use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};

use crate::config::JOB_MAX_BUDGET_USD;
use crate::{Error, Result};

/// Which built-in tools the session may use. Fewer tools = smaller system prompt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tools {
    None,
    Web,
}

/// One `claude -p` invocation, fully described so it can be logged and replayed.
#[derive(Debug, Clone)]
pub struct ClaudeCall {
    pub prompt: String,
    /// Replaces Claude Code's default system prompt entirely (`--system-prompt`). The default
    /// is ~10k tokens of coding-agent instructions we never need; replacing it is the single
    /// biggest token saving in the app.
    pub system_prompt: String,
    pub json_schema: Option<serde_json::Value>,
    /// "" = CLI default.
    pub model: String,
    pub tools: Tools,
    pub max_turns: u32,
    pub resume_session: Option<String>,
    /// Keep the session on disk so it can be resumed later (chat). Analyses do not need it.
    pub persist_session: bool,
    /// Photos sent as image content blocks (no Read tool round-trip).
    pub images: Vec<PathBuf>,
    /// Emit `stream-json` so partial text can be shown while Claude writes.
    pub stream: bool,
}

impl ClaudeCall {
    fn uses_stream_json(&self) -> bool {
        self.stream || !self.images.is_empty()
    }

    fn args(&self) -> Vec<String> {
        let mut a: Vec<String> = vec![
            "-p".into(),
            "--max-turns".into(),
            self.max_turns.to_string(),
            "--max-budget-usd".into(),
            JOB_MAX_BUDGET_USD.into(),
            // No MCP servers: their tool schemas would be paid for on every call.
            "--strict-mcp-config".into(),
            "--system-prompt".into(),
            self.system_prompt.clone(),
        ];
        if self.uses_stream_json() {
            a.extend(["--output-format".into(), "stream-json".into(), "--verbose".into()]);
            if self.stream {
                a.push("--include-partial-messages".into());
            }
        } else {
            a.extend(["--output-format".into(), "json".into()]);
        }
        if !self.images.is_empty() {
            a.extend(["--input-format".into(), "stream-json".into()]);
        }
        match self.tools {
            Tools::None => a.extend(["--tools".into(), "".into()]),
            Tools::Web => a.extend([
                "--tools".into(),
                "WebSearch,WebFetch".into(),
                "--allowedTools".into(),
                "WebSearch,WebFetch".into(),
            ]),
        }
        if !self.model.is_empty() {
            a.extend(["--model".into(), self.model.clone()]);
        }
        if let Some(schema) = &self.json_schema {
            a.extend(["--json-schema".into(), schema.to_string()]);
        }
        if let Some(sid) = &self.resume_session {
            a.extend(["--resume".into(), sid.clone()]);
        }
        if !self.persist_session {
            a.push("--no-session-persistence".into());
        }
        a
    }

    /// What goes on stdin: the bare prompt, or one stream-json user message carrying the photos.
    fn stdin_payload(&self) -> Result<String> {
        if self.images.is_empty() {
            return Ok(self.prompt.clone());
        }
        let mut content = Vec::with_capacity(self.images.len() + 1);
        for image in &self.images {
            let bytes = std::fs::read(image)?;
            let media_type =
                match image.extension().and_then(|e| e.to_str()).map(|e| e.to_ascii_lowercase()).as_deref() {
                    Some("png") => "image/png",
                    Some("webp") => "image/webp",
                    _ => "image/jpeg",
                };
            content.push(serde_json::json!(
                {"type": "image", "source": {"type": "base64", "media_type": media_type, "data": base64(&bytes)}}
            ));
        }
        content.push(serde_json::json!({"type": "text", "text": self.prompt}));
        let message = serde_json::json!({"type": "user", "message": {"role": "user", "content": content}});
        Ok(format!("{message}\n"))
    }
}

fn base64(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        out.push(TABLE[(n >> 18) as usize & 63] as char);
        out.push(TABLE[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 { TABLE[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if chunk.len() > 2 { TABLE[n as usize & 63] as char } else { '=' });
    }
    out
}

/// Finds the `claude` binary: explicit setting, then PATH, then the usual install spots.
pub fn resolve_claude_bin(configured: &str) -> Result<PathBuf> {
    if !configured.is_empty() {
        let p = PathBuf::from(configured);
        return if p.is_file() {
            Ok(p)
        } else {
            Err(Error::Claude(format!("claude binary not found at {configured}")))
        };
    }
    if let Some(path) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path) {
            let candidate = dir.join("claude");
            if candidate.is_file() {
                return Ok(candidate);
            }
        }
    }
    let home = std::env::var("HOME").unwrap_or_default();
    for candidate in [
        format!("{home}/.local/bin/claude"),
        format!("{home}/.claude/local/claude"),
        "/opt/homebrew/bin/claude".to_string(),
        "/usr/local/bin/claude".to_string(),
    ] {
        if Path::new(&candidate).is_file() {
            return Ok(candidate.into());
        }
    }
    Err(Error::Claude("claude CLI not found; install Claude Code or set its path in Settings".into()))
}

/// Starts `claude` in its own process group with the prompt on stdin and stdout/stderr
/// redirected into `job_dir`. The process outlives us if we exit. The caller keeps the
/// `Child` so the exit status can be reaped; `pid_alive` is the fallback after a restart.
///
/// The prompt is piped rather than passed in argv: several CLI flags are variadic
/// (`--add-dir`, `--tools`) and would swallow a trailing positional, and argv has a length cap.
pub fn spawn_detached(bin: &Path, call: &ClaudeCall, job_dir: &Path) -> Result<Child> {
    std::fs::create_dir_all(job_dir)?;
    std::fs::write(job_dir.join("prompt.txt"), &call.prompt)?;
    let stdin_path = job_dir.join("stdin.txt");
    std::fs::write(&stdin_path, call.stdin_payload()?)?;
    let stdin = std::fs::File::open(&stdin_path)?;
    let stdout = std::fs::File::create(job_dir.join("stdout.json"))?;
    let stderr = std::fs::File::create(job_dir.join("stderr.txt"))?;

    let mut cmd = Command::new(bin);
    cmd.args(call.args())
        .current_dir(job_dir)
        .stdin(stdin)
        .stdout(stdout)
        .stderr(stderr)
        // Claude Code refuses to start inside another Claude Code session; we are not one.
        .env_remove("CLAUDECODE")
        .env_remove("CLAUDE_CODE_ENTRYPOINT")
        .process_group(0);
    cmd.spawn().map_err(|e| Error::Claude(format!("failed to start claude: {e}")))
}

/// True if a process with this pid still exists. Only meaningful for processes we did not
/// spawn in this app lifetime (otherwise a finished child shows up as a zombie and reads as
/// alive); for our own children use `Child::try_wait`.
/// Terminates a job's whole process group (claude plus anything it spawned).
pub fn kill_group(pid: i64) {
    unsafe {
        libc::kill(-(pid as libc::pid_t), libc::SIGTERM);
    }
}

pub fn pid_alive(pid: i64) -> bool {
    // SAFETY: kill with signal 0 only checks for existence; it sends nothing.
    unsafe { libc::kill(pid as libc::pid_t, 0) == 0 }
}
