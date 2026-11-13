//! One file per concern; every command is a thin call into `Partgeist`.

mod builds;
mod catalog;
mod items;
mod photos;
mod system;

use tauri::ipc::Invoke;

pub fn handler() -> impl Fn(Invoke<tauri::Wry>) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
        catalog::list_categories,
        catalog::category_trail,
        catalog::create_category,
        catalog::rename_category,
        catalog::delete_category,
        catalog::list_items_in_category,
        catalog::recent_items,
        catalog::search_items,
        items::get_item,
        items::update_item,
        items::adjust_count,
        items::delete_item,
        items::list_notes,
        items::add_note,
        items::update_note,
        items::delete_note,
        items::list_chat,
        items::send_chat,
        items::clear_chat,
        items::request_deep_dive,
        items::builds_using_item,
        photos::import_photo,
        photos::start_analysis,
        photos::resolve_analysis,
        photos::request_sketch,
        photos::request_translation,
        photos::request_missing_translations,
        photos::discard_photo,
        photos::reidentify,
        photos::request_rewrite,
        photos::category_for_path,
        photos::ask_catalogue,
        builds::list_builds,
        builds::get_build,
        builds::create_build,
        builds::update_build,
        builds::delete_build,
        builds::list_build_items,
        builds::set_build_item,
        builds::set_build_status,
        system::get_job,
        system::recent_jobs,
        system::retry_job,
        system::cancel_job,
        system::usage_totals,
        system::get_settings,
        system::save_settings,
        system::data_dir,
        system::export_catalogue,
    ]
}
