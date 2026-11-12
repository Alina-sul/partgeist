//! Tauri shell: wires the core service into the window and exposes typed commands.

mod commands;
mod state;

use std::sync::Arc;

use tauri::{Emitter, Manager};

/// Event name the UI listens to for job progress. Payload: `Job`.
pub const JOB_EVENT: &str = "job-updated";
/// Streamed reply text while a chat job runs. Payload: `JobDelta`.
pub const DELTA_EVENT: &str = "job-delta";

pub fn run() {
    tracing_subscriber::fmt().with_env_filter("info,partgeist_core=debug").init();

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let job_handle = app.handle().clone();
            let delta_handle = app.handle().clone();
            let listeners = partgeist_core::jobs::Listeners {
                job: Arc::new(move |job: &partgeist_core::models::Job| {
                    if let Err(e) = job_handle.emit(JOB_EVENT, job) {
                        tracing::warn!("emit failed: {e}");
                    }
                }),
                delta: Arc::new(move |delta: &partgeist_core::models::JobDelta| {
                    if let Err(e) = delta_handle.emit(DELTA_EVENT, delta) {
                        tracing::warn!("emit failed: {e}");
                    }
                }),
            };
            let core = state::open_core(listeners)?;
            app.manage(core);
            Ok(())
        })
        .invoke_handler(commands::handler())
        .run(tauri::generate_context!())
        .expect("error while running Partgeist");
}
