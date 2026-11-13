//! URL layout. Everything under `/api` is JSON or SSE; `/files` serves data-dir images; the
//! rest is the embedded UI.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use axum::body::Body;
use axum::extract::{DefaultBodyLimit, Multipart, Path as UrlPath, Query, State};
use axum::http::header;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use partgeist_core::models::ExportFormat;
use partgeist_core::Partgeist;
use serde::Deserialize;
use serde_json::Value;

use crate::error::{ApiError, ApiResult};
use crate::events::EventHub;
use crate::{assets, dispatch, UPLOAD_MAX_BYTES};

#[derive(Clone)]
struct AppState {
    core: Arc<Partgeist>,
    hub: EventHub,
}

pub fn router(core: Arc<Partgeist>, hub: EventHub) -> Router {
    Router::new()
        .route("/api/call/{name}", post(call))
        .route("/api/photos", post(upload_photos).layer(DefaultBodyLimit::max(UPLOAD_MAX_BYTES)))
        .route("/api/events", get(events))
        .route("/api/export", get(export))
        .route("/files", get(file))
        .fallback(assets::serve)
        .with_state(AppState { core, hub })
}

/// Mirror of a Tauri command: body = its arguments object (may be empty), reply = its result.
async fn call(
    State(app): State<AppState>,
    UrlPath(name): UrlPath<String>,
    body: Option<Json<Value>>,
) -> ApiResult<Json<Value>> {
    let args = body.map(|Json(v)| v).unwrap_or(Value::Object(Default::default()));
    let core = app.core;
    tokio::task::spawn_blocking(move || dispatch::call(&core, &name, args))
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .map(Json)
}

/// Stages every uploaded image like a dropped file; replies with the staged paths in order.
async fn upload_photos(State(app): State<AppState>, mut form: Multipart) -> ApiResult<Json<Vec<String>>> {
    let mut staged = Vec::new();
    while let Some(field) = form.next_field().await.map_err(|e| ApiError::bad_request(e.to_string()))? {
        let bytes = field.bytes().await.map_err(|e| ApiError::bad_request(e.to_string()))?;
        let core = Arc::clone(&app.core);
        let path = tokio::task::spawn_blocking(move || core.import_photo_bytes(&bytes))
            .await
            .map_err(|e| ApiError::internal(e.to_string()))??;
        staged.push(path);
    }
    if staged.is_empty() {
        return Err(ApiError::bad_request("no photos in upload"));
    }
    Ok(Json(staged))
}

async fn events(State(app): State<AppState>) -> impl IntoResponse {
    app.hub.sse()
}

#[derive(Deserialize)]
struct ExportQuery {
    format: ExportFormat,
}

/// Browser-side export: the file is written to a temp path on the Mac and streamed back.
async fn export(State(app): State<AppState>, Query(q): Query<ExportQuery>) -> ApiResult<Response> {
    let ext = match q.format {
        ExportFormat::Json => "json",
        ExportFormat::Csv => "csv",
    };
    let path = std::env::temp_dir().join(format!("partgeist-export.{ext}"));
    let core = app.core;
    let out = path.clone();
    tokio::task::spawn_blocking(move || core.export_catalogue(q.format, &out))
        .await
        .map_err(|e| ApiError::internal(e.to_string()))??;
    let bytes = tokio::fs::read(&path).await.map_err(|e| ApiError::internal(e.to_string()))?;
    let _ = tokio::fs::remove_file(&path).await;
    Ok((
        [
            (header::CONTENT_TYPE, mime_guess::from_ext(ext).first_or_octet_stream().to_string()),
            (header::CONTENT_DISPOSITION, format!("attachment; filename=\"partgeist.{ext}\"")),
        ],
        Body::from(bytes),
    )
        .into_response())
}

#[derive(Deserialize)]
struct FileQuery {
    path: String,
}

/// Blueprints and staged photos. Only files inside the data dir's `images/` or `photos/`.
async fn file(State(app): State<AppState>, Query(q): Query<FileQuery>) -> ApiResult<Response> {
    let paths = app.core.paths();
    let requested = PathBuf::from(&q.path);
    if !is_inside(&requested, &[paths.images_dir(), paths.photos_dir()]) {
        return Err(ApiError::not_found("not a catalogue file"));
    }
    let bytes = tokio::fs::read(&requested).await.map_err(|_| ApiError::not_found("file not found"))?;
    let mime = mime_guess::from_path(&requested).first_or_octet_stream();
    Ok(([(header::CONTENT_TYPE, mime.as_ref())], Body::from(bytes)).into_response())
}

/// True when `path` resolves to a file under one of `roots` (symlinks and `..` resolved).
fn is_inside(path: &Path, roots: &[PathBuf]) -> bool {
    let Ok(real) = path.canonicalize() else { return false };
    roots.iter().filter_map(|r| r.canonicalize().ok()).any(|root| real.starts_with(&root) && real != root)
}
