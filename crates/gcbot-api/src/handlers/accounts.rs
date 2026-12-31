use std::collections::HashMap;

use crate::error::ApiError;
use axum::extract::{Path, Query, State};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::{json, Value};

use crate::middleware::AdminUser;
use crate::state::AppState;

pub async fn list(_user: AdminUser, State(state): State<AppState>) -> Result<Response, ApiError> {
    let accounts = state.services.list_accounts()?;
    Ok(Json(json!({ "accounts": accounts })).into_response())
}

pub async fn get(
    _user: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Response, ApiError> {
    let account = state
        .services
        .get_account_view(&id)?
        .ok_or_else(|| ApiError::NotFound("账号不存在".into()))?;
    Ok(Json(json!({ "account": account })).into_response())
}

pub async fn create(
    _user: AdminUser,
    State(state): State<AppState>,
    Json(body): Json<Value>,
) -> Result<Response, ApiError> {
    let name = body.get("name").and_then(|v| v.as_str()).unwrap_or("");
    let cookies = body.get("cookies").and_then(|v| v.as_str()).unwrap_or("");
    let remark = body.get("remark").and_then(|v| v.as_str());
    let enabled = body.get("enabled").and_then(|v| v.as_bool());
    let account = state
        .services
        .create_account(name, cookies, remark, enabled)?;
    Ok(Json(json!({ "account": account })).into_response())
}

pub async fn update(
    _user: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> Result<Response, ApiError> {
    let name = body.get("name").and_then(|v| v.as_str());
    let cookies = body.get("cookies").and_then(|v| v.as_str());
    let remark = body.get("remark").and_then(|v| v.as_str());
    let enabled = body.get("enabled").and_then(|v| v.as_bool());
    let account = state
        .services
        .update_account(&id, name, cookies, remark, enabled)?
        .ok_or_else(|| ApiError::NotFound("账号不存在".into()))?;
    Ok(Json(json!({ "account": account })).into_response())
}

pub async fn delete(
    _user: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Response, ApiError> {
    if !state.services.delete_account(&id)? {
        return Err(ApiError::NotFound("账号不存在".into()));
    }
    Ok(Json(json!({ "success": true })).into_response())
}

pub async fn connect(
    _user: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Response, ApiError> {
    state.services.connect_account(&id).await?;
    Ok(Json(json!({ "success": true })).into_response())
}

pub async fn disconnect(
    _user: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Response, ApiError> {
    state.services.disconnect_account(&id)?;
    Ok(Json(json!({ "success": true })).into_response())
}

pub async fn restart(
    _user: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Response, ApiError> {
    state.services.restart_account(&id).await?;
    Ok(Json(json!({ "success": true })).into_response())
}

pub async fn goods(
    _user: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(params): Query<HashMap<String, String>>,
) -> Result<Response, ApiError> {
    let page = params
        .get("page")
        .and_then(|v| v.parse::<i64>().ok())
        .unwrap_or(1)
        .max(1);
    let page_size = params
        .get("pageSize")
        .and_then(|v| v.parse::<i64>().ok())
        .unwrap_or(20)
        .clamp(1, 100);
    let data = state.services.fetch_goods(&id, page, page_size).await?;
    Ok(Json(json!({ "goods": data })).into_response())
}

pub async fn qr_start(
    _user: AdminUser,
    State(state): State<AppState>,
    Json(body): Json<Value>,
) -> Result<Response, ApiError> {
    let name = body.get("name").and_then(|v| v.as_str());
    let data = state.services.start_qr_login(name).await?;
    Ok(Json(data).into_response())
}

pub async fn qr_poll(
    _user: AdminUser,
    State(state): State<AppState>,
    Path(session_id): Path<String>,
    Query(params): Query<HashMap<String, String>>,
) -> Result<Response, ApiError> {
    let name = params.get("name").map(|s| s.as_str());
    let data = state.services.poll_qr_login(&session_id, name).await?;
    Ok(Json(data).into_response())
}

pub async fn refresh_profile(
    _user: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Response, ApiError> {
    let account = state.services.refresh_account_profile(&id).await?;
    Ok(Json(json!({ "account": account })).into_response())
}
