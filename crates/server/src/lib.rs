//! HTTP face of Partgeist for phones and browsers.
//!
//! The Tauri window talks to the core over IPC; everything else talks to this server. It
//! mirrors each command as `POST /api/call/<name>` with the same camelCase JSON arguments,
//! accepts photo uploads, streams job events over SSE, serves blueprints and staged photos,
//! and serves the built UI so a phone needs nothing but a URL.
//!
//! No authentication of its own: it binds to loopback and expects Tailscale (or another
//! trusted proxy) in front of it. See `docs/DECISIONS.md`.

mod assets;
mod dispatch;
mod error;
mod events;
mod routes;

use std::net::SocketAddr;
use std::sync::Arc;
use std::thread;

use partgeist_core::Partgeist;

pub use events::EventHub;
pub use routes::router;

/// Loopback only; put Tailscale Serve in front for phones.
pub const DEFAULT_ADDR: &str = "127.0.0.1:7433";
/// Environment variable that overrides [`DEFAULT_ADDR`] (e.g. `0.0.0.0:7433` for the LAN).
pub const LISTEN_ENV: &str = "PARTGEIST_LISTEN";
/// Largest upload request we accept (several phone photos at once).
pub const UPLOAD_MAX_BYTES: usize = 40 * 1024 * 1024;

/// The address to listen on: `PARTGEIST_LISTEN` when set, else [`DEFAULT_ADDR`].
pub fn listen_addr() -> Result<SocketAddr, std::net::AddrParseError> {
    std::env::var(LISTEN_ENV).unwrap_or_else(|_| DEFAULT_ADDR.to_owned()).parse()
}

/// Serves until the process exits. Blocks the current thread.
pub fn serve(core: Arc<Partgeist>, hub: EventHub, addr: SocketAddr) -> std::io::Result<()> {
    let runtime = tokio::runtime::Builder::new_multi_thread().enable_all().build()?;
    runtime.block_on(async {
        let listener = tokio::net::TcpListener::bind(addr).await?;
        tracing::info!("http server on http://{addr}");
        axum::serve(listener, router(core, hub)).await
    })
}

/// Runs [`serve`] on its own thread so a GUI host can keep its main thread.
pub fn spawn(core: Arc<Partgeist>, hub: EventHub, addr: SocketAddr) -> thread::JoinHandle<()> {
    thread::Builder::new()
        .name("partgeist-http".into())
        .spawn(move || {
            if let Err(e) = serve(core, hub, addr) {
                tracing::error!("http server stopped: {e}");
            }
        })
        .expect("spawn http thread")
}
