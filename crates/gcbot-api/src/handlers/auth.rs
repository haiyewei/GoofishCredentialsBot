use std::time::{Duration, Instant};

use crate::error::ApiError;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use gcbot_core::ids::now_ms;
use gcbot_core::models::User;
use gcbot_core::security::{generate_session_token, hash_password, hash_token, verify_password};
use serde_json::{json, Value};

use crate::middleware::{
    clear_session_cookie_header, extract_session_token, is_secure_request, require_auth,
    session_cookie_header, AuthUser,
};
use crate::state::AppState;

fn session_ttl_secs(state: &AppState) -> i64 {
    let hours = state
        .services
        .db
        .get_setting("session.ttl_hours")
        .ok()
        .flatten()
        .and_then(|v| v.parse::<i64>().ok())
        .unwrap_or(state.config.session_ttl_hours);
    hours.clamp(1, 24 * 365) * 3600
}

fn json_with_cookie(value: Value, cookie: axum::http::HeaderValue) -> Response {
    let mut res = Json(value).into_response();
    res.headers_mut()
        .insert(axum::http::header::SET_COOKIE, cookie);
    res
}

async fn create_session_response(
    state: &AppState,
    user: &User,
    headers: &HeaderMap,
    status: StatusCode,
) -> Result<Response, ApiError> {
    let token = generate_session_token();
    let token_hash = hash_token(&token);
    let now = now_ms();
    let ttl = session_ttl_secs(state);
    let ua = headers
        .get(axum::http::header::USER_AGENT)
        .and_then(|v| v.to_str().ok());
    let ip = if state.config.trust_proxy {
        headers.get("x-forwarded-for").and_then(|v| v.to_str().ok())
    } else {
        None
    };
    state
        .services
        .db
        .create_session(&token_hash, user.id, now + ttl * 1000, ua, ip, now)?;
    let body = json!({
        "user": {
            "id": user.id,
            "username": user.username,
            "displayName": user.display_name,
            "role": user.role
        }
    });
    let secure = is_secure_request(state, headers);
    let mut res = json_with_cookie(body, session_cookie_header(&token, ttl, secure));
    *res.status_mut() = status;
    Ok(res)
}

pub async fn status(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    let count = state.services.db.count_users()?;
    let needs_setup = count == 0;
    let mut authenticated = false;
    let mut user_value: Option<Value> = None;
    if !needs_setup {
        if let Ok(user) = require_auth(&state, &headers) {
            authenticated = true;
            user_value = Some(json!({
                "id": user.user_id,
                "username": user.username,
                "role": user.role
            }));
        }
    }
    Ok(Json(json!({
        "needsSetup": needs_setup,
        "authenticated": authenticated,
        "user": user_value
    }))
    .into_response())
}

pub async fn setup(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Response, ApiError> {
    if state.services.db.count_users()? > 0 {
        return Err(ApiError::Conflict("系统已完成初始化".into()));
    }
    let username = body
        .get("username")
        .and_then(|v| v.as_str())
        .unwrap_or("admin")
        .trim()
        .to_string();
    let password = body.get("password").and_then(|v| v.as_str()).unwrap_or("");
    if username.len() < 3 || username.len() > 64 {
        return Err(ApiError::BadRequest("用户名长度需为 3-64 个字符".into()));
    }
    if password.len() < 8 || password.len() > 128 {
        return Err(ApiError::BadRequest("密码长度需为 8-128 位".into()));
    }
    let display_name = body
        .get("displayName")
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let hash = hash_password(password)?;
    let now = now_ms();
    let Some(user) = state.services.db.create_first_user(
        &username,
        &hash,
        display_name.as_deref(),
        "admin",
        now,
    )?
    else {
        return Err(ApiError::Conflict("系统已完成初始化".into()));
    };
    let _ = state.services.db.add_audit(
        Some(user.id),
        "auth.setup",
        Some("user"),
        Some(&user.id.to_string()),
        None,
        None,
        now,
    );
    let res = create_session_response(&state, &user, &headers, StatusCode::OK).await?;
    Ok(res)
}

fn cleanup_rate_limiter(guard: &mut std::collections::HashMap<String, (u32, Instant)>) {
    guard.retain(|_, (_, since)| since.elapsed() <= Duration::from_secs(300));
    if guard.len() > 5000 {
        guard.clear();
    }
}

fn client_rate_ip(state: &AppState, headers: &HeaderMap) -> String {
    if state.config.trust_proxy {
        if let Some(ip) = headers
            .get("x-forwarded-for")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.split(',').next())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
        {
            return ip;
        }
    }
    "direct".to_string()
}

fn check_login_rate(state: &AppState, key: &str) -> Result<(), ApiError> {
    let mut guard = state
        .login_limiter
        .lock()
        .map_err(|_| ApiError::Internal("rate limiter lock poisoned".into()))?;
    cleanup_rate_limiter(&mut guard);
    if let Some((count, since)) = guard.get_mut(key) {
        if since.elapsed() > Duration::from_secs(300) {
            *count = 0;
            *since = Instant::now();
        } else if *count >= 5 {
            return Err(ApiError::Forbidden(
                "登录失败次数过多，请 5 分钟后再试".into(),
            ));
        }
    }
    Ok(())
}

fn note_login_failure(state: &AppState, key: &str) {
    if let Ok(mut guard) = state.login_limiter.lock() {
        cleanup_rate_limiter(&mut guard);
        let entry = guard
            .entry(key.to_string())
            .or_insert_with(|| (0, Instant::now()));
        if entry.1.elapsed() > Duration::from_secs(300) {
            entry.0 = 0;
            entry.1 = Instant::now();
        }
        entry.0 += 1;
    }
}

fn clear_login_failures(state: &AppState, key: &str) {
    if let Ok(mut guard) = state.login_limiter.lock() {
        guard.remove(key);
    }
}

pub async fn login(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Response, ApiError> {
    let username = body
        .get("username")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    let password = body.get("password").and_then(|v| v.as_str()).unwrap_or("");
    let rate_key = format!("{}:{}", client_rate_ip(&state, &headers), username);
    check_login_rate(&state, &rate_key)?;

    let user = state
        .services
        .db
        .find_user_by_username(&username)?
        .ok_or_else(|| {
            note_login_failure(&state, &rate_key);
            ApiError::Unauthorized("用户名或密码错误".into())
        })?;
    if user.disabled || !verify_password(password, &user.password_hash) {
        note_login_failure(&state, &rate_key);
        return Err(ApiError::Unauthorized("用户名或密码错误".into()));
    }
    clear_login_failures(&state, &rate_key);
    let now = now_ms();
    let _ = state.services.db.add_audit(
        Some(user.id),
        "auth.login",
        Some("user"),
        Some(&user.id.to_string()),
        None,
        None,
        now,
    );
    create_session_response(&state, &user, &headers, StatusCode::OK).await
}

pub async fn logout(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    if let Some(token) = extract_session_token(&headers) {
        let hash = hash_token(&token);
        if let Ok(Some(session)) = state.services.db.get_session(&hash) {
            let _ = state.services.db.add_audit(
                Some(session.user_id),
                "auth.logout",
                Some("user"),
                Some(&session.user_id.to_string()),
                None,
                None,
                now_ms(),
            );
        }
        let _ = state.services.db.delete_session(&hash);
    }
    let secure = is_secure_request(&state, &headers);
    let mut res = Json(json!({ "success": true })).into_response();
    res.headers_mut().insert(
        axum::http::header::SET_COOKIE,
        clear_session_cookie_header(secure),
    );
    Ok(res)
}

pub async fn me(user: AuthUser) -> Result<Response, ApiError> {
    Ok(Json(json!({
        "user": {
            "id": user.user_id,
            "username": user.username,
            "role": user.role
        }
    }))
    .into_response())
}
