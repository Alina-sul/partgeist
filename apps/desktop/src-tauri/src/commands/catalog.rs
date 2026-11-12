use partgeist_core::models::{Category, Crumb, ItemSummary};
use tauri::State;

use crate::state::{err, Core};

#[tauri::command]
pub fn list_categories(core: State<Core>) -> Result<Vec<Category>, String> {
    core.categories().map_err(err)
}

#[tauri::command]
pub fn category_trail(core: State<Core>, id: String) -> Result<Vec<Crumb>, String> {
    core.category_trail(&id).map_err(err)
}

#[tauri::command]
pub fn create_category(
    core: State<Core>,
    parent_id: Option<String>,
    name: String,
) -> Result<Category, String> {
    core.create_category(parent_id.as_deref(), &name).map_err(err)
}

#[tauri::command]
pub fn rename_category(core: State<Core>, id: String, name: String) -> Result<(), String> {
    core.rename_category(&id, &name).map_err(err)
}

#[tauri::command]
pub fn delete_category(core: State<Core>, id: String) -> Result<(), String> {
    core.delete_category(&id).map_err(err)
}

#[tauri::command]
pub fn list_items_in_category(core: State<Core>, id: String) -> Result<Vec<ItemSummary>, String> {
    core.items_in_category(&id).map_err(err)
}

#[tauri::command]
pub fn recent_items(core: State<Core>, limit: Option<usize>) -> Result<Vec<ItemSummary>, String> {
    core.recent_items(limit.unwrap_or(12)).map_err(err)
}

#[tauri::command]
pub fn search_items(core: State<Core>, query: String) -> Result<Vec<ItemSummary>, String> {
    core.search(&query).map_err(err)
}
