use std::collections::HashMap;

use crate::error::ApiError;
use axum::extract::{Path, Query, State};
use axum::response::{IntoResponse, Response};
use axum::Json;
use gcbot_core::ids::now_ms;
use gcbot_core::models::WorkflowDefinition;
use serde_json::{json, Value};

use crate::middleware::AdminUser;
use crate::state::AppState;

pub fn validate_definition(def: &WorkflowDefinition) -> Vec<String> {
    let mut errors = Vec::new();
    let valid_types = [
        "trigger",
        "condition",
        "delivery",
        "ship",
        "delay",
        "autoreply",
        "notify",
    ];
    if def.nodes.is_empty() {
        errors.push("流程为空：至少需要一个触发节点".into());
    }
    let triggers: Vec<_> = def
        .nodes
        .iter()
        .filter(|n| n.node_type == "trigger")
        .collect();
    if triggers.is_empty() {
        errors.push("缺少触发节点".into());
    }
    if triggers.len() > 1 {
        errors.push("只能有一个触发节点".into());
    }
    let mut ids = std::collections::HashSet::new();
    for n in &def.nodes {
        if n.id.trim().is_empty() {
            errors.push("节点 id 不能为空".into());
        }
        if !ids.insert(n.id.clone()) {
            errors.push(format!("节点 id 重复: {}", n.id));
        }
        if !valid_types.contains(&n.node_type.as_str()) {
            errors.push(format!("未知节点类型: {} ({})", n.node_type, n.id));
        }
        if n.name.trim().is_empty() {
            errors.push(format!("节点名称不能为空: {}", n.id));
        }
    }
    for e in &def.edges {
        if !ids.contains(&e.from) {
            errors.push(format!("连线起点不存在: {}", e.from));
        }
        if !ids.contains(&e.to) {
            errors.push(format!("连线终点不存在: {}", e.to));
        }
        if def
            .nodes
            .iter()
            .any(|n| n.id == e.to && n.node_type == "trigger")
        {
            errors.push(format!("触发节点不能作为连线目标: {}", e.to));
        }
    }
    errors
}

fn parse_definition(value: &Value) -> Result<WorkflowDefinition, ApiError> {
    serde_json::from_value::<WorkflowDefinition>(value.clone())
        .map_err(|e| ApiError::BadRequest(format!("流程定义格式错误: {e}")))
}

pub async fn list(_user: AdminUser, State(state): State<AppState>) -> Result<Response, ApiError> {
    let workflows = state.services.db.list_workflows()?;
    Ok(Json(json!({ "workflows": workflows })).into_response())
}

pub async fn get(
    _user: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Response, ApiError> {
    let workflow = state
        .services
        .db
        .get_workflow(id)?
        .ok_or_else(|| ApiError::NotFound("流程不存在".into()))?;
    Ok(Json(json!({ "workflow": workflow })).into_response())
}

pub async fn create(
    _user: AdminUser,
    State(state): State<AppState>,
    Json(body): Json<Value>,
) -> Result<Response, ApiError> {
    let name = body
        .get("name")
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| ApiError::BadRequest("流程名称不能为空".into()))?;
    let description = body
        .get("description")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let definition_value = body
        .get("definition")
        .ok_or_else(|| ApiError::BadRequest("缺少流程定义 definition".into()))?;
    let definition = parse_definition(definition_value)?;
    let errors = validate_definition(&definition);
    if !errors.is_empty() {
        return Err(ApiError::BadRequest(errors.join("; ")));
    }
    let is_default = body
        .get("isDefault")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let workflow = state.services.db.create_workflow(
        &name,
        &description,
        &definition,
        is_default,
        now_ms(),
    )?;
    Ok(Json(json!({ "workflow": workflow, "id": workflow.id, "success": true })).into_response())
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
        .get_workflow(id)?
        .ok_or_else(|| ApiError::NotFound("流程不存在".into()))?;
    let name = body
        .get("name")
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or(existing.name);
    let description = body
        .get("description")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .unwrap_or(existing.description);
    let definition = match body.get("definition") {
        Some(v) => parse_definition(v)?,
        None => existing.definition.clone(),
    };
    let errors = validate_definition(&definition);
    if !errors.is_empty() {
        return Err(ApiError::BadRequest(errors.join("; ")));
    }
    let is_default = body
        .get("isDefault")
        .and_then(|v| v.as_bool())
        .unwrap_or(existing.is_default);
    let enabled = body
        .get("enabled")
        .and_then(|v| v.as_bool())
        .unwrap_or(existing.enabled);
    let workflow = state
        .services
        .db
        .update_workflow(
            id,
            &name,
            &description,
            &definition,
            is_default,
            enabled,
            now_ms(),
        )?
        .ok_or_else(|| ApiError::NotFound("流程不存在".into()))?;
    Ok(Json(json!({ "workflow": workflow, "success": true })).into_response())
}

pub async fn delete(
    _user: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Response, ApiError> {
    if !state.services.db.delete_workflow(id)? {
        return Err(ApiError::NotFound("流程不存在".into()));
    }
    Ok(Json(json!({ "success": true })).into_response())
}

pub async fn set_default(
    _user: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Response, ApiError> {
    if !state.services.db.set_default_workflow(id, now_ms())? {
        return Err(ApiError::NotFound("流程不存在".into()));
    }
    Ok(Json(json!({ "success": true })).into_response())
}

pub async fn validate(
    _user: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Response, ApiError> {
    let workflow = state
        .services
        .db
        .get_workflow(id)?
        .ok_or_else(|| ApiError::NotFound("流程不存在".into()))?;
    let errors = validate_definition(&workflow.definition);
    Ok(Json(json!({ "valid": errors.is_empty(), "errors": errors })).into_response())
}

pub async fn executions(
    _user: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Query(params): Query<HashMap<String, String>>,
) -> Result<Response, ApiError> {
    let limit = params
        .get("limit")
        .and_then(|v| v.parse::<i64>().ok())
        .unwrap_or(20)
        .clamp(1, 100);
    let list = state.services.db.list_executions_by_workflow(id, limit)?;
    Ok(Json(json!({ "executions": list })).into_response())
}

pub async fn all_executions(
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
    let list = state.services.db.list_executions(limit, offset)?;
    Ok(Json(json!({ "executions": list })).into_response())
}

pub async fn execution_detail(
    _user: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Response, ApiError> {
    let (execution, steps) = state.services.get_execution_with_steps(id)?;
    Ok(Json(json!({ "execution": execution, "steps": steps })).into_response())
}
