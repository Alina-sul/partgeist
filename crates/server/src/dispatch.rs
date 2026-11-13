//! One match arm per Tauri command. Argument names and shapes are the camelCase JSON the UI
//! already sends over IPC, so `api.ts` can swap `invoke` for `fetch` without touching callers.
//! Keep this list in sync with `apps/desktop/src-tauri/src/commands/mod.rs`.

use std::path::PathBuf;

use partgeist_core::models::{AnalysisDecision, BuildStatus, ExportFormat, ItemDraft, NoteSource, Settings};
use partgeist_core::Partgeist;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::{ApiError, ApiResult};

macro_rules! args {
    ($($name:ident { $($field:ident : $ty:ty),* $(,)? })*) => {
        $(
            #[derive(Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct $name { $($field: $ty,)* }
        )*
    };
}

args! {
    Id { id: String }
    ItemId { item_id: String }
    BuildId { build_id: String }
    Limit { limit: Option<usize> }
    IdName { id: String, name: String }
    IdBody { id: String, body: String }
    ItemText { item_id: String, text: String }
    NewCategory { parent_id: Option<String>, name: String }
    Query { query: String }
    Question { question: String }
    UpdateItem { id: String, draft: ItemDraft }
    AdjustCount { id: String, delta: i64 }
    AddNote { item_id: String, body: String, source: NoteSource }
    PhotoPath { path: String }
    StartAnalysis { photo_paths: Vec<String> }
    Reidentify { job_id: String, note: String }
    Resolve { job_id: String, decision: AnalysisDecision }
    CategoryPath { path: Vec<String> }
    NewBuild { name: String, description: String }
    UpdateBuild { id: String, name: String, description: String }
    SetBuildItem { build_id: String, item_id: String, quantity: i64 }
    SetBuildStatus { id: String, status: BuildStatus }
    SaveSettings { settings: Settings }
    Export { format: ExportFormat, path: String }
}

fn parse<T: DeserializeOwned>(args: Value) -> ApiResult<T> {
    Ok(serde_json::from_value(args)?)
}

fn json<T: Serialize>(value: partgeist_core::Result<T>) -> ApiResult<Value> {
    Ok(serde_json::to_value(value?)?)
}

/// Runs the command `name` with `args` and returns its JSON result.
pub fn call(core: &Partgeist, name: &str, args: Value) -> ApiResult<Value> {
    match name {
        // --- categories & browsing -------------------------------------------------------
        "list_categories" => json(core.categories()),
        "category_trail" => {
            let Id { id } = parse(args)?;
            json(core.category_trail(&id))
        }
        "create_category" => {
            let NewCategory { parent_id, name } = parse(args)?;
            json(core.create_category(parent_id.as_deref(), &name))
        }
        "rename_category" => {
            let IdName { id, name } = parse(args)?;
            json(core.rename_category(&id, &name))
        }
        "delete_category" => {
            let Id { id } = parse(args)?;
            json(core.delete_category(&id))
        }
        "list_items_in_category" => {
            let Id { id } = parse(args)?;
            json(core.items_in_category(&id))
        }
        "recent_items" => {
            let Limit { limit } = parse(args)?;
            json(core.recent_items(limit.unwrap_or(12)))
        }
        "search_items" => {
            let Query { query } = parse(args)?;
            json(core.search(&query))
        }
        // --- items ---------------------------------------------------------------------
        "get_item" => {
            let Id { id } = parse(args)?;
            json(core.item(&id))
        }
        "update_item" => {
            let UpdateItem { id, draft } = parse(args)?;
            json(core.update_item(&id, &draft))
        }
        "adjust_count" => {
            let AdjustCount { id, delta } = parse(args)?;
            json(core.adjust_count(&id, delta))
        }
        "delete_item" => {
            let Id { id } = parse(args)?;
            json(core.delete_item(&id))
        }
        "list_notes" => {
            let ItemId { item_id } = parse(args)?;
            json(core.notes(&item_id))
        }
        "add_note" => {
            let AddNote { item_id, body, source } = parse(args)?;
            json(core.add_note(&item_id, &body, source))
        }
        "update_note" => {
            let IdBody { id, body } = parse(args)?;
            json(core.update_note(&id, &body))
        }
        "delete_note" => {
            let Id { id } = parse(args)?;
            json(core.delete_note(&id))
        }
        "list_chat" => {
            let ItemId { item_id } = parse(args)?;
            json(core.chat_messages(&item_id))
        }
        "send_chat" => {
            let ItemText { item_id, text } = parse(args)?;
            json(core.send_chat(&item_id, &text))
        }
        "clear_chat" => {
            let ItemId { item_id } = parse(args)?;
            json(core.clear_chat(&item_id))
        }
        "request_deep_dive" => {
            let ItemId { item_id } = parse(args)?;
            json(core.request_deep_dive(&item_id))
        }
        "builds_using_item" => {
            let ItemId { item_id } = parse(args)?;
            json(core.builds_using_item(&item_id))
        }
        // --- photos & identification ------------------------------------------------------
        "import_photo" => {
            let PhotoPath { path } = parse(args)?;
            json(core.import_photo(&PathBuf::from(path)))
        }
        "start_analysis" => {
            let StartAnalysis { photo_paths } = parse(args)?;
            json(core.start_analysis(&photo_paths))
        }
        "reidentify" => {
            let Reidentify { job_id, note } = parse(args)?;
            json(core.reidentify(&job_id, &note))
        }
        "discard_photo" => {
            let PhotoPath { path } = parse(args)?;
            json(core.discard_photo(&path))
        }
        "resolve_analysis" => {
            let Resolve { job_id, decision } = parse(args)?;
            json(core.resolve_analysis(&job_id, decision))
        }
        "request_sketch" => {
            let ItemId { item_id } = parse(args)?;
            json(core.request_sketch(&item_id))
        }
        "request_translation" => {
            let ItemId { item_id } = parse(args)?;
            json(core.request_translation(&item_id))
        }
        "request_rewrite" => {
            let ItemId { item_id } = parse(args)?;
            json(core.request_rewrite(&item_id))
        }
        "ask_catalogue" => {
            let Question { question } = parse(args)?;
            json(core.ask_catalogue(&question))
        }
        "category_for_path" => {
            let CategoryPath { path } = parse(args)?;
            json(core.category_for_path(&path))
        }
        // --- builds --------------------------------------------------------------------
        "list_builds" => json(core.builds()),
        "get_build" => {
            let Id { id } = parse(args)?;
            json(core.build(&id))
        }
        "create_build" => {
            let NewBuild { name, description } = parse(args)?;
            json(core.create_build(&name, &description))
        }
        "update_build" => {
            let UpdateBuild { id, name, description } = parse(args)?;
            json(core.update_build(&id, &name, &description))
        }
        "delete_build" => {
            let Id { id } = parse(args)?;
            json(core.delete_build(&id))
        }
        "list_build_items" => {
            let BuildId { build_id } = parse(args)?;
            json(core.build_items(&build_id))
        }
        "set_build_item" => {
            let SetBuildItem { build_id, item_id, quantity } = parse(args)?;
            json(core.set_build_item(&build_id, &item_id, quantity))
        }
        "set_build_status" => {
            let SetBuildStatus { id, status } = parse(args)?;
            json(core.set_build_status(&id, status))
        }
        // --- jobs, usage, settings ---------------------------------------------------------
        "get_job" => {
            let Id { id } = parse(args)?;
            json(core.job(&id))
        }
        "recent_jobs" => {
            let Limit { limit } = parse(args)?;
            json(core.recent_jobs(limit.unwrap_or(20)))
        }
        "retry_job" => {
            let Id { id } = parse(args)?;
            json(core.retry_job(&id))
        }
        "cancel_job" => {
            let Id { id } = parse(args)?;
            json(core.cancel_job(&id))
        }
        "usage_totals" => json(core.usage()),
        "get_settings" => json(core.settings()),
        "save_settings" => {
            let SaveSettings { settings } = parse(args)?;
            json(core.save_settings(&settings))
        }
        "data_dir" => Ok(Value::String(core.paths().root.to_string_lossy().into_owned())),
        "export_catalogue" => {
            let Export { format, path } = parse(args)?;
            json(core.export_catalogue(format, &PathBuf::from(path)))
        }
        _ => Err(ApiError::not_found(format!("unknown command: {name}"))),
    }
}
