use std::collections::HashMap;

use crate::error::ApiError;
use axum::extract::{Path, Query, State};
use axum::response::{IntoResponse, Response};
use axum::Json;
use gcbot_core::ids::now_ms;
use gcbot_core::models::AutoSellRule;
use serde_json::{json, Value};

use crate::middleware::AdminUser;
use crate::state::AppState;

fn parse_rule(body: &Value, existing: Option<&AutoSellRule>) -> AutoSellRule {
    let account_id = match body.get("accountId") {
        Some(Value::Null) => None,
        Some(Value::String(s)) if !s.is_empty() => Some(s.clone()),
        None => existing.and_then(|r| r.account_id.clone()),
        _ => existing.and_then(|r| r.account_id.clone()),
    };
    let api_config = match body.get("apiConfig") {
        Some(Value::Null) => None,
        Some(v) if v.is_object() => Some(v.clone()),
        _ => existing.and_then(|r| r.api_config.clone()),
    };
    AutoSellRule {
        id: existing.map(|r| r.id).unwrap_or(0),
        account_id,
        name: body
            .get("name")
            .and_then(|v| v.as_str())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .or_else(|| existing.map(|r| r.name.clone()))
            .unwrap_or_else(|| "未命名规则".into()),
        enabled: body
            .get("enabled")
            .and_then(|v| v.as_bool())
            .or_else(|| existing.map(|r| r.enabled))
            .unwrap_or(true),
        priority: body
            .get("priority")
            .and_then(|v| v.as_i64())
            .map(|n| n as i32)
            .or_else(|| existing.map(|r| r.priority))
            .unwrap_or(100),
        item_id: match body.get("itemId") {
            Some(Value::Null) => None,
            Some(Value::String(s)) => Some(s.clone()).filter(|s| !s.is_empty()),
            None => existing.and_then(|r| r.item_id.clone()),
            _ => existing.and_then(|r| r.item_id.clone()),
        },
        trigger_on: body
            .get("triggerOn")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            .or_else(|| existing.map(|r| r.trigger_on.clone()))
            .unwrap_or_else(|| "paid".into()),
        delivery_type: body
            .get("deliveryType")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            .or_else(|| existing.map(|r| r.delivery_type.clone()))
            .unwrap_or_else(|| "fixed".into()),
        delivery_content: match body.get("deliveryContent") {
            Some(Value::Null) => None,
            Some(Value::String(s)) => Some(s.clone()),
            _ => existing.and_then(|r| r.delivery_content.clone()),
        },
        api_config,
        workflow_id: match body.get("workflowId") {
            Some(Value::Null) => None,
            Some(v) => v.as_i64().or_else(|| existing.and_then(|r| r.workflow_id)),
            None => existing.and_then(|r| r.workflow_id),
        },
        created_at: existing.map(|r| r.created_at).unwrap_or(0),
        updated_at: existing.map(|r| r.updated_at).unwrap_or(0),
    }
}

pub async fn list(
    _user: AdminUser,
    State(state): State<AppState>,
    Query(params): Query<HashMap<String, String>>,
) -> Result<Response, ApiError> {
    let account_id = params
        .get("accountId")
        .filter(|s| !s.is_empty())
        .map(|s| s.as_str());
    let rules = state.services.db.list_autosell_rules(account_id)?;
    let mut out = Vec::new();
    for rule in rules {
        let stats = state.services.db.stock_stats(rule.id)?;
        let mut value =
            serde_json::to_value(&rule).map_err(|e| ApiError::Internal(e.to_string()))?;
        if let Some(obj) = value.as_object_mut() {
            obj.insert(
                "stockStats".into(),
                serde_json::to_value(stats).unwrap_or(Value::Null),
            );
        }
        out.push(value);
    }
    Ok(Json(json!({ "rules": out })).into_response())
}

pub async fn get(
    _user: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Response, ApiError> {
    let rule = state
        .services
        .db
        .get_autosell_rule(id)?
        .ok_or_else(|| ApiError::NotFound("规则不存在".into()))?;
    Ok(Json(json!({ "rule": rule })).into_response())
}

pub async fn create(
    _user: AdminUser,
    State(state): State<AppState>,
    Json(body): Json<Value>,
) -> Result<Response, ApiError> {
    let rule = parse_rule(&body, None);
    if !["paid", "confirmed"].contains(&rule.trigger_on.as_str()) {
        return Err(ApiError::BadRequest(
            "triggerOn 必须是 paid/confirmed".into(),
        ));
    }
    if !["fixed", "stock", "api"].contains(&rule.delivery_type.as_str()) {
        return Err(ApiError::BadRequest(
            "deliveryType 必须是 fixed/stock/api".into(),
        ));
    }
    let created = state.services.db.insert_autosell_rule(&rule, now_ms())?;
    Ok(Json(json!({ "rule": created })).into_response())
}

pub async fn update(
    _user: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(body): Json<Value>,
) -> Result<Response, ApiError> {
    let existing = state
        .services
        .db
        .get_autosell_rule(id)?
        .ok_or_else(|| ApiError::NotFound("规则不存在".into()))?;
    let rule = parse_rule(&body, Some(&existing));
    if !["paid", "confirmed"].contains(&rule.trigger_on.as_str()) {
        return Err(ApiError::BadRequest(
            "triggerOn 必须是 paid/confirmed".into(),
        ));
    }
    if !["fixed", "stock", "api"].contains(&rule.delivery_type.as_str()) {
        return Err(ApiError::BadRequest(
            "deliveryType 必须是 fixed/stock/api".into(),
        ));
    }
    let updated = state
        .services
        .db
        .update_autosell_rule(id, &rule, now_ms())?
        .ok_or_else(|| ApiError::NotFound("规则不存在".into()))?;
    Ok(Json(json!({ "rule": updated })).into_response())
}

pub async fn delete(
    _user: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Response, ApiError> {
    if !state.services.db.delete_autosell_rule(id)? {
        return Err(ApiError::NotFound("规则不存在".into()));
    }
    Ok(Json(json!({ "success": true })).into_response())
}

pub async fn stock_list(
    _user: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Query(params): Query<HashMap<String, String>>,
) -> Result<Response, ApiError> {
    state
        .services
        .db
        .get_autosell_rule(id)?
        .ok_or_else(|| ApiError::NotFound("规则不存在".into()))?;
    let status = params
        .get("status")
        .filter(|s| !s.is_empty())
        .map(|s| s.as_str());
    let items = state.services.db.list_stock(id, status)?;
    let stats = state.services.db.stock_stats(id)?;
    Ok(Json(json!({ "items": items, "stats": stats })).into_response())
}

pub async fn stock_add(
    _user: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(body): Json<Value>,
) -> Result<Response, ApiError> {
    state
        .services
        .db
        .get_autosell_rule(id)?
        .ok_or_else(|| ApiError::NotFound("规则不存在".into()))?;
    let contents: Vec<String> = match body.get("contents") {
        Some(Value::Array(arr)) => arr
            .iter()
            .filter_map(|v| v.as_str().map(|s| s.to_string()))
            .collect(),
        Some(Value::String(s)) => s
            .lines()
            .map(|l| l.trim().to_string())
            .filter(|l| !l.is_empty())
            .collect(),
        _ => Vec::new(),
    };
    if contents.is_empty() {
        return Err(ApiError::BadRequest("库存内容不能为空".into()));
    }
    let added = state.services.db.add_stock_items(id, &contents, now_ms())?;
    let stats = state.services.db.stock_stats(id)?;
    Ok(Json(json!({ "added": added, "stats": stats })).into_response())
}

pub async fn stock_delete(
    _user: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Response, ApiError> {
    if !state.services.db.delete_stock_item(id)? {
        return Err(ApiError::NotFound("库存条目不存在".into()));
    }
    Ok(Json(json!({ "success": true })).into_response())
}

pub async fn logs(
    _user: AdminUser,
    State(state): State<AppState>,
    Query(params): Query<HashMap<String, String>>,
) -> Result<Response, ApiError> {
    let limit = params
        .get("limit")
        .and_then(|v| v.parse::<i64>().ok())
        .unwrap_or(50)
        .clamp(1, 200);
    let offset = params
        .get("offset")
        .and_then(|v| v.parse::<i64>().ok())
        .unwrap_or(0)
        .clamp(0, 10_000);
    let logs = state.services.db.list_delivery_logs(limit, offset)?;
    Ok(Json(json!({ "logs": logs })).into_response())
}

pub async fn stock_clear(
    _user: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Query(params): Query<HashMap<String, String>>,
) -> Result<Response, ApiError> {
    state
        .services
        .db
        .get_autosell_rule(id)?
        .ok_or_else(|| ApiError::NotFound("规则不存在".into()))?;
    let only_used = params
        .get("onlyUsed")
        .map(|v| v == "true" || v == "1")
        .unwrap_or(false);
    let cleared = state.services.db.clear_stock(id, only_used)?;
    let stats = state.services.db.stock_stats(id)?;
    Ok(Json(json!({ "cleared": cleared, "stats": stats })).into_response())
}
