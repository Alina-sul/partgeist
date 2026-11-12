//! Kind-specific job payloads, stored as JSON in `jobs.input`.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalyzeInput {
    pub image_id: String,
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
pub struct AskInput {
    pub question: String,
    pub model: String,
}
