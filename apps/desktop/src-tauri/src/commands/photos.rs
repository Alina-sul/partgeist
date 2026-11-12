use std::path::PathBuf;

use partgeist_core::models::{AnalysisDecision, Category, ImageRecord, Item, Job};
use tauri::State;

use crate::state::{err, Core};

#[tauri::command]
pub fn import_photo(core: State<Core>, path: String) -> Result<ImageRecord, String> {
    core.import_photo(&PathBuf::from(path)).map_err(err)
}

#[tauri::command]
pub fn start_analysis(core: State<Core>, image_id: String) -> Result<Job, String> {
    core.start_analysis(&image_id).map_err(err)
}

#[tauri::command]
pub fn resolve_analysis(
    core: State<Core>,
    job_id: String,
    decision: AnalysisDecision,
) -> Result<Option<Item>, String> {
    core.resolve_analysis(&job_id, decision).map_err(err)
}

#[tauri::command]
pub fn ask_catalogue(core: State<Core>, question: String) -> Result<Job, String> {
    core.ask_catalogue(&question).map_err(err)
}

#[tauri::command]
pub fn category_for_path(core: State<Core>, path: Vec<String>) -> Result<Category, String> {
    core.category_for_path(&path).map_err(err)
}
