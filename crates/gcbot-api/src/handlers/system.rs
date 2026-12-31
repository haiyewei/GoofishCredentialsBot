use crate::error::ApiError;
use axum::extract::State;
use axum::response::{IntoResponse, Response};
use axum::Json;
use gcbot_core::ids::now_ms;
use serde_json::{json, Value};

use crate::middleware::AdminUser;
use crate::state::AppState;

pub async fn get_settings(
    _user: AdminUser,
    State(state): State<AppState>,
) -> Result<Response, ApiError> {
    let view = state.services.get_settings_view()?;
    Ok(Json(json!({ "settings": view })).into_response())
}

pub async fn patch_settings(
    user: AdminUser,
    State(state): State<AppState>,
    Json(body): Json<Value>,
) -> Result<Response, ApiError> {
    let view = state.services.update_settings(&body, Some(user.user_id))?;
    let _ = state.services.db.add_audit(
        Some(user.user_id),
        "settings.update",
        Some("settings"),
        None,
        None,
        None,
        now_ms(),
    );
    Ok(Json(json!({ "settings": view })).into_response())
}

pub async fn dashboard(
    _user: AdminUser,
    State(state): State<AppState>,
) -> Result<Response, ApiError> {
    let stats = state.services.dashboard_stats()?;
    Ok(Json(stats).into_response())
}

pub async fn test_ai(
    _user: AdminUser,
    State(state): State<AppState>,
) -> Result<Response, ApiError> {
    match state.services.test_ai_connection().await {
        Ok(()) => Ok(Json(json!({ "success": true })).into_response()),
        Err(e) => Err(ApiError::BadRequest(e)),
    }
}
