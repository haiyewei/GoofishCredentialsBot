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
    let status = params
        .get("status")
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
    let (orders, total) = state
        .services
        .list_orders(account_id, status, limit, offset)?;
    Ok(
        Json(json!({ "orders": orders, "total": total, "limit": limit, "offset": offset }))
            .into_response(),
    )
}

pub async fn get(
    _user: AdminUser,
    State(state): State<AppState>,
    Path(order_id): Path<String>,
) -> Result<Response, ApiError> {
    let order = state.services.get_order(&order_id)?;
    Ok(Json(json!({ "order": order })).into_response())
}

pub async fn refresh(
    _user: AdminUser,
    State(state): State<AppState>,
    Path(order_id): Path<String>,
) -> Result<Response, ApiError> {
    let order = state.services.refresh_order(&order_id).await?;
    Ok(Json(json!({ "order": order })).into_response())
}

pub async fn ship(
    _user: AdminUser,
    State(state): State<AppState>,
    Path(order_id): Path<String>,
    Json(body): Json<Value>,
) -> Result<Response, ApiError> {
    let mode = body.get("mode").and_then(|v| v.as_str());
    state.services.ship_order(&order_id, mode).await?;
    Ok(Json(json!({ "success": true })).into_response())
}
