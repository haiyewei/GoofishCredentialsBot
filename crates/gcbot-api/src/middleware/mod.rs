use crate::error::ApiError;
use axum::extract::{FromRequestParts, Request};
use axum::http::request::Parts;
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::Json;
use gcbot_core::ids::now_ms;
use gcbot_core::security::hash_token;
use serde_json::json;

use crate::state::AppState;

pub const SESSION_COOKIE: &str = "sid";

#[derive(Debug, Clone)]
pub struct AuthUser {
    pub user_id: i64,
    pub username: String,
    pub role: String,
}

#[derive(Debug, Clone)]
pub struct AdminUser {
    pub user_id: i64,
    pub username: String,
}

pub fn extract_cookie(headers: &HeaderMap, name: &str) -> Option<String> {
    for value in headers.get_all(axum::http::header::COOKIE).iter() {
        let Ok(text) = value.to_str() else { continue };
        for part in text.split(';') {
            let part = part.trim();
            if let Some((k, v)) = part.split_once('=') {
                if k.trim() == name {
                    return Some(v.trim().to_string());
                }
            }
        }
    }
    None
}

pub fn extract_session_token(headers: &HeaderMap) -> Option<String> {
    extract_cookie(headers, SESSION_COOKIE)
}

pub fn require_auth(state: &AppState, headers: &HeaderMap) -> Result<AuthUser, ApiError> {
    let token =
        extract_session_token(headers).ok_or_else(|| ApiError::Unauthorized("未登录".into()))?;
    let hash = hash_token(&token);
    let Some(session) = state.services.db.get_session(&hash)? else {
        return Err(ApiError::Unauthorized("会话无效或已过期".into()));
    };
    let now = now_ms();
    if session.expires_at < now {
        let _ = state.services.db.delete_session(&hash);
        return Err(ApiError::Unauthorized("会话已过期".into()));
    }
    let user = state
        .services
        .db
        .find_user_by_id(session.user_id)?
        .ok_or_else(|| ApiError::Unauthorized("用户不存在".into()))?;
    if user.disabled {
        return Err(ApiError::Unauthorized("账号已禁用".into()));
    }
    let _ = state.services.db.touch_session(&hash, now);
    Ok(AuthUser {
        user_id: user.id,
        username: user.username,
        role: user.role,
    })
}

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        require_auth(state, &parts.headers)
    }
}

impl FromRequestParts<AppState> for AdminUser {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let user = require_auth(state, &parts.headers)?;
        if user.role != "admin" {
            return Err(ApiError::Forbidden("需要管理员权限".into()));
        }
        Ok(AdminUser {
            user_id: user.user_id,
            username: user.username,
        })
    }
}

pub fn is_secure_request(state: &AppState, headers: &HeaderMap) -> bool {
    if state.config.cookie_secure {
        return true;
    }
    if state.config.trust_proxy {
        return headers
            .get("x-forwarded-proto")
            .and_then(|v| v.to_str().ok())
            .map(|v| {
                v.split(',')
                    .next()
                    .unwrap_or("")
                    .trim()
                    .eq_ignore_ascii_case("https")
            })
            .unwrap_or(false);
    }
    false
}

pub fn session_cookie_header(token: &str, max_age_secs: i64, secure: bool) -> HeaderValue {
    let secure_flag = if secure { "; Secure" } else { "" };
    let value = format!(
        "{SESSION_COOKIE}={token}; Path=/; HttpOnly; SameSite=Strict; Max-Age={max_age_secs}{secure_flag}"
    );
    HeaderValue::from_str(&value).unwrap_or_else(|_| HeaderValue::from_static(""))
}

pub fn clear_session_cookie_header(secure: bool) -> HeaderValue {
    let value = if secure {
        "sid=; Path=/; HttpOnly; SameSite=Strict; Max-Age=0; Secure"
    } else {
        "sid=; Path=/; HttpOnly; SameSite=Strict; Max-Age=0"
    };
    HeaderValue::from_static(value)
}

/// 同源/CSRF 保护：对修改类请求要求 X-Requested-With 或同源 Origin。
pub async fn csrf_middleware(req: Request, next: Next) -> Response {
    let method = req.method();
    if method == axum::http::Method::GET
        || method == axum::http::Method::HEAD
        || method == axum::http::Method::OPTIONS
    {
        return next.run(req).await;
    }

    let headers = req.headers();
    let xrw_ok = headers
        .get("x-requested-with")
        .and_then(|v| v.to_str().ok())
        .map(|v| v.eq_ignore_ascii_case("XMLHttpRequest"))
        .unwrap_or(false);

    let origin_ok = match (
        headers
            .get(axum::http::header::ORIGIN)
            .and_then(|v| v.to_str().ok()),
        headers
            .get(axum::http::header::HOST)
            .and_then(|v| v.to_str().ok()),
    ) {
        (Some(origin), Some(host)) => url::Url::parse(origin)
            .map(|url| url.authority().eq_ignore_ascii_case(host))
            .unwrap_or(false),
        _ => false,
    };

    if xrw_ok || origin_ok {
        next.run(req).await
    } else {
        (
            StatusCode::FORBIDDEN,
            Json(json!({
                "error": { "code": "forbidden", "message": "CSRF 校验失败：缺少同源 Origin 或 X-Requested-With 头" }
            })),
        )
            .into_response()
    }
}

/// 全局安全响应头（CSP、防点击劫持、MIME 嗅探、Referrer 等）
pub async fn security_headers_middleware(req: Request, next: Next) -> Response {
    let is_https = req
        .headers()
        .get("x-forwarded-proto")
        .and_then(|v| v.to_str().ok())
        .map(|v| {
            v.split(',')
                .next()
                .unwrap_or("")
                .trim()
                .eq_ignore_ascii_case("https")
        })
        .unwrap_or(false);
    let mut res = next.run(req).await;
    let headers = res.headers_mut();
    headers.insert(
        "content-security-policy",
        HeaderValue::from_static(
            "default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data: https:; font-src 'self' data:; connect-src 'self' ws: wss:; worker-src 'self' blob:; object-src 'none'; base-uri 'self'; form-action 'self'; frame-ancestors 'none'",
        ),
    );
    headers.insert(
        "x-content-type-options",
        HeaderValue::from_static("nosniff"),
    );
    headers.insert("x-frame-options", HeaderValue::from_static("DENY"));
    headers.insert("referrer-policy", HeaderValue::from_static("no-referrer"));
    headers.insert(
        "permissions-policy",
        HeaderValue::from_static("camera=(), microphone=(), geolocation=()"),
    );
    headers.insert(
        "cross-origin-opener-policy",
        HeaderValue::from_static("same-origin"),
    );
    headers.insert(
        "cross-origin-resource-policy",
        HeaderValue::from_static("same-origin"),
    );
    if is_https {
        headers.insert(
            "strict-transport-security",
            HeaderValue::from_static("max-age=31536000; includeSubDomains"),
        );
    }
    res
}

/// 管理员写操作统一审计中间件（记录方法、路径、状态码与用户）
pub async fn audit_middleware(
    axum::extract::State(state): axum::extract::State<AppState>,
    req: Request,
    next: Next,
) -> Response {
    let method = req.method().clone();
    let path = req.uri().path().to_string();
    let mutating = !(method == axum::http::Method::GET
        || method == axum::http::Method::HEAD
        || method == axum::http::Method::OPTIONS);
    let user_id = if mutating && !path.starts_with("/api/v1/auth/") {
        extract_session_token(req.headers()).and_then(|token| {
            state
                .services
                .db
                .get_session(&hash_token(&token))
                .ok()
                .flatten()
                .map(|s| s.user_id)
        })
    } else {
        None
    };
    let res = next.run(req).await;
    if let Some(uid) = user_id {
        let detail = serde_json::json!({
            "method": method.as_str(),
            "path": path,
            "status": res.status().as_u16()
        })
        .to_string();
        let _ = state.services.db.add_audit(
            Some(uid),
            "api.request",
            Some("api"),
            None,
            Some(&detail),
            None,
            gcbot_core::ids::now_ms(),
        );
    }
    res
}
