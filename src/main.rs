use ruw::{
    axum::{
        extract::Path,
        http::{
            header::{CACHE_CONTROL, CONTENT_TYPE},
            StatusCode,
        },
        response::{IntoResponse, Response},
        routing::get,
        Json,
    },
    prelude::*,
};
use serde::Serialize;
use std::{
    net::SocketAddr,
    path::{Path as FilePath, PathBuf},
};

mod todo;

use todo::{TodoController, TodoState};

#[derive(Serialize)]
struct HealthResponse {
    status: &'static str,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let _ = tracing_subscriber::fmt()
        .with_target(false)
        .with_level(true)
        .try_init();

    let addr: SocketAddr = std::env::var("RUW_ADDR")
        .unwrap_or_else(|_| "127.0.0.1:3000".to_owned())
        .parse()?;
    let listener = tokio::net::TcpListener::bind(addr).await?;
    let bound_addr = listener.local_addr()?;

    println!("ruw app listening on http://{bound_addr}");

    Api::new(TodoState::default())
        .route("/", get(index))
        .route("/assets/{*path}", get(asset))
        .route("/health", get(health))
        .resource("/todos", TodoController)
        .serve(listener)
        .await?;

    Ok(())
}

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse { status: "ok" })
}

async fn index() -> Response {
    serve_static_file("index.html", false).await
}

async fn asset(Path(path): Path<String>) -> Response {
    if path.contains("..") || path.contains('\\') || path.starts_with('/') {
        return (StatusCode::BAD_REQUEST, "bad asset path").into_response();
    }

    serve_static_file(&format!("assets/{path}"), true).await
}

async fn serve_static_file(relative_path: &str, immutable: bool) -> Response {
    let path = ui_dist_dir().join(relative_path);

    match tokio::fs::read(&path).await {
        Ok(contents) => {
            let cache_control = if immutable {
                "public, max-age=31536000, immutable"
            } else {
                "no-store"
            };

            (
                [
                    (CONTENT_TYPE, content_type(&path)),
                    (CACHE_CONTROL, cache_control),
                ],
                contents,
            )
                .into_response()
        }
        Err(_) => (StatusCode::NOT_FOUND, "not found").into_response(),
    }
}

fn ui_dist_dir() -> PathBuf {
    FilePath::new(env!("CARGO_MANIFEST_DIR")).join("dist")
}

fn content_type(path: &FilePath) -> &'static str {
    match path.extension().and_then(|extension| extension.to_str()) {
        Some("css") => "text/css; charset=utf-8",
        Some("html") => "text/html; charset=utf-8",
        Some("js") => "text/javascript; charset=utf-8",
        Some("svg") => "image/svg+xml",
        Some("webp") => "image/webp",
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("woff2") => "font/woff2",
        _ => "application/octet-stream",
    }
}
