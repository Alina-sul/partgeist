use partgeist_core::models::{ExportFormat, Job, Settings, UsageTotals};
use tauri::State;

use crate::state::{err, Core};

#[tauri::command]
pub fn get_job(core: State<Core>, id: String) -> Result<Job, String> {
    core.job(&id).map_err(err)
}

#[tauri::command]
pub fn recent_jobs(core: State<Core>, limit: Option<usize>) -> Result<Vec<Job>, String> {
    core.recent_jobs(limit.unwrap_or(20)).map_err(err)
}

#[tauri::command]
pub fn retry_job(core: State<Core>, id: String) -> Result<Job, String> {
    core.retry_job(&id).map_err(err)
}

#[tauri::command]
pub fn cancel_job(core: State<Core>, id: String) -> Result<Job, String> {
    core.cancel_job(&id).map_err(err)
}

#[tauri::command]
pub fn usage_totals(core: State<Core>) -> Result<UsageTotals, String> {
    core.usage().map_err(err)
}

#[tauri::command]
pub fn get_settings(core: State<Core>) -> Result<Settings, String> {
    core.settings().map_err(err)
}

#[tauri::command]
pub fn save_settings(core: State<Core>, settings: Settings) -> Result<Settings, String> {
    core.save_settings(&settings).map_err(err)
}

#[tauri::command]
pub fn export_catalogue(core: State<Core>, format: ExportFormat, path: String) -> Result<(), String> {
    core.export_catalogue(format, &std::path::PathBuf::from(path)).map_err(err)
}

#[tauri::command]
pub fn data_dir(core: State<Core>) -> String {
    core.paths().root.to_string_lossy().into_owned()
}
