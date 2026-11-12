//! Kind-specific job payloads, stored as JSON in `jobs.input`.

use serde::{Deserialize, Serialize};

use crate::models::Language;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalyzeInput {
    /// Staged, downscaled photos of one part (see `images::stage_photo`); the first is the job's thumbnail.
    pub photo_paths: Vec<String>,
    pub model: String,
    /// Set when the owner rejected an earlier answer for these photos.
    #[serde(default)]
    pub correction: Option<Correction>,
}

/// What the owner said was wrong with the previous identification.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Correction {
    pub previous_title: String,
    pub note: String,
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
