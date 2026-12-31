use std::sync::Arc;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use axum::Router;
use gcbot_api::{build_router, AppState};
use gcbot_core::config::AppConfig;
use gcbot_storage::Db;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;

fn test_state() -> AppState {
    let db = Db::open(":memory:").unwrap();
    let config = Arc::new(AppConfig {
        host: "127.0.0.1".into(),
        port: 0,
        db_path: ":memory:".into(),
        data_dir: "/tmp/gcbot-test-data".into(),
        log_dir: "/tmp/gcbot-test-logs".into(),
        log_level: "debug".into(),
        log_retention_days: 1,
        session_ttl_hours: 1,
        master_key: vec![1u8; 32],
        dev_key: true,
        cookie_secure: false,
        trust_proxy: false,
    });
    let services = gcbot_automation::AppServices::new(db, [1u8; 32]);
    AppState::new(services, config)
}

async fn send(
    app: &Router,
    method: Method,
    uri: &str,
    body: Option<Value>,
    cookie: Option<&str>,
    xrw: bool,
) -> (StatusCode, Option<String>, String) {
    let mut builder = Request::builder().method(method).uri(uri);
    if xrw {
        builder = builder.header("x-requested-with", "XMLHttpRequest");
    }
    if let Some(cookie) = cookie {
        builder = builder.header("cookie", cookie);
    }
    let body = match body {
        Some(v) => {
            builder = builder.header("content-type", "application/json");
            Body::from(v.to_string())
        }
        None => Body::empty(),
    };
    let res = app
        .clone()
        .oneshot(builder.body(body).unwrap())
        .await
        .unwrap();
    let status = res.status();
    let set_cookie = res
        .headers()
        .get("set-cookie")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.split(';').next().map(|s| s.to_string()));
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        set_cookie,
        String::from_utf8_lossy(&bytes).to_string(),
    )
}

#[tokio::test]
async fn auth_csrf_and_workflow_api_flow() {
    let app = build_router(test_state());

    let (status, _, _) = send(&app, Method::GET, "/healthz", None, None, false).await;
    assert_eq!(status, StatusCode::OK);

    let (status, _, _) = send(&app, Method::GET, "/api/v1/auth/status", None, None, false).await;
    assert_eq!(status, StatusCode::OK);

    // CSRF: 不带 X-Requested-With / Origin 的 POST 被拒绝
    let (status, _, _) = send(
        &app,
        Method::POST,
        "/api/v1/auth/setup",
        Some(json!({ "username": "admin", "password": "secret123" })),
        None,
        false,
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // 初始化管理员
    let (status, cookie, body) = send(
        &app,
        Method::POST,
        "/api/v1/auth/setup",
        Some(json!({ "username": "admin", "password": "secret123" })),
        None,
        true,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let cookie = cookie.expect("setup should set session cookie");
    assert!(cookie.starts_with("sid="));

    // 未登录访问被拒绝
    let (status, _, _) = send(&app, Method::GET, "/api/v1/accounts", None, None, false).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // 列表
    let (status, _, body) = send(
        &app,
        Method::GET,
        "/api/v1/accounts",
        None,
        Some(&cookie),
        false,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let v: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(v["accounts"].as_array().unwrap().len(), 0);

    // 默认工作流 + 新流程 CRUD + 校验
    let (status, _, body) = send(
        &app,
        Method::GET,
        "/api/v1/workflows",
        None,
        Some(&cookie),
        false,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let v: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(v["workflows"].as_array().unwrap().len(), 0); // 路由不含 bootstrap，默认流程由 server 创建

    let valid_def = json!({
        "schemaVersion": 1,
        "nodes": [
            { "id": "trigger", "type": "trigger", "name": "触发", "config": {}, "x": 0, "y": 0 },
            { "id": "notify", "type": "notify", "name": "通知", "config": { "message": "hi" }, "x": 300, "y": 0 }
        ],
        "edges": [
            { "id": "e1", "from": "trigger", "fromPort": "output_1", "to": "notify", "toPort": "input_1" }
        ]
    });
    let (status, _, body) = send(
        &app,
        Method::POST,
        "/api/v1/workflows",
        Some(json!({ "name": "测试流程", "definition": valid_def, "isDefault": true })),
        Some(&cookie),
        true,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let created: Value = serde_json::from_str(&body).unwrap();
    let wf_id = created["workflow"]["id"].as_i64().unwrap();

    let (status, _, _) = send(
        &app,
        Method::POST,
        &format!("/api/v1/workflows/{wf_id}/validate"),
        Some(json!({})),
        Some(&cookie),
        true,
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    // 缺少 trigger 的流程被拒绝
    let (status, _, _) = send(
        &app,
        Method::POST,
        "/api/v1/workflows",
        Some(json!({ "name": "bad", "definition": { "schemaVersion": 1, "nodes": [], "edges": [] } })),
        Some(&cookie),
        true,
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // 自动回复规则 CRUD
    let (status, _, body) = send(
        &app,
        Method::POST,
        "/api/v1/autoreply-rules",
        Some(json!({ "name": "问候", "matchType": "contains", "matchPattern": "你好", "replyContent": "您好" })),
        Some(&cookie),
        true,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let rule: Value = serde_json::from_str(&body).unwrap();
    let rule_id = rule["rule"]["id"].as_i64().unwrap();
    let (status, _, _) = send(
        &app,
        Method::DELETE,
        &format!("/api/v1/autoreply-rules/{rule_id}"),
        None,
        Some(&cookie),
        true,
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    // 自动发货规则 + 库存
    let (status, _, body) = send(
        &app,
        Method::POST,
        "/api/v1/autosell-rules",
        Some(json!({ "name": "卡密", "triggerOn": "paid", "deliveryType": "stock" })),
        Some(&cookie),
        true,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let r: Value = serde_json::from_str(&body).unwrap();
    let sell_id = r["rule"]["id"].as_i64().unwrap();
    let (status, _, body) = send(
        &app,
        Method::POST,
        &format!("/api/v1/autosell-rules/{sell_id}/stock"),
        Some(json!({ "contents": "CODE-1\nCODE-2" })),
        Some(&cookie),
        true,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let stock: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(stock["stats"]["available"].as_i64(), Some(2));
    let (status, _, body) = send(
        &app,
        Method::DELETE,
        &format!("/api/v1/autosell-rules/{sell_id}/stock?onlyUsed=false"),
        None,
        Some(&cookie),
        true,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let cleared: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(cleared["cleared"].as_i64(), Some(2));

    // 设置 + dashboard + logs
    let (status, _, _) = send(
        &app,
        Method::PATCH,
        "/api/v1/system/settings",
        Some(json!({ "aiEnabled": true, "aiModel": "test-model", "aiApiKey": "sk-test" })),
        Some(&cookie),
        true,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, _, body) = send(
        &app,
        Method::GET,
        "/api/v1/system/settings",
        None,
        Some(&cookie),
        false,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let settings: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(
        settings["settings"]["aiApiKeyConfigured"].as_bool(),
        Some(true)
    );
    assert_eq!(settings["settings"]["aiModel"].as_str(), Some("test-model"));

    let (status, _, _) = send(
        &app,
        Method::GET,
        "/api/v1/system/dashboard",
        None,
        Some(&cookie),
        false,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, _, _) = send(
        &app,
        Method::GET,
        "/api/v1/logs",
        None,
        Some(&cookie),
        false,
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    // 静态 SPA fallback
    let (status, _, body) = send(&app, Method::GET, "/some/spa/route", None, None, false).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("<div id=\"root\">"));
}
