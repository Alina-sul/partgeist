//! Domain types. `ts-rs` exports them to the frontend (`pnpm gen:types`), so this file is the
//! single source of truth for the IPC contract.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Category {
    pub id: String,
    pub parent_id: Option<String>,
    pub name: String,
    #[ts(type = "number")]
    pub sort: i64,
    /// Items directly in this category (not descendants).
    #[ts(type = "number")]
    pub item_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Item {
    pub id: String,
    pub category_id: String,
    pub title: String,
    pub part_number: Option<String>,
    /// What it is, in two or three plain sentences.
    pub description: String,
    /// What people use it for. `None` for self-explanatory things (a screwdriver).
    pub used_for: Option<String>,
    /// Visual cues to tell it apart from similar parts.
    pub identifiers: Vec<String>,
    /// Long explanation, generated on demand and cached.
    pub deep_dive: Option<String>,
    #[ts(type = "number")]
    pub count: i64,
    pub primary_image_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

/// Lightweight row for grids and search results.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ItemSummary {
    pub id: String,
    pub category_id: String,
    pub title: String,
    pub part_number: Option<String>,
    #[ts(type = "number")]
    pub count: i64,
    pub primary_image_id: Option<String>,
    /// Short excerpt (search: the matching snippet; grids: start of description).
    pub excerpt: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ImageRecord {
    pub id: String,
    pub item_id: Option<String>,
    pub original_path: String,
    pub analysis_path: String,
    pub thumb_path: String,
    pub sketch_path: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum NoteSource {
    User,
    Chat,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Note {
    pub id: String,
    pub item_id: String,
    pub body: String,
    pub source: NoteSource,
    pub created_at: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ChatRole {
    User,
    Assistant,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ChatMessage {
    pub id: String,
    pub item_id: String,
    pub role: ChatRole,
    pub body: String,
    pub cost_usd: Option<f64>,
    pub created_at: String,
}

/// `Planned` builds only list parts; marking a build `Built` takes its parts out of stock.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum BuildStatus {
    Planned,
    Built,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Build {
    pub id: String,
    pub name: String,
    pub description: String,
    pub status: BuildStatus,
    pub created_at: String,
    #[ts(type = "number")]
    pub item_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct BuildItem {
    pub build_id: String,
    pub item: ItemSummary,
    #[ts(type = "number")]
    pub quantity: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum JobKind {
    Analyze,
    Chat,
    DeepDive,
    Ask,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum JobStatus {
    Queued,
    Running,
    Done,
    Failed,
}

/// A unit of Claude work. Durable: survives app restarts.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Job {
    pub id: String,
    pub kind: JobKind,
    pub status: JobStatus,
    pub item_id: Option<String>,
    pub image_id: Option<String>,
    /// Kind-specific result, present when `status == Done`.
    pub output: Option<JobOutput>,
    pub error: Option<String>,
    pub cost_usd: Option<f64>,
    #[ts(type = "number | null")]
    pub input_tokens: Option<i64>,
    #[ts(type = "number | null")]
    pub output_tokens: Option<i64>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", rename_all_fields = "camelCase", tag = "type")]
#[ts(export)]
pub enum JobOutput {
    Analysis(AnalysisProposal),
    Chat {
        message_id: String,
    },
    DeepDive {
        item_id: String,
    },
    /// Answer to a free-form question over the whole catalogue.
    Ask {
        question: String,
        answer: String,
        item_ids: Vec<String>,
    },
}

/// Incremental text of a reply still being generated (chat and ask jobs).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct JobDelta {
    pub job_id: String,
    pub item_id: Option<String>,
    /// Full text so far, not just the newest chunk.
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ExportFormat {
    Json,
    Csv,
}

/// What Claude thinks the photographed part is, plus a dedup verdict.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AnalysisProposal {
    pub title: String,
    pub part_number: Option<String>,
    /// Path of category names from the root, e.g. ["Electronics", "Semiconductors", "ICs"].
    pub category_path: Vec<String>,
    pub description: String,
    pub used_for: Option<String>,
    pub identifiers: Vec<String>,
    /// 0..1, Claude's own confidence in the identification.
    pub confidence: f64,
    /// Existing item Claude believes is the same part, if any.
    pub existing_item_id: Option<String>,
    /// Local fuzzy-match second opinion (title/part number), if any.
    pub local_match_id: Option<String>,
}

/// Fields the user may edit on the review screen before saving.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ItemDraft {
    pub title: String,
    pub part_number: Option<String>,
    pub category_id: String,
    pub description: String,
    pub used_for: Option<String>,
    pub identifiers: Vec<String>,
    #[ts(type = "number")]
    pub count: i64,
}

/// What to do with a finished analysis.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", rename_all_fields = "camelCase", tag = "type")]
#[ts(export)]
pub enum AnalysisDecision {
    /// Create a new item from the (possibly edited) draft.
    Create { draft: ItemDraft },
    /// Add `quantity` to an existing item and attach the photo to it.
    Merge {
        item_id: String,
        #[ts(type = "number")]
        quantity: i64,
    },
    /// Throw the analysis away (image is deleted).
    Discard,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct UsageTotals {
    #[ts(type = "number")]
    pub jobs: i64,
    pub cost_usd: f64,
    #[ts(type = "number")]
    pub input_tokens: i64,
    #[ts(type = "number")]
    pub output_tokens: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Settings {
    /// "" = Claude Code's own default; otherwise sonnet | opus | haiku.
    pub model_analyze: String,
    pub model_chat: String,
    pub chat_web_tools: bool,
    /// "system" | "light" | "dark"
    pub theme: String,
    /// Path to the `claude` binary; "" = look up on PATH.
    pub claude_bin: String,
}

/// Breadcrumb trail for an item or category page.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Crumb {
    pub id: String,
    pub name: String,
}
