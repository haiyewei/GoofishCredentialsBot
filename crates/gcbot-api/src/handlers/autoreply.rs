use std::collections::HashMap;

use crate::error::ApiError;
use axum::extract::{Path, Query, State};
use axum::response::{IntoResponse, Response};
use axum::Json;
use gcbot_core::ids::now_ms;
use gcbot_core::models::AutoReplyRule;
use serde_json::{json, Value};

use crate::middleware::AdminUser;
use crate::state::AppState;

fn parse_rule(body: &Value, existing: Option<&AutoReplyRule>) -> AutoReplyRule {
    let account_id = match body.get("accountId") {
        Some(Value::Null) => None,
        Some(Value::String(s)) if !s.is_empty() => Some(s.clone()),
        None => existing.and_then(|r| r.account_id.clone()),
        _ => existing.and_then(|r| r.account_id.clone()),
    };
    AutoReplyRule {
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
        match_type: body
            .get("matchType")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            .or_else(|| existing.map(|r| r.match_type.clone()))
            .unwrap_or_else(|| "contains".into()),
        match_pattern: body
            .get("matchPattern")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            .or_else(|| existing.map(|r| r.match_pattern.clone()))
            .unwrap_or_default(),
        reply_content: match body.get("replyContent") {
            Some(Value::Null) => None,
            Some(Value::String(s)) => Some(s.clone()),
            _ => existing.and_then(|r| r.reply_content.clone()),
        },
        exclude_match: body
            .get("excludeMatch")
            .and_then(|v| v.as_bool())
            .or_else(|| existing.map(|r| r.exclude_match))
            .unwrap_or(false),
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
    let rules = state.services.db.list_autoreply_rules(account_id)?;
    Ok(Json(json!({ "rules": rules })).into_response())
}

pub async fn create(
    _user: AdminUser,
    State(state): State<AppState>,
    Json(body): Json<Value>,
) -> Result<Response, ApiError> {
    let rule = parse_rule(&body, None);
    let valid_types = ["exact", "contains", "regex", "ai"];
    if !valid_types.contains(&rule.match_type.as_str()) {
        return Err(ApiError::BadRequest(
            "matchType 必须是 exact/contains/regex/ai".into(),
        ));
    }
    let created = state.services.db.insert_autoreply_rule(&rule, now_ms())?;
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
        .get_autoreply_rule(id)?
        .ok_or_else(|| ApiError::NotFound("规则不存在".into()))?;
    let rule = parse_rule(&body, Some(&existing));
    let updated = state
        .services
        .db
        .update_autoreply_rule(id, &rule, now_ms())?
        .ok_or_else(|| ApiError::NotFound("规则不存在".into()))?;
    Ok(Json(json!({ "rule": updated })).into_response())
}

pub async fn delete(
    _user: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Response, ApiError> {
    if !state.services.db.delete_autoreply_rule(id)? {
        return Err(ApiError::NotFound("规则不存在".into()));
    }
    Ok(Json(json!({ "success": true })).into_response())
}
