use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use reqwest::Client;
use serde_json::Value;
use tokio::sync::mpsc;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;
use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::http::HeaderValue;
use tokio_tungstenite::tungstenite::Message as WsMessage;

use crate::backend::GoofishBackend;
use crate::client::{GoofishClient, IncomingMessage};
use crate::constants::{USER_AGENT, WS_URL};
use crate::cookies::get_user_id_from_cookies;
use crate::crypto::{generate_device_id, generate_mid};
use crate::token::TokenManager;
use crate::wire::{
    ack_msg, list_user_messages_msg, registration_msg, send_image_message_msg, send_message_msg,
    sync_status_msg,
};

#[derive(Debug, Clone)]
pub struct HistoryMessage {
    pub direction: String,
    pub sender_id: String,
    pub sender_name: String,
    pub content: String,
    pub message_type: String,
    pub media_url: Option<String>,
    pub msg_id: Option<String>,
    pub platform_time_at: i64,
}

fn decode_base64_padded(input: &str) -> Option<Vec<u8>> {
    use base64::Engine;
    let trimmed = input.trim();
    let mut padded = trimmed.to_string();
    let rem = trimmed.len() % 4;
    if rem != 0 {
        padded.push_str(&"=".repeat(4 - rem));
    }
    base64::engine::general_purpose::STANDARD
        .decode(padded)
        .ok()
}

fn value_to_string(v: &Value) -> Option<String> {
    match v {
        Value::String(s) if !s.trim().is_empty() => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

fn value_to_i64(v: &Value) -> Option<i64> {
    match v {
        Value::Number(n) => n.as_i64().or_else(|| n.as_f64().map(|f| f as i64)),
        Value::String(s) => s.trim().parse::<i64>().ok(),
        _ => None,
    }
}

fn normalize_timestamp(ts: i64) -> i64 {
    if ts > 0 && ts < 1_000_000_000_000 {
        ts * 1000
    } else {
        ts
    }
}

fn parse_history_message(item: &Value, my_id: &str, now: i64) -> Option<HistoryMessage> {
    let message = item.get("message").unwrap_or(item);
    let extension = message.get("extension").unwrap_or(&Value::Null);
    let sender_id = extension
        .get("senderUserId")
        .or_else(|| message.get("senderUserId"))
        .and_then(value_to_string)
        .unwrap_or_else(|| "unknown".to_string());
    let sender_name = extension
        .get("reminderTitle")
        .or_else(|| message.get("senderNick"))
        .or_else(|| extension.get("senderNick"))
        .and_then(value_to_string)
        .unwrap_or_else(|| sender_id.clone());

    let raw_data = message
        .pointer("/content/custom/data")
        .and_then(|v| v.as_str())?;
    let payload: Value = decode_base64_padded(raw_data)
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        .unwrap_or(Value::Null);

    let mut content = String::new();
    let mut message_type = "text".to_string();
    let mut media_url = None;
    if let Some(url) = payload
        .pointer("/image/pics/0/url")
        .or_else(|| payload.pointer("/image/url"))
        .and_then(|v| v.as_str())
        .filter(|s| !s.trim().is_empty())
    {
        message_type = "image".to_string();
        media_url = Some(url.to_string());
        content = "[图片]".to_string();
    } else if let Some(text) = payload
        .pointer("/text/text")
        .or_else(|| payload.get("text"))
        .and_then(|v| v.as_str())
    {
        content = text.to_string();
    } else if let Some(text) = extension.get("reminderContent").and_then(|v| v.as_str()) {
        content = text.to_string();
    }
    if content.trim().is_empty() && media_url.is_none() {
        return None;
    }

    let msg_id = [
        extension.get("messageId"),
        extension.get("msgId"),
        extension.get("uuid"),
        message.get("messageId"),
        message.get("msgId"),
        message.get("uuid"),
    ]
    .into_iter()
    .flatten()
    .find_map(value_to_string);

    let platform_time_at = [
        message.get("createAt"),
        message.get("createTime"),
        message.get("gmtCreate"),
        message.get("sendTime"),
        extension.get("createAt"),
        extension.get("createTime"),
        extension.get("reminderTime"),
    ]
    .into_iter()
    .flatten()
    .find_map(value_to_i64)
    .map(normalize_timestamp)
    .unwrap_or(now);

    let direction = if sender_id == my_id { "out" } else { "in" }.to_string();
    Some(HistoryMessage {
        direction,
        sender_id,
        sender_name,
        content,
        message_type,
        media_url,
        msg_id,
        platform_time_at,
    })
}

struct ClientHandle {
    my_id: String,
    tx: mpsc::UnboundedSender<String>,
    task: JoinHandle<()>,
    connected: Arc<AtomicBool>,
    stop: Arc<AtomicBool>,
}

fn find_conversation_cid(value: &Value) -> Option<String> {
    match value {
        Value::Object(map) => {
            if let Some(cid) = map.get("cid").and_then(|v| v.as_str()) {
                if !cid.trim().is_empty() {
                    return Some(cid.trim().to_string());
                }
            }
            for v in map.values() {
                if let Some(cid) = find_conversation_cid(v) {
                    return Some(cid);
                }
            }
            None
        }
        Value::Array(items) => items.iter().find_map(find_conversation_cid),
        _ => None,
    }
}

pub struct ClientManager {
    backend: Arc<dyn GoofishBackend>,
    http: Client,
    incoming_tx: mpsc::UnboundedSender<IncomingMessage>,
    handles: Mutex<HashMap<String, ClientHandle>>,
}

impl ClientManager {
    pub fn new(
        backend: Arc<dyn GoofishBackend>,
        http: Client,
        incoming_tx: mpsc::UnboundedSender<IncomingMessage>,
    ) -> Self {
        Self {
            backend,
            http,
            incoming_tx,
            handles: Mutex::new(HashMap::new()),
        }
    }

    pub fn get_cookies(&self, account_id: &str) -> Option<String> {
        self.backend.get_cookies(account_id)
    }

    pub async fn start_client(&self, account_id: &str) -> Result<(), String> {
        {
            let guard = self
                .handles
                .lock()
                .map_err(|_| "manager lock poisoned".to_string())?;
            if guard.contains_key(account_id) {
                return Err("账号已在运行中".into());
            }
        }

        let client = GoofishClient::new(
            self.backend.clone(),
            account_id.to_string(),
            self.http.clone(),
        )?;
        let my_id = client.my_id.clone();
        let (out_tx, out_rx) = mpsc::unbounded_channel::<String>();
        let (initial_tx, initial_rx) = oneshot::channel::<bool>();
        let connected = Arc::new(AtomicBool::new(false));
        let stop = Arc::new(AtomicBool::new(false));
        let task = tokio::spawn(client.run(
            out_rx,
            self.incoming_tx.clone(),
            connected.clone(),
            initial_tx,
            stop.clone(),
        ));

        let mut timed_out = false;
        let ok = match tokio::time::timeout(Duration::from_secs(20), initial_rx).await {
            Ok(Ok(v)) => v,
            _ => {
                timed_out = true;
                false
            }
        };
        if !ok {
            stop.store(true, Ordering::Relaxed);
            task.abort();
            if timed_out {
                let _ = self
                    .backend
                    .set_connected(account_id, false, Some("连接超时（20 秒）"));
            }
            return Err("连接闲鱼服务失败（请检查 Cookie 与网络）".into());
        }

        let mut guard = self
            .handles
            .lock()
            .map_err(|_| "manager lock poisoned".to_string())?;
        guard.insert(
            account_id.to_string(),
            ClientHandle {
                my_id,
                tx: out_tx,
                task,
                connected,
                stop,
            },
        );
        Ok(())
    }

    pub fn stop_client(&self, account_id: &str) -> bool {
        let handle = {
            let mut guard = match self.handles.lock() {
                Ok(g) => g,
                Err(_) => return false,
            };
            guard.remove(account_id)
        };
        match handle {
            Some(h) => {
                h.stop.store(true, Ordering::Relaxed);
                h.task.abort();
                self.backend.set_connected(account_id, false, None);
                true
            }
            None => false,
        }
    }

    pub fn stop_all(&self) {
        let ids: Vec<String> = {
            let guard = match self.handles.lock() {
                Ok(g) => g,
                Err(_) => return,
            };
            guard.keys().cloned().collect()
        };
        for id in ids {
            self.stop_client(&id);
        }
    }

    pub fn is_connected(&self, account_id: &str) -> bool {
        let guard = match self.handles.lock() {
            Ok(g) => g,
            Err(_) => return false,
        };
        guard
            .get(account_id)
            .map(|h| h.connected.load(Ordering::Relaxed) && !h.task.is_finished())
            .unwrap_or(false)
    }

    pub fn active_count(&self) -> usize {
        let guard = match self.handles.lock() {
            Ok(g) => g,
            Err(_) => return 0,
        };
        guard
            .values()
            .filter(|h| h.connected.load(Ordering::Relaxed) && !h.task.is_finished())
            .count()
    }

    pub fn send_message(
        &self,
        account_id: &str,
        chat_id: &str,
        to_user_id: &str,
        text: &str,
    ) -> bool {
        let guard = match self.handles.lock() {
            Ok(g) => g,
            Err(_) => return false,
        };
        let Some(handle) = guard.get(account_id) else {
            return false;
        };
        if !handle.connected.load(Ordering::Relaxed) {
            return false;
        }
        let msg = send_message_msg(chat_id, &handle.my_id, to_user_id, text);
        handle.tx.send(msg.to_string()).is_ok()
    }

    pub fn send_image_message(
        &self,
        account_id: &str,
        chat_id: &str,
        to_user_id: &str,
        image_url: &str,
        width: u32,
        height: u32,
    ) -> bool {
        let guard = match self.handles.lock() {
            Ok(g) => g,
            Err(_) => return false,
        };
        let Some(handle) = guard.get(account_id) else {
            return false;
        };
        if !handle.connected.load(Ordering::Relaxed) {
            return false;
        }
        let msg =
            send_image_message_msg(chat_id, &handle.my_id, to_user_id, image_url, width, height);
        handle.tx.send(msg.to_string()).is_ok()
    }

    async fn open_request_ws(
        &self,
        account_id: &str,
    ) -> Result<
        (
            tokio_tungstenite::WebSocketStream<
                tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>,
            >,
            String,
            String,
        ),
        String,
    > {
        let cookies = self
            .backend
            .get_cookies(account_id)
            .ok_or_else(|| "账号缺少 cookies".to_string())?;
        let my_id = get_user_id_from_cookies(&cookies)
            .ok_or_else(|| "Cookie 中缺少必需的 unb 字段".to_string())?;
        let device_id = generate_device_id(&my_id);
        let token_manager = TokenManager::new(
            self.backend.clone(),
            self.http.clone(),
            account_id.to_string(),
            device_id.clone(),
        );
        let token = token_manager
            .refresh()
            .await
            .ok_or_else(|| "获取 Token 失败（Cookie 可能已过期或网络异常）".to_string())?;
        let cookies = self.backend.get_cookies(account_id).unwrap_or(cookies);

        let mut request = WS_URL
            .into_client_request()
            .map_err(|e| format!("构建 WebSocket 请求失败: {e}"))?;
        {
            let headers = request.headers_mut();
            headers.insert(
                "cookie",
                HeaderValue::from_str(&cookies).map_err(|e| format!("Cookie 无效: {e}"))?,
            );
            headers.insert(
                "origin",
                HeaderValue::from_static("https://www.goofish.com"),
            );
            headers.insert(
                "user-agent",
                HeaderValue::from_str(USER_AGENT).map_err(|e| format!("UA 无效: {e}"))?,
            );
        }
        let (mut stream, _) = connect_async(request)
            .await
            .map_err(|e| format!("连接闲鱼消息服务失败: {e}"))?;
        stream
            .send(WsMessage::Text(
                registration_msg(&token, &device_id).to_string().into(),
            ))
            .await
            .map_err(|e| format!("发送注册消息失败: {e}"))?;
        tokio::time::sleep(Duration::from_millis(600)).await;
        stream
            .send(WsMessage::Text(
                sync_status_msg(gcbot_core::ids::now_ms())
                    .to_string()
                    .into(),
            ))
            .await
            .map_err(|e| format!("发送同步状态失败: {e}"))?;
        Ok((stream, my_id, device_id))
    }

    async fn ws_request(
        write: &mut futures_util::stream::SplitSink<
            tokio_tungstenite::WebSocketStream<
                tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>,
            >,
            WsMessage,
        >,
        read: &mut futures_util::stream::SplitStream<
            tokio_tungstenite::WebSocketStream<
                tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>,
            >,
        >,
        request: Value,
        mid: &str,
        timeout: Duration,
    ) -> Result<Value, String> {
        write
            .send(WsMessage::Text(request.to_string().into()))
            .await
            .map_err(|e| format!("发送请求失败: {e}"))?;
        let fut = async {
            loop {
                let incoming = read.next().await;
                let Some(Ok(WsMessage::Text(text))) = incoming else {
                    return Err("WebSocket 连接已关闭".to_string());
                };
                let value: Value = match serde_json::from_str(text.as_str()) {
                    Ok(v) => v,
                    Err(_) => continue,
                };
                let lwp = value.get("lwp").and_then(|v| v.as_str()).unwrap_or("");
                // 服务端 /s/vulcan 表示 IM 会话已就绪，此时重新发送当前请求
                if lwp == "/s/vulcan" {
                    let _ = write
                        .send(WsMessage::Text(request.to_string().into()))
                        .await;
                }
                if let Some(headers) = value.get("headers") {
                    if lwp.starts_with("/s/") || lwp == "/p" {
                        let _ = write
                            .send(WsMessage::Text(ack_msg(Some(headers)).to_string().into()))
                            .await;
                    }
                }
                let resp_mid = value
                    .pointer("/headers/mid")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                if resp_mid == mid {
                    return Ok(value);
                }
            }
        };
        tokio::time::timeout(timeout, fut)
            .await
            .map_err(|_| "等待闲鱼响应超时".to_string())?
    }

    pub async fn fetch_history(
        &self,
        account_id: &str,
        chat_id: &str,
        page_size: i64,
        max_pages: usize,
    ) -> Result<Vec<HistoryMessage>, String> {
        let (stream, my_id, _) = self.open_request_ws(account_id).await?;
        let (mut write, mut read) = stream.split();
        let mut out = Vec::new();
        let mut cursor = 9_007_199_254_740_991i64;
        for _ in 0..max_pages.max(1) {
            let mid = generate_mid();
            let request = list_user_messages_msg(chat_id, cursor, page_size, &mid);
            let response = Self::ws_request(
                &mut write,
                &mut read,
                request,
                &mid,
                Duration::from_secs(15),
            )
            .await?;
            let body = match response.get("body").cloned().unwrap_or(Value::Null) {
                Value::String(text) => serde_json::from_str::<Value>(&text).unwrap_or(Value::Null),
                value => value,
            };
            let now = gcbot_core::ids::now_ms();
            if let Some(items) = body.get("userMessageModels").and_then(|v| v.as_array()) {
                for item in items {
                    if let Some(msg) = parse_history_message(item, &my_id, now) {
                        out.push(msg);
                    }
                }
            }
            let has_more = body
                .get("hasMore")
                .map(|v| match v {
                    Value::Bool(b) => *b,
                    Value::Number(n) => n.as_i64().unwrap_or(0) != 0,
                    Value::String(s) => s == "1" || s.eq_ignore_ascii_case("true"),
                    _ => false,
                })
                .unwrap_or(false);
            if !has_more {
                break;
            }
            let next = body.get("nextCursor").and_then(value_to_i64);
            match next {
                Some(n) if n > 0 && n != cursor => cursor = n,
                _ => break,
            }
        }
        let _ = write.close().await;
        Ok(out)
    }

    pub async fn create_chat(
        &self,
        account_id: &str,
        to_user_id: &str,
        item_id: Option<&str>,
    ) -> Result<String, String> {
        let (stream, my_id, _) = self.open_request_ws(account_id).await?;
        let (mut write, mut read) = stream.split();
        let mid = generate_mid();
        let request = crate::wire::create_chat_msg(&my_id, to_user_id, item_id, &mid);
        let response = Self::ws_request(
            &mut write,
            &mut read,
            request,
            &mid,
            Duration::from_secs(15),
        )
        .await?;
        let _ = write.close().await;
        let cid = find_conversation_cid(&response)
            .ok_or_else(|| "创建会话失败：闲鱼未返回会话编号".to_string())?;
        let chat_id = cid.split('@').next().unwrap_or(&cid).trim().to_string();
        if chat_id.is_empty() {
            return Err("创建会话失败：会话编号为空".to_string());
        }
        Ok(chat_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_history_message_time_and_image() {
        let item = serde_json::json!({
            "message": {
                "messageId": "m3",
                "cid": "47000000001@goofish",
                "createAt": 1789990000900i64,
                "extension": {
                    "reminderTitle": "测试买家",
                    "senderUserId": "2200000999",
                    "reminderContent": "[图片]"
                },
                "content": {
                    "contentType": 101,
                    "custom": {
                        "type": 2,
                        "data": "eyJjb250ZW50VHlwZSI6IDIsICJpbWFnZSI6IHsicGljcyI6IFt7InR5cGUiOiAwLCAidXJsIjogImh0dHBzOi8vaW1nLmFsaWNkbi5jb20vZmFrZS5wbmciLCAid2lkdGgiOiAxMDAsICJoZWlnaHQiOiA4MH1dfX0="
                    }
                }
            }
        });
        let parsed = parse_history_message(&item, "self", 1).unwrap();
        assert_eq!(parsed.direction, "in");
        assert_eq!(parsed.msg_id.as_deref(), Some("m3"));
        assert_eq!(parsed.platform_time_at, 1789990000900);
        assert_eq!(parsed.message_type, "image");
        assert_eq!(
            parsed.media_url.as_deref(),
            Some("https://img.alicdn.com/fake.png")
        );
    }

    #[test]
    fn history_request_ack_preserves_headers() {
        let headers =
            serde_json::json!({"mid": "m1", "sid": "s1", "app-key": "k", "ua": "u", "dt": "j"});
        let ack = ack_msg(Some(&headers));
        assert_eq!(ack["headers"]["app-key"], "k");
        assert_eq!(ack["headers"]["ua"], "u");
        assert_eq!(ack["headers"]["dt"], "j");
    }
}
