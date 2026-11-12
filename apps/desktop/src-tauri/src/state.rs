use std::sync::Arc;

use partgeist_core::jobs::Listeners;
use partgeist_core::paths::Paths;
use partgeist_core::Partgeist;

/// Shared core service, managed by Tauri.
pub type Core = Arc<Partgeist>;

pub fn open_core(listeners: Listeners) -> Result<Core, Box<dyn std::error::Error>> {
    let paths = Paths::default_root()?;
    tracing::info!("data dir: {}", paths.root.display());
    Ok(Arc::new(Partgeist::open(paths, listeners)?))
}

/// Commands return `Result<T, String>`; Tauri serialises the string for the UI.
pub fn err(e: partgeist_core::Error) -> String {
    e.to_string()
}
