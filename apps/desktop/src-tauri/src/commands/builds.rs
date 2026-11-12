use partgeist_core::models::{Build, BuildItem, BuildStatus};
use tauri::State;

use crate::state::{err, Core};

#[tauri::command]
pub fn list_builds(core: State<Core>) -> Result<Vec<Build>, String> {
    core.builds().map_err(err)
}

#[tauri::command]
pub fn get_build(core: State<Core>, id: String) -> Result<Build, String> {
    core.build(&id).map_err(err)
}

#[tauri::command]
pub fn create_build(core: State<Core>, name: String, description: String) -> Result<Build, String> {
    core.create_build(&name, &description).map_err(err)
}

#[tauri::command]
pub fn update_build(
    core: State<Core>,
    id: String,
    name: String,
    description: String,
) -> Result<Build, String> {
    core.update_build(&id, &name, &description).map_err(err)
}

#[tauri::command]
pub fn delete_build(core: State<Core>, id: String) -> Result<(), String> {
    core.delete_build(&id).map_err(err)
}

#[tauri::command]
pub fn set_build_status(core: State<Core>, id: String, status: BuildStatus) -> Result<Build, String> {
    core.set_build_status(&id, status).map_err(err)
}

#[tauri::command]
pub fn list_build_items(core: State<Core>, build_id: String) -> Result<Vec<BuildItem>, String> {
    core.build_items(&build_id).map_err(err)
}

#[tauri::command]
pub fn set_build_item(
    core: State<Core>,
    build_id: String,
    item_id: String,
    quantity: i64,
) -> Result<(), String> {
    core.set_build_item(&build_id, &item_id, quantity).map_err(err)
}
