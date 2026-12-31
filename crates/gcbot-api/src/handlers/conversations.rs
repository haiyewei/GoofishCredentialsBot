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

pub async fn create(
    _user: AdminUser,
    State(state): State<AppState>,
    Json(body): Json<Value>,
) -> Result<Response, ApiError> {
    let account_id = body.get("accountId").and_then(|v| v.as_str()).unwrap_or("");
    let buyer_id = body.get("buyerId").and_then(|v| v.as_str()).unwrap_or("");
    let item_id = body
        .get("itemId")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let text = body
        .get("text")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let (conversation, message) = state
        .services
        .start_conversation(account_id, buyer_id, item_id, text)
        .await?;
    Ok(Json(json!({ "conversation": conversation, "message": message })).into_response())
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

pub async fn sync_history(
    _user: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Response, ApiError> {
    let (conversation, synced) = state.services.sync_conversation_history(id).await?;
    Ok(Json(json!({ "conversation": conversation, "synced": synced })).into_response())
}

pub async fn send_image(
    _user: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(body): Json<Value>,
) -> Result<Response, ApiError> {
    use base64::Engine;
    const MAX_IMAGE_BYTES: usize = 10 * 1024 * 1024;
    let data_url = body
        .get("dataUrl")
        .or_else(|| body.get("imageBase64"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim();
    if data_url.is_empty() {
        return Err(ApiError::BadRequest("缺少图片数据".into()));
    }
    let (mime_from_url, raw_base64) = if let Some(rest) = data_url.strip_prefix("data:") {
        let (meta, data) = rest
            .split_once(',')
            .ok_or_else(|| ApiError::BadRequest("图片 data URL 格式无效".into()))?;
        let mime = meta.split(';').next().unwrap_or("image/png").trim();
        (Some(mime.to_string()), data)
    } else {
        (None, data_url)
    };
    let filename = body
        .get("filename")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("image.png");
    let guessed = mime_guess::from_path(filename).first_raw();
    let mime = mime_from_url
        .filter(|m| m.starts_with("image/"))
        .or_else(|| {
            guessed
                .filter(|m| m.starts_with("image/"))
                .map(str::to_string)
        })
        .unwrap_or_else(|| "image/png".to_string());
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(raw_base64.trim())
        .map_err(|_| ApiError::BadRequest("图片 base64 解码失败".into()))?;
    if bytes.is_empty() {
        return Err(ApiError::BadRequest("图片内容不能为空".into()));
    }
    if bytes.len() > MAX_IMAGE_BYTES {
        return Err(ApiError::BadRequest("图片不能超过 10MB".into()));
    }
    let message = state
        .services
        .send_image_message(id, bytes, filename, &mime)
        .await?;
    Ok(Json(json!({ "message": message })).into_response())
}
