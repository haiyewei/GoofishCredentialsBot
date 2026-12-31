pub mod accounts;
pub mod auth;
pub mod autoreply;
pub mod autosell;
pub mod conversations;
pub mod logs;
pub mod orders;
pub mod system;
pub mod workflows;
pub mod ws;

use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::json;

pub async fn healthz() -> Response {
    Json(json!({ "status": "ok" })).into_response()
}
