use partgeist_core::models::{Build, ChatMessage, ImageRecord, Item, ItemDraft, Job, Note, NoteSource};
use serde::Serialize;
use tauri::State;

use crate::state::{err, Core};

#[tauri::command]
pub fn get_item(core: State<Core>, id: String) -> Result<Item, String> {
    core.item(&id).map_err(err)
}

#[tauri::command]
pub fn update_item(core: State<Core>, id: String, draft: ItemDraft) -> Result<Item, String> {
    core.update_item(&id, &draft).map_err(err)
}

#[tauri::command]
pub fn adjust_count(core: State<Core>, id: String, delta: i64) -> Result<Item, String> {
    core.adjust_count(&id, delta).map_err(err)
}

#[tauri::command]
pub fn delete_item(core: State<Core>, id: String) -> Result<(), String> {
    core.delete_item(&id).map_err(err)
}

#[tauri::command]
pub fn add_item_photo(core: State<Core>, item_id: String, path: String) -> Result<ImageRecord, String> {
    core.add_item_photo(&item_id, &std::path::PathBuf::from(path)).map_err(err)
}

#[tauri::command]
pub fn list_item_images(core: State<Core>, item_id: String) -> Result<Vec<ImageRecord>, String> {
    core.item_images(&item_id).map_err(err)
}

#[tauri::command]
pub fn set_primary_image(core: State<Core>, item_id: String, image_id: String) -> Result<(), String> {
    core.set_primary_image(&item_id, &image_id).map_err(err)
}

#[tauri::command]
pub fn list_notes(core: State<Core>, item_id: String) -> Result<Vec<Note>, String> {
    core.notes(&item_id).map_err(err)
}

#[tauri::command]
pub fn add_note(
    core: State<Core>,
    item_id: String,
    body: String,
    source: NoteSource,
) -> Result<Note, String> {
    core.add_note(&item_id, &body, source).map_err(err)
}

#[tauri::command]
pub fn update_note(core: State<Core>, id: String, body: String) -> Result<(), String> {
    core.update_note(&id, &body).map_err(err)
}

#[tauri::command]
pub fn delete_note(core: State<Core>, id: String) -> Result<(), String> {
    core.delete_note(&id).map_err(err)
}

#[tauri::command]
pub fn list_chat(core: State<Core>, item_id: String) -> Result<Vec<ChatMessage>, String> {
    core.chat_messages(&item_id).map_err(err)
}

#[tauri::command]
pub fn send_chat(core: State<Core>, item_id: String, text: String) -> Result<Job, String> {
    core.send_chat(&item_id, &text).map_err(err)
}

#[tauri::command]
pub fn clear_chat(core: State<Core>, item_id: String) -> Result<(), String> {
    core.clear_chat(&item_id).map_err(err)
}

#[tauri::command]
pub fn request_deep_dive(core: State<Core>, item_id: String) -> Result<Job, String> {
    core.request_deep_dive(&item_id).map_err(err)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildUsage {
    pub build: Build,
    pub quantity: i64,
}

#[tauri::command]
pub fn builds_using_item(core: State<Core>, item_id: String) -> Result<Vec<BuildUsage>, String> {
    Ok(core
        .builds_using_item(&item_id)
        .map_err(err)?
        .into_iter()
        .map(|(build, quantity)| BuildUsage { build, quantity })
        .collect())
}
