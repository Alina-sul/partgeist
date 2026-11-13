//! The built Svelte UI, embedded at compile time so one binary serves the phone.
//!
//! `apps/desktop/dist` must exist when this crate compiles (`pnpm build`, or the placeholder
//! CI writes); Tauri has the same requirement.

use axum::body::Body;
use axum::http::{header, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use include_dir::{include_dir, Dir};

static DIST: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/../../apps/desktop/dist");

/// Serves a UI file; unknown paths fall back to `index.html` (the router is hash-based).
pub async fn serve(uri: Uri) -> Response {
    let path = uri.path().trim_start_matches('/');
    let file = DIST.get_file(path).or_else(|| DIST.get_file("index.html"));
    match file {
        Some(f) => {
            let mime = mime_guess::from_path(f.path()).first_or_octet_stream();
            ([(header::CONTENT_TYPE, mime.as_ref())], Body::from(f.contents())).into_response()
        }
        None => (StatusCode::NOT_FOUND, "ui not built").into_response(),
    }
}
