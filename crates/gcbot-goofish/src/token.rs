use std::sync::Arc;

use reqwest::Client;
use serde_json::Value;

use crate::backend::GoofishBackend;
use crate::constants::{API_TOKEN, PASSPORT_BASE, USER_AGENT};
use crate::cookies::parse_cookies;
use crate::mtops::mtop_call;

pub struct TokenManager {
    backend: Arc<dyn GoofishBackend>,
    http: Client,
    account_id: String,
    device_id: String,
}

const SESSION_EXPIRED_ERRORS: &[&str] = &[
    "FAIL_SESSION_EXPIRED",
    "FAIL_SYS_SESSION_EXPIRED",
    "SESSION_EXPIRED",
];

impl TokenManager {
    pub fn new(
        backend: Arc<dyn GoofishBackend>,
        http: Client,
        account_id: String,
        device_id: String,
    ) -> Self {
        Self {
            backend,
            http,
            account_id,
            device_id,
        }
    }

    async fn do_token_request(&self) -> (bool, Option<String>, bool, Option<String>) {
        let data = serde_json::json!({
            "appKey": crate::constants::APP_KEY,
            "deviceId": self.device_id
        })
        .to_string();
        match mtop_call(
            &self.http,
            self.backend.as_ref(),
            &self.account_id,
            API_TOKEN,
            &data,
        )
        .await
        {
            Ok((value, cookies_updated)) => {
                let ret_ok = value
                    .get("ret")
                    .and_then(|r| r.as_array())
                    .map(|arr| {
                        arr.iter()
                            .any(|x| x.as_str().map(|s| s.contains("SUCCESS")).unwrap_or(false))
                    })
                    .unwrap_or(false);
                let token = value
                    .pointer("/data/accessToken")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string());
                if ret_ok && token.is_some() {
                    (true, token, cookies_updated, None)
                } else {
                    let msg = value
                        .get("ret")
                        .and_then(|r| r.as_array())
                        .map(|arr| {
                            arr.iter()
                                .filter_map(|x| x.as_str())
                                .collect::<Vec<_>>()
                                .join(", ")
                        })
                        .unwrap_or_else(|| "Unknown error".into());
                    (false, None, cookies_updated, Some(msg))
                }
            }
            Err(e) => (false, None, false, Some(e)),
        }
    }

    async fn has_login(&self) -> bool {
        for attempt in 0..2 {
            let Some(cookies) = self.backend.get_cookies(&self.account_id) else {
                return false;
            };
            let map = parse_cookies(&cookies);
            let form = [
                ("hid", map.get("unb").cloned().unwrap_or_default()),
                ("ltl", "true".to_string()),
                ("appName", "xianyu".to_string()),
                ("appEntrance", "web".to_string()),
                (
                    "_csrf_token",
                    map.get("XSRF-TOKEN").cloned().unwrap_or_default(),
                ),
                ("umidToken", "".to_string()),
                ("hsiz", map.get("cookie2").cloned().unwrap_or_default()),
                ("mainPage", "false".to_string()),
                ("isMobile", "false".to_string()),
                ("lang", "zh_CN".to_string()),
                ("returnUrl", "".to_string()),
                ("fromSite", "77".to_string()),
                ("isIframe", "true".to_string()),
                ("documentReferer", "https://www.goofish.com/".to_string()),
                ("deviceId", map.get("cna").cloned().unwrap_or_default()),
            ];
            let url = format!("{PASSPORT_BASE}/newlogin/hasLogin.do?appName=xianyu&fromSite=77");
            let result = self
                .http
                .post(&url)
                .header("accept", "application/json")
                .header("origin", "https://www.goofish.com")
                .header("referer", "https://www.goofish.com/")
                .header("user-agent", USER_AGENT)
                .header("cookie", &cookies)
                .form(&form)
                .send()
                .await;
            match result {
                Ok(res) => {
                    let headers = res.headers().clone();
                    let set_cookies: Vec<String> = headers
                        .get_all(reqwest::header::SET_COOKIE)
                        .iter()
                        .filter_map(|v| v.to_str().ok())
                        .map(|s| s.to_string())
                        .collect();
                    if !set_cookies.is_empty() {
                        let (merged, changed) =
                            crate::cookies::merge_set_cookie_headers(&cookies, &set_cookies);
                        if changed {
                            self.backend.save_cookies(&self.account_id, &merged);
                        }
                    }
                    let json: Option<Value> = res.json().await.ok();
                    if json
                        .and_then(|v| v.pointer("/content/success").and_then(|s| s.as_bool()))
                        .unwrap_or(false)
                    {
                        return true;
                    }
                }
                Err(e) => {
                    tracing::warn!("[{}] hasLogin error: {e}", self.account_id);
                }
            }
            if attempt == 0 {
                tokio::time::sleep(std::time::Duration::from_millis(500)).await;
            }
        }
        false
    }

    pub async fn refresh(&self) -> Option<String> {
        tracing::info!("[{}] 开始刷新 Token", self.account_id);
        let mut result = self.do_token_request().await;
        if !result.0 && result.2 {
            result = self.do_token_request().await;
        }
        if !result.0 {
            if let Some(err) = result.3.as_deref() {
                if SESSION_EXPIRED_ERRORS.iter().any(|s| err.contains(s)) {
                    tracing::info!("[{}] Session 过期，尝试 hasLogin", self.account_id);
                    if self.has_login().await {
                        result = self.do_token_request().await;
                        if !result.0 && result.2 {
                            result = self.do_token_request().await;
                        }
                    }
                }
            }
        }
        if result.0 && result.1.is_some() {
            self.backend.set_token_refresh(&self.account_id);
            tracing::info!("[{}] Token 刷新成功", self.account_id);
            return result.1;
        }
        tracing::warn!("[{}] Token 刷新失败: {:?}", self.account_id, result.3);
        None
    }
}
