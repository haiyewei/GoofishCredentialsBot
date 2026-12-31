use std::sync::Arc;
use std::time::Duration;

use gcbot_core::ids::now_ms;
use rand::RngCore;
use reqwest::cookie::{CookieStore, Jar};
use reqwest::{Client, Url};
use serde_json::Value;

use crate::constants::{build_api_url, API_USER_NAV, PASSPORT_BASE, SIGN_APP_KEY, USER_AGENT};
use crate::cookies::{get_h5_token, get_user_id_from_cookies, parse_cookies};
use crate::crypto::generate_sign;

const BIZ_PARAMS: &str = "taobaoBizLoginFrom=web&renderRefer=https%3A%2F%2Fwww.goofish.com%2F";

#[derive(Debug)]
pub enum QrPollResult {
    Waiting,
    Scanned,
    Confirmed {
        cookies: String,
        user_id: Option<String>,
        nickname: Option<String>,
        avatar_url: Option<String>,
    },
    Expired,
    Error(String),
}

/// 闲鱼 passport 二维码登录会话（独立 Cookie Jar，服务端发起）
pub struct QrLoginSession {
    http: Client,
    jar: Arc<Jar>,
    csrf: String,
    hsiz: String,
    umid: String,
    ck: String,
    t: i64,
}

fn random_umid() -> String {
    let mut bytes = [0u8; 20];
    rand::thread_rng().fill_bytes(&mut bytes);
    hex::encode(bytes)
}

impl QrLoginSession {
    pub async fn start() -> Result<(Self, String), String> {
        let jar = Arc::new(Jar::default());
        let http = Client::builder()
            .cookie_provider(jar.clone())
            .user_agent(USER_AGENT)
            .timeout(Duration::from_secs(15))
            .build()
            .map_err(|e| format!("创建登录客户端失败: {e}"))?;

        let mini_url = format!(
            "{PASSPORT_BASE}/mini_login.htm?lang=zh_cn&appName=xianyu&appEntrance=web&styleType=vertical&bizParams=&notLoadSsoView=false&notKeepLogin=false&isMobile=false&qrCodeFirst=false&stie=77"
        );
        let res = http
            .get(&mini_url)
            .header(
                "accept",
                "text/html,application/xhtml+xml,application/json,*/*",
            )
            .send()
            .await
            .map_err(|e| format!("访问闲鱼登录页失败: {e}"))?;
        if !res.status().is_success() {
            return Err(format!("访问闲鱼登录页失败: HTTP {}", res.status()));
        }

        let passport_url =
            Url::parse(&format!("{PASSPORT_BASE}/")).map_err(|e| format!("URL 解析失败: {e}"))?;
        let cookie_header = jar
            .cookies(&passport_url)
            .and_then(|v| v.to_str().ok().map(|s| s.to_string()))
            .unwrap_or_default();
        let cookies = parse_cookies(&cookie_header);
        let csrf = cookies.get("XSRF-TOKEN").cloned().unwrap_or_default();
        let hsiz = cookies.get("cookie2").cloned().unwrap_or_default();
        if csrf.is_empty() || hsiz.is_empty() {
            return Err("初始化登录会话失败（缺少 XSRF-TOKEN 或 cookie2）".into());
        }

        let umid = random_umid();
        let params = vec![
            ("appName", "xianyu".to_string()),
            ("fromSite", "77".to_string()),
            ("appEntrance", "web".to_string()),
            ("_csrf_token", csrf.clone()),
            ("umidToken", umid.clone()),
            ("hsiz", hsiz.clone()),
            ("bizParams", BIZ_PARAMS.to_string()),
            ("mainPage", "false".to_string()),
            ("isMobile", "false".to_string()),
            ("lang", "zh_CN".to_string()),
            ("returnUrl", String::new()),
            ("umidTag", "SERVER".to_string()),
        ];
        let res = http
            .get(format!("{PASSPORT_BASE}/newlogin/qrcode/generate.do"))
            .query(&params)
            .header("accept", "application/json, text/plain, */*")
            .header("referer", &mini_url)
            .send()
            .await
            .map_err(|e| format!("生成二维码失败: {e}"))?;
        let value: Value = res
            .json()
            .await
            .map_err(|e| format!("解析二维码响应失败: {e}"))?;
        if value.pointer("/content/success").and_then(|v| v.as_bool()) != Some(true) {
            let msg = value
                .pointer("/content/data/titleMsg")
                .and_then(|v| v.as_str())
                .unwrap_or("生成二维码失败");
            return Err(msg.to_string());
        }
        let data = value
            .pointer("/content/data")
            .ok_or_else(|| "二维码响应缺少数据".to_string())?;
        let ck = data
            .get("ck")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .ok_or_else(|| "二维码响应缺少 ck".to_string())?
            .to_string();
        let code_content = data
            .get("codeContent")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string();
        if code_content.is_empty() {
            return Err("二维码内容为空".into());
        }
        let t = data
            .get("t")
            .and_then(|v| v.as_i64())
            .unwrap_or_else(now_ms);

        Ok((
            Self {
                http,
                jar,
                csrf,
                hsiz,
                umid,
                ck,
                t,
            },
            code_content,
        ))
    }

    async fn fetch_profile(&self, cookies: &str) -> Option<(String, Option<String>)> {
        let timestamp = now_ms().to_string();
        let data = "{}";
        let h5_token = get_h5_token(cookies);
        let sign = generate_sign(&timestamp, &h5_token, data);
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
            ("api", API_USER_NAV),
            ("sessionOption", "AutoLoginOnly"),
        ];
        let query = serde_urlencoded::to_string(params).ok()?;
        let url = format!("{}?{}", build_api_url(API_USER_NAV), query);
        let res = self
            .http
            .post(&url)
            .header("accept", "application/json")
            .header("origin", "https://www.goofish.com")
            .header("referer", "https://www.goofish.com/")
            .header("user-agent", USER_AGENT)
            .form(&[("data", data)])
            .send()
            .await
            .ok()?;
        let value: Value = res.json().await.ok()?;
        let success = value
            .get("ret")
            .and_then(|r| r.as_array())
            .map(|arr| {
                arr.iter()
                    .any(|x| x.as_str().map(|s| s.contains("SUCCESS")).unwrap_or(false))
            })
            .unwrap_or(false);
        if !success {
            return None;
        }
        let base = value.pointer("/data/module/base")?;
        let display_name = base
            .get("displayName")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let normalize = |s: &str| -> String {
            if let Some(rest) = s.strip_prefix("http://") {
                format!("https://{rest}")
            } else {
                s.to_string()
            }
        };
        let avatar = match base.get("avatar") {
            Some(Value::String(s)) if !s.is_empty() => Some(normalize(s)),
            Some(Value::Object(_)) => base
                .pointer("/avatar/avatar")
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
                .map(normalize),
            _ => None,
        };
        Some((display_name, avatar))
    }

    pub async fn poll(&self) -> Result<QrPollResult, String> {
        let mini_url = format!(
            "{PASSPORT_BASE}/mini_login.htm?lang=zh_cn&appName=xianyu&appEntrance=web&styleType=vertical&stie=77"
        );
        let form = vec![
            ("t", self.t.to_string()),
            ("ck", self.ck.clone()),
            ("appName", "xianyu".to_string()),
            ("appEntrance", "web".to_string()),
            ("_csrf_token", self.csrf.clone()),
            ("umidToken", self.umid.clone()),
            ("hsiz", self.hsiz.clone()),
            ("bizParams", BIZ_PARAMS.to_string()),
            ("mainPage", "false".to_string()),
            ("isMobile", "false".to_string()),
            ("lang", "zh_CN".to_string()),
            ("returnUrl", String::new()),
            ("fromSite", "77".to_string()),
            ("umidTag", "SERVER".to_string()),
            ("navlanguage", "zh-CN".to_string()),
            ("navUserAgent", USER_AGENT.to_string()),
            ("navPlatform", "Win32".to_string()),
            ("isIframe", "true".to_string()),
            ("documentReferer", "https://www.goofish.com/".to_string()),
            ("defaultView", "qrCode".to_string()),
        ];
        let res = self
            .http
            .post(format!(
                "{PASSPORT_BASE}/newlogin/qrcode/query.do?appName=xianyu&fromSite=77"
            ))
            .form(&form)
            .header("accept", "application/json, text/plain, */*")
            .header("origin", PASSPORT_BASE)
            .header("referer", &mini_url)
            .send()
            .await
            .map_err(|e| format!("查询二维码状态失败: {e}"))?;
        let value: Value = res
            .json()
            .await
            .map_err(|e| format!("解析二维码状态响应失败: {e}"))?;

        if value
            .get("hasError")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
        {
            let msg = value
                .pointer("/content/data/titleMsg")
                .and_then(|v| v.as_str())
                .unwrap_or("二维码查询异常");
            return Ok(QrPollResult::Error(msg.to_string()));
        }
        let data = value.pointer("/content/data");
        let status = data
            .and_then(|d| d.get("qrCodeStatus"))
            .and_then(|v| v.as_str())
            .unwrap_or("");
        match status {
            "NEW" => Ok(QrPollResult::Waiting),
            "SCANED" => Ok(QrPollResult::Scanned),
            "CONFIRMED" => {
                // 访问首页让登录态 Cookie 写入同一 Cookie Jar
                let _ = self
                    .http
                    .get("https://www.goofish.com/")
                    .header("accept", "text/html,application/xhtml+xml,*/*")
                    .send()
                    .await;
                let home_url = Url::parse("https://www.goofish.com/").map_err(|e| e.to_string())?;
                let cookies = self
                    .jar
                    .cookies(&home_url)
                    .and_then(|v| v.to_str().ok().map(|s| s.to_string()))
                    .unwrap_or_default();
                if cookies.is_empty() {
                    return Err("登录成功但未获取到 Cookie".into());
                }
                let cookie_map = parse_cookies(&cookies);
                let user_id = get_user_id_from_cookies(&cookies);
                let tracknick = cookie_map.get("tracknick").cloned();
                let profile = self.fetch_profile(&cookies).await;
                let display_name = profile
                    .as_ref()
                    .map(|(name, _)| name.trim().to_string())
                    .filter(|s| !s.is_empty());
                let avatar_url = profile.and_then(|(_, avatar)| avatar);
                let nickname = display_name.or(tracknick);
                Ok(QrPollResult::Confirmed {
                    cookies,
                    user_id,
                    nickname,
                    avatar_url,
                })
            }
            "EXPIRED" | "CANCELED" => Ok(QrPollResult::Expired),
            "ERROR" => {
                let msg = data
                    .and_then(|d| d.get("titleMsg"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("二维码登录失败");
                Ok(QrPollResult::Error(msg.to_string()))
            }
            _ => Ok(QrPollResult::Waiting),
        }
    }
}
