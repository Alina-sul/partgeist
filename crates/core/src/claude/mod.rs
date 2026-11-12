//! Talking to Claude through the Claude Code CLI (`claude -p`).
//!
//! Every call is a detached subprocess whose stdout is redirected to a file in the job
//! directory, so the app can quit (or be rebuilt) while Claude is still working.

mod output;
mod prompts;
pub(crate) mod runner;

pub use output::{parse_cli_output, partial_text, CliOutput};
pub use prompts::{
    analysis_prompt, analysis_schema, ask_prompt, ask_schema, chat_system_prompt, deep_dive_prompt,
    language_rule, sketch_prompt, translate_prompt, translate_schema, ANALYSIS_SYSTEM_PROMPT,
    ASK_SYSTEM_PROMPT, DEEP_DIVE_SYSTEM_PROMPT, SKETCH_SYSTEM_PROMPT, TRANSLATE_SYSTEM_PROMPT,
};
pub use runner::{resolve_claude_bin, spawn_detached, ClaudeCall, Tools};
