use reqwest::Client;
use serde_json::Value;

use crate::backend::GoofishBackend;
use crate::constants::{
    build_api_url, API_CONFIRM_SHIPMENT, API_FREE_SHIPPING, API_ITEM_LIST, API_ORDER_DETAIL,
    API_USER_HEAD, API_USER_NAV, SIGN_APP_KEY, USER_AGENT,
};
use crate::cookies::{get_h5_token, merge_set_cookie_headers};

fn apply_response_cookies(
    backend: &dyn GoofishBackend,
    account_id: &str,
    headers: &reqwest::header::HeaderMap,
) -> bool {
    let set_cookies: Vec<String> = headers
        .get_all(reqwest::header::SET_COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .map(|s| s.to_string())
        .collect();
    if set_cookies.is_empty() {
        return false;
    }
    if let Some(existing) = backend.get_cookies(account_id) {
        let (merged, changed) = merge_set_cookie_headers(&existing, &set_cookies);
        if changed {
            backend.save_cookies(account_id, &merged);
            return true;
        }
    }
    false
}

fn ret_success(value: &Value) -> bool {
    value
        .get("ret")
        .and_then(|r| r.as_array())
        .map(|arr| {
            arr.iter()
                .any(|x| x.as_str().map(|s| s.contains("SUCCESS")).unwrap_or(false))
        })
        .unwrap_or(false)
}

fn ret_message(value: &Value) -> String {
    value
        .get("ret")
        .and_then(|r| r.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|x| x.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        })
        .unwrap_or_else(|| "未知错误".into())
}

/// 通用 MTOP 调用：返回 (响应 JSON, Cookie 是否更新)
pub async fn mtop_call(
    http: &Client,
    backend: &dyn GoofishBackend,
    account_id: &str,
    api: &str,
    data_json: &str,
) -> Result<(Value, bool), String> {
    let cookies = backend
        .get_cookies(account_id)
        .ok_or_else(|| "无法获取 cookies".to_string())?;
    let timestamp = chrono::Utc::now().timestamp_millis().to_string();
    let h5_token = get_h5_token(&cookies);
    let sign = crate::crypto::generate_sign(&timestamp, &h5_token, data_json);

    let params = [
        ("jsv", "2.7.2"),
        ("appKey", SIGN_APP_KEY),
        ("t", timestamp.as_str()),
        ("sign", sign.as_str()),
        ("v", "1.0"),
        ("type", "originaljson"),
        ("accountSite", "xianyu"),
        ("dataType", "json"),
        ("timeout", "20000"),
        ("api", api),
        ("sessionOption", "AutoLoginOnly"),
    ];
    let query = serde_urlencoded::to_string(params).map_err(|e| e.to_string())?;
    let url = format!("{}?{}", build_api_url(api), query);

    let res = http
        .post(&url)
        .header("accept", "application/json")
        .header("origin", "https://www.goofish.com")
        .header("referer", "https://www.goofish.com/")
        .header("user-agent", USER_AGENT)
        .header("cookie", cookies)
        .form(&[("data", data_json)])
        .send()
        .await
        .map_err(|e| format!("request failed: {e}"))?;

    let updated = apply_response_cookies(backend, account_id, res.headers());
    let json: Value = res
        .json()
        .await
        .map_err(|e| format!("parse response failed: {e}"))?;
    Ok((json, updated))
}

pub async fn fetch_order_detail(
    http: &Client,
    backend: &dyn GoofishBackend,
    account_id: &str,
    order_id: &str,
) -> Result<Value, String> {
    let data = serde_json::json!({ "tid": order_id }).to_string();
    let (value, _) = mtop_call(http, backend, account_id, API_ORDER_DETAIL, &data).await?;
    if ret_success(&value) {
        Ok(value)
    } else {
        Err(ret_message(&value))
    }
}

pub async fn confirm_shipment(
    http: &Client,
    backend: &dyn GoofishBackend,
    account_id: &str,
    order_id: &str,
) -> Result<(), String> {
    let data = serde_json::json!({
        "orderId": order_id,
        "tradeText": "",
        "picList": [],
        "newUnconsign": true
    })
    .to_string();
    let (value, _) = mtop_call(http, backend, account_id, API_CONFIRM_SHIPMENT, &data).await?;
    if ret_success(&value) {
        Ok(())
    } else {
        Err(ret_message(&value))
    }
}

pub async fn free_shipping(
    http: &Client,
    backend: &dyn GoofishBackend,
    account_id: &str,
    order_id: &str,
    item_id: &str,
    buyer_id: &str,
) -> Result<(), String> {
    let data = serde_json::json!({
        "bizOrderId": order_id,
        "itemId": item_id,
        "buyerId": buyer_id
    })
    .to_string();
    let (value, _) = mtop_call(http, backend, account_id, API_FREE_SHIPPING, &data).await?;
    if ret_success(&value) {
        Ok(())
    } else {
        Err(ret_message(&value))
    }
}

pub async fn fetch_user_head(
    http: &Client,
    backend: &dyn GoofishBackend,
    account_id: &str,
    user_id: &str,
) -> Result<Value, String> {
    let data = serde_json::json!({ "self": false, "userId": user_id }).to_string();
    let (value, _) = mtop_call(http, backend, account_id, API_USER_HEAD, &data).await?;
    if !ret_success(&value) {
        return Err(ret_message(&value));
    }
    Ok(value
        .pointer("/data/module/base")
        .cloned()
        .unwrap_or(Value::Null))
}

pub async fn fetch_goods_list(
    http: &Client,
    backend: &dyn GoofishBackend,
    account_id: &str,
    user_id: &str,
    page: i64,
    page_size: i64,
) -> Result<Value, String> {
    let data = serde_json::json!({
        "userId": user_id,
        "pageNumber": page,
        "pageSize": page_size
    })
    .to_string();
    let (value, _) = mtop_call(http, backend, account_id, API_ITEM_LIST, &data).await?;
    if ret_success(&value) {
        Ok(value.get("data").cloned().unwrap_or(Value::Null))
    } else {
        Err(ret_message(&value))
    }
}

fn normalize_avatar_url(url: String) -> String {
    if let Some(rest) = url.strip_prefix("http://") {
        format!("https://{rest}")
    } else {
        url
    }
}

fn extract_avatar(base: &Value) -> Option<String> {
    match base.get("avatar") {
        Some(Value::String(s)) if !s.is_empty() => Some(normalize_avatar_url(s.clone())),
        Some(Value::Object(_)) => base
            .pointer("/avatar/avatar")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .map(|s| normalize_avatar_url(s.to_string())),
        _ => None,
    }
}

/// 获取当前登录账号的资料（显示昵称、头像）
pub async fn fetch_user_profile(
    http: &Client,
    backend: &dyn GoofishBackend,
    account_id: &str,
) -> Result<(String, Option<String>), String> {
    let (value, _) = mtop_call(http, backend, account_id, API_USER_NAV, "{}").await?;
    if !ret_success(&value) {
        return Err(ret_message(&value));
    }
    let base = value
        .pointer("/data/module/base")
        .cloned()
        .unwrap_or(Value::Null);
    let display_name = base
        .get("displayName")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    Ok((display_name, extract_avatar(&base)))
}
