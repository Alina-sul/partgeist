use std::path::PathBuf;

use partgeist_core::models::{AnalysisDecision, Category, Item, Job};
use tauri::State;

use crate::state::{err, Core};

/// Stages a photo for identification; returns the staged path to pass to `start_analysis`.
#[tauri::command]
pub fn import_photo(core: State<Core>, path: String) -> Result<String, String> {
    core.import_photo(&PathBuf::from(path)).map_err(err)
}

#[tauri::command]
pub fn start_analysis(core: State<Core>, photo_paths: Vec<String>) -> Result<Job, String> {
    core.start_analysis(&photo_paths).map_err(err)
}

#[tauri::command]
pub fn reidentify(core: State<Core>, job_id: String, note: String) -> Result<Job, String> {
    core.reidentify(&job_id, &note).map_err(err)
}

#[tauri::command]
pub fn discard_photo(core: State<Core>, path: String) -> Result<(), String> {
    core.discard_photo(&path).map_err(err)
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
pub fn request_sketch(core: State<Core>, item_id: String) -> Result<Job, String> {
    core.request_sketch(&item_id).map_err(err)
}

#[tauri::command]
pub fn request_translation(core: State<Core>, item_id: String) -> Result<Option<Job>, String> {
    core.request_translation(&item_id).map_err(err)
}

#[tauri::command]
pub fn request_missing_translations(core: State<Core>) -> Result<Vec<Job>, String> {
    core.request_missing_translations().map_err(err)
}

#[tauri::command]
pub fn request_rewrite(core: State<Core>, item_id: String) -> Result<Option<Job>, String> {
    core.request_rewrite(&item_id).map_err(err)
}

#[tauri::command]
pub fn ask_catalogue(core: State<Core>, question: String) -> Result<Job, String> {
    core.ask_catalogue(&question).map_err(err)
}

#[tauri::command]
pub fn category_for_path(
    core: State<Core>,
    path: Vec<String>,
    path_he: Vec<String>,
) -> Result<Category, String> {
    core.category_for_path(&path, &path_he).map_err(err)
}
