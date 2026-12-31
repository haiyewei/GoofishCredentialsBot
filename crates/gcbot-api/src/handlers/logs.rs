use std::collections::HashMap;

use crate::error::ApiError;
use axum::extract::{Query, State};
use axum::response::{IntoResponse, Response};
use axum::Json;
use gcbot_observability::{list_log_files, read_log_lines};
use serde_json::json;

use crate::middleware::AdminUser;
use crate::state::AppState;

pub async fn list(
    _user: AdminUser,
    State(state): State<AppState>,
    Query(params): Query<HashMap<String, String>>,
) -> Result<Response, ApiError> {
    let log_dir = &state.config.log_dir;
    let files = list_log_files(log_dir);
    let file = params
        .get("file")
        .filter(|s| !s.is_empty())
        .map(|s| s.as_str());
    let level = params
        .get("level")
        .filter(|s| !s.is_empty())
        .map(|s| s.as_str());
    let keyword = params
        .get("keyword")
        .filter(|s| !s.is_empty())
        .map(|s| s.as_str());
    let limit = params
        .get("limit")
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(500)
        .clamp(1, 5000);
    let lines = match read_log_lines(log_dir, file, level, keyword, limit) {
        Ok(lines) => lines,
        Err(e) if e == "暂无日志文件" => Vec::new(),
        Err(e) => return Err(ApiError::BadRequest(e)),
    };
    Ok(Json(json!({ "files": files, "lines": lines })).into_response())
}
