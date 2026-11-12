//! Kind-specific job payloads, stored as JSON in `jobs.input`.

use serde::{Deserialize, Serialize};

use crate::models::Language;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalyzeInput {
    /// Staged, downscaled photo (see `images::stage_photo`).
    pub photo_path: String,
    pub model: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatInput {
    pub item_id: String,
    pub text: String,
    pub model: String,
    pub web_tools: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeepDiveInput {
    pub item_id: String,
    pub model: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SketchInput {
    pub item_id: String,
    pub model: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranslateInput {
    pub item_id: String,
    pub lang: Language,
    pub model: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RewriteInput {
    pub item_id: String,
    pub model: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AskInput {
    pub question: String,
    pub model: String,
}
