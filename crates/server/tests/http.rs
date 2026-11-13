//! Drives the router in-process: command mirror, upload staging, file-serving guard.

use std::sync::Arc;

use axum::body::Body;
use axum::http::{header, Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use partgeist_core::paths::Paths;
use partgeist_core::Partgeist;
use partgeist_server::{router, EventHub};
use tower::ServiceExt;

fn app() -> (Router, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::at(dir.path()).unwrap();
    let core = Arc::new(Partgeist::open_without_worker(paths).unwrap());
    (router(core, EventHub::new()), dir)
}

async fn body_string(res: axum::response::Response) -> String {
    String::from_utf8(res.into_body().collect().await.unwrap().to_bytes().to_vec()).unwrap()
}

fn post_json(path: &str, json: &str) -> Request<Body> {
    Request::post(path)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(json.to_owned()))
        .unwrap()
}

#[tokio::test]
async fn commands_round_trip_like_ipc() {
    let (app, _dir) = app();

    let res = app
        .clone()
        .oneshot(post_json("/api/call/create_build", r#"{"name":"amp","description":""}"#))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let build: serde_json::Value = serde_json::from_str(&body_string(res).await).unwrap();
    assert_eq!(build["name"], "amp");

    // No body at all is fine for argument-less commands.
    let res = app
        .clone()
        .oneshot(Request::post("/api/call/list_builds").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let builds: Vec<serde_json::Value> = serde_json::from_str(&body_string(res).await).unwrap();
    assert_eq!(builds.len(), 1);

    let res = app.clone().oneshot(post_json("/api/call/get_item", r#"{"id":"nope"}"#)).await.unwrap();
    assert_eq!(res.status(), StatusCode::NOT_FOUND);

    let res = app.clone().oneshot(post_json("/api/call/get_item", r#"{"wrong":"shape"}"#)).await.unwrap();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);

    let res = app.oneshot(post_json("/api/call/no_such_command", "{}")).await.unwrap();
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn upload_stages_photos_and_serves_them_back() {
    let (app, dir) = app();
    let mut png = Vec::new();
    image::RgbImage::from_pixel(8, 8, image::Rgb([200, 30, 30]))
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .unwrap();

    let boundary = "pgtest";
    let mut body = Vec::new();
    body.extend_from_slice(
        format!("--{boundary}\r\nContent-Disposition: form-data; name=\"photo\"; filename=\"a.png\"\r\nContent-Type: image/png\r\n\r\n")
            .as_bytes(),
    );
    body.extend_from_slice(&png);
    body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    let req = Request::post("/api/photos")
        .header(header::CONTENT_TYPE, format!("multipart/form-data; boundary={boundary}"))
        .body(Body::from(body))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let staged: Vec<String> = serde_json::from_str(&body_string(res).await).unwrap();
    assert_eq!(staged.len(), 1);
    assert!(staged[0].starts_with(dir.path().join("photos").to_str().unwrap()));

    let res = app
        .clone()
        .oneshot(Request::get(format!("/files?path={}", staged[0])).body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(res.headers()[header::CONTENT_TYPE], "image/jpeg");

    // Anything outside images/ and photos/ is invisible, even though it exists.
    let db = dir.path().join("partgeist.db");
    let res = app
        .oneshot(Request::get(format!("/files?path={}", db.display())).body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
}
