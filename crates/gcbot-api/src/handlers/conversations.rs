use std::collections::HashMap;

use crate::error::ApiError;
use axum::extract::{Path, Query, State};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::{json, Value};

use crate::middleware::AdminUser;
use crate::state::AppState;

pub async fn list(
    _user: AdminUser,
    State(state): State<AppState>,
    Query(params): Query<HashMap<String, String>>,
) -> Result<Response, ApiError> {
    let account_id = params
        .get("accountId")
        .filter(|s| !s.is_empty())
        .map(|s| s.as_str());
    let limit = params
        .get("limit")
        .and_then(|v| v.parse::<i64>().ok())
        .unwrap_or(50)
        .clamp(1, 200);
    let offset = params
        .get("offset")
        .and_then(|v| v.parse::<i64>().ok())
        .unwrap_or(0)
        .max(0);
    let (conversations, total) = state
        .services
        .list_conversations(account_id, limit, offset)?;
    Ok(Json(json!({ "conversations": conversations, "total": total })).into_response())
}

pub async fn messages(
    _user: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Query(params): Query<HashMap<String, String>>,
) -> Result<Response, ApiError> {
    let limit = params
        .get("limit")
        .and_then(|v| v.parse::<i64>().ok())
        .unwrap_or(50)
        .clamp(1, 200);
    let before = params.get("before").and_then(|v| v.parse::<i64>().ok());
    let messages = state.services.list_messages(id, limit, before)?;
    Ok(Json(json!({ "messages": messages })).into_response())
}

pub async fn send(
    _user: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(body): Json<Value>,
) -> Result<Response, ApiError> {
    let text = body.get("text").and_then(|v| v.as_str()).unwrap_or("");
    let message = state.services.send_message(id, text)?;
    Ok(Json(json!({ "message": message })).into_response())
}

pub async fn read(
    _user: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Response, ApiError> {
    if !state.services.mark_conversation_read(id)? {
        return Err(ApiError::NotFound("会话不存在".into()));
    }
    Ok(Json(json!({ "success": true })).into_response())
}

pub async fn sync_profile(
    _user: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Response, ApiError> {
    let conv = state.services.get_conversation(id)?;
    let buyer_id = conv
        .buyer_id
        .clone()
        .ok_or_else(|| ApiError::BadRequest("会话缺少买家 ID".into()))?;
    let conversation = state
        .services
        .fetch_conversation_profile(id, &conv.account_id, &buyer_id)
        .await?;
    Ok(Json(json!({ "conversation": conversation })).into_response())
}
