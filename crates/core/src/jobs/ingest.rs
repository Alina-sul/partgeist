//! Turns a finished `claude` output into database state, per job kind.

use serde::Deserialize;

use super::inputs::{AskInput, ChatInput, RewriteInput, TranslateInput};
use crate::claude::CliOutput;
use crate::config::{DEDUP_CATALOG_CAP, DEDUP_TITLE_SIMILARITY};
use crate::db::jobs::JobRow;
use crate::db::Db;
use crate::images;
use crate::models::{AnalysisProposal, ChatRole, ItemSummary, ItemText, JobKind, JobOutput};
use crate::paths::Paths;
use crate::{Error, Result};

/// Exactly the shape enforced by `claude::analysis_schema()`.
#[derive(Debug, Deserialize)]
struct RawAnalysis {
    title: String,
    #[serde(default)]
    part_number: Option<String>,
    category_path: Vec<String>,
    #[serde(default)]
    category_path_he: Vec<String>,
    description: String,
    #[serde(default)]
    used_for: Option<String>,
    #[serde(default)]
    color: Option<String>,
    #[serde(default)]
    confidence: f64,
    #[serde(default)]
    existing_item_id: Option<String>,
}

pub(super) fn finish(db: &Db, paths: &Paths, row: &JobRow, out: &CliOutput) -> Result<()> {
    let output = match row.job.kind {
        JobKind::Analyze => JobOutput::Analysis(analysis(db, out)?),
        JobKind::Chat => chat(db, row, out)?,
        JobKind::DeepDive => deep_dive(db, row, out)?,
        JobKind::Ask => ask(db, row, out)?,
        JobKind::Sketch => sketch(db, paths, row, out)?,
        JobKind::Translate => translate(db, row, out)?,
        JobKind::Rewrite => rewrite(db, row, out)?,
    };
    db.mark_job_done(
        &row.job.id,
        &output,
        out.total_cost_usd,
        Some(out.usage.total_input()),
        Some(out.usage.output_tokens),
    )
}

fn analysis(db: &Db, out: &CliOutput) -> Result<AnalysisProposal> {
    let raw: RawAnalysis = out.structured()?;
    let existing = db.list_item_summaries(DEDUP_CATALOG_CAP)?;
    let claude_match = raw.existing_item_id.filter(|id| existing.iter().any(|e| &e.id == id));
    let part_number = raw.part_number.filter(|p| !p.trim().is_empty() && p.trim() != "-");
    let local_match_id = local_match(&raw.title, part_number.as_deref(), &existing);
    Ok(AnalysisProposal {
        title: raw.title,
        part_number,
        category_path: raw.category_path,
        category_path_he: raw.category_path_he,
        description: raw.description,
        used_for: raw.used_for.filter(|u| !u.trim().is_empty()),
        color: raw.color.as_deref().and_then(crate::color::normalise_hex),
        confidence: raw.confidence.clamp(0.0, 1.0),
        existing_item_id: claude_match,
        local_match_id,
    })
}

/// Second opinion on duplicates: same normalised part number, or a very similar title whose
/// numbers agree. "1 µF 100 V" and "47 µF 63 V" share every word, so values must match too.
pub fn local_match(title: &str, part_number: Option<&str>, existing: &[ItemSummary]) -> Option<String> {
    let norm = |s: &str| s.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect::<String>();
    if let Some(pn) = part_number.map(norm).filter(|p| p.len() >= 3) {
        if let Some(hit) = existing.iter().find(|e| e.part_number.as_deref().map(norm) == Some(pn.clone())) {
            return Some(hit.id.clone());
        }
    }
    let t = norm(title);
    let numbers = numbers_in(title);
    existing
        .iter()
        .filter(|e| numbers_in(&e.title) == numbers)
        .map(|e| (strsim::jaro_winkler(&t, &norm(&e.title)), e))
        .filter(|(score, _)| *score >= DEDUP_TITLE_SIMILARITY)
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, e)| e.id.clone())
}

/// The digit runs in a title, in order (values and ratings, not part-number letters).
fn numbers_in(title: &str) -> Vec<String> {
    title.split(|c: char| !c.is_ascii_digit()).filter(|s| !s.is_empty()).map(String::from).collect()
}

#[derive(Debug, Deserialize)]
struct RawAsk {
    answer: String,
    #[serde(default)]
    item_ids: Vec<String>,
}

fn ask(db: &Db, row: &JobRow, out: &CliOutput) -> Result<JobOutput> {
    let input: AskInput = serde_json::from_value(row.input.clone())?;
    let raw: RawAsk = out.structured()?;
    // Keep only ids that exist; the model occasionally echoes a title instead of an id.
    let item_ids = raw.item_ids.into_iter().filter(|id| db.get_item(id).is_ok()).collect();
    Ok(JobOutput::Ask { question: input.question, answer: raw.answer, item_ids })
}

fn chat(db: &Db, row: &JobRow, out: &CliOutput) -> Result<JobOutput> {
    let input: ChatInput = serde_json::from_value(row.input.clone())?;
    if out.result.trim().is_empty() {
        return Err(Error::Claude("empty reply".into()));
    }
    let msg =
        db.add_chat_message(&input.item_id, ChatRole::Assistant, out.result.trim(), out.total_cost_usd)?;
    if let Some(sid) = &out.session_id {
        db.set_chat_session(&input.item_id, sid, &input.model)?;
    }
    Ok(JobOutput::Chat { message_id: msg.id })
}

fn deep_dive(db: &Db, row: &JobRow, out: &CliOutput) -> Result<JobOutput> {
    let item_id = row.job.item_id.clone().ok_or_else(|| Error::Invalid("deep dive without item".into()))?;
    if out.result.trim().is_empty() {
        return Err(Error::Claude("empty deep dive".into()));
    }
    db.set_deep_dive(&item_id, out.result.trim())?;
    Ok(JobOutput::DeepDive { item_id })
}

fn sketch(db: &Db, paths: &Paths, row: &JobRow, out: &CliOutput) -> Result<JobOutput> {
    let item_id = row.job.item_id.clone().ok_or_else(|| Error::Invalid("sketch without item".into()))?;
    let svg = images::sanitise_svg(&out.result)?;
    let path = images::write_sketch(paths, &item_id, &svg)?;
    db.set_sketch_path(&item_id, &path.to_string_lossy())?;
    Ok(JobOutput::Sketch { item_id })
}

/// Exactly the shape enforced by `claude::translate_schema()` (snake_case, unlike `ItemText`).
#[derive(Debug, Deserialize)]
struct RawTranslation {
    title: String,
    description: String,
    #[serde(default)]
    used_for: Option<String>,
}

fn item_text(out: &CliOutput) -> Result<ItemText> {
    let raw: RawTranslation = out.structured()?;
    if raw.title.trim().is_empty() || raw.description.trim().is_empty() {
        return Err(Error::Claude("empty item text".into()));
    }
    Ok(ItemText {
        title: raw.title,
        description: raw.description,
        used_for: raw.used_for.filter(|u| !u.trim().is_empty() && u.trim() != "-"),
    })
}

fn translate(db: &Db, row: &JobRow, out: &CliOutput) -> Result<JobOutput> {
    let input: TranslateInput = serde_json::from_value(row.input.clone())?;
    db.set_translation(&input.item_id, input.lang, &item_text(out)?)?;
    Ok(JobOutput::Translate { item_id: input.item_id, lang: input.lang })
}

fn rewrite(db: &Db, row: &JobRow, out: &CliOutput) -> Result<JobOutput> {
    let input: RewriteInput = serde_json::from_value(row.input.clone())?;
    db.set_item_text(&input.item_id, &item_text(out)?)?;
    Ok(JobOutput::Rewrite { item_id: input.item_id })
}
