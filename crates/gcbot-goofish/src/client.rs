use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use gcbot_core::events::ChatMessage;
use gcbot_core::ids::now_ms;
use reqwest::Client;
use serde_json::Value;
use tokio::sync::{mpsc, oneshot};
use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::http::{HeaderName, HeaderValue};
use tokio_tungstenite::tungstenite::Message;

use crate::backend::GoofishBackend;
use crate::constants::{
    HEARTBEAT_INTERVAL_SECS, MAX_RECONNECT_ATTEMPTS, RECONNECT_DELAY_SECS,
    TOKEN_REFRESH_INTERVAL_SECS, USER_AGENT, WS_URL,
};
use crate::cookies::get_user_id_from_cookies;
use crate::crypto::generate_device_id;
use crate::parser::{decrypt_sync_data, extract_chat_message};
use crate::token::TokenManager;
use crate::wire::{ack_msg, heartbeat_msg, registration_msg, sync_status_msg};

#[derive(Debug, Clone)]
pub struct IncomingMessage {
    pub account_id: String,
    pub message: ChatMessage,
}

pub struct GoofishClient {
    pub account_id: String,
    pub my_id: String,
    pub device_id: String,
    backend: Arc<dyn GoofishBackend>,
    http: Client,
}

struct ConnectOutcome {
    connected_once: bool,
    error: Option<String>,
}

impl GoofishClient {
    pub fn new(
        backend: Arc<dyn GoofishBackend>,
        account_id: String,
        http: Client,
    ) -> Result<Self, String> {
        let cookies = backend
            .get_cookies(&account_id)
            .ok_or_else(|| "账号缺少 cookies".to_string())?;
        let my_id = get_user_id_from_cookies(&cookies)
            .ok_or_else(|| "Cookie 中缺少必需的 unb 字段".to_string())?;
        let device_id = generate_device_id(&my_id);
        Ok(Self {
            account_id,
            my_id,
            device_id,
            backend,
            http,
        })
    }

    pub async fn run(
        self,
        mut outgoing_rx: mpsc::UnboundedReceiver<String>,
        incoming_tx: mpsc::UnboundedSender<IncomingMessage>,
        connected: Arc<AtomicBool>,
        initial_tx: oneshot::Sender<bool>,
        stop: Arc<AtomicBool>,
    ) {
        let mut token_manager = TokenManager::new(
            self.backend.clone(),
            self.http.clone(),
            self.account_id.clone(),
            self.device_id.clone(),
        );
        let mut initial_tx = Some(initial_tx);
        let mut failures: u32 = 0;

        loop {
            if stop.load(Ordering::Relaxed) {
                break;
            }
            let outcome = self
                .connect_once(
                    &mut token_manager,
                    &mut outgoing_rx,
                    &incoming_tx,
                    &connected,
                    &mut initial_tx,
                )
                .await;
            connected.store(false, Ordering::Relaxed);
            self.backend
                .set_connected(&self.account_id, false, outcome.error.as_deref());

            if stop.load(Ordering::Relaxed) {
                break;
            }
            if outcome.connected_once {
                failures = 0;
            } else {
                failures += 1;
            }
            if failures >= MAX_RECONNECT_ATTEMPTS {
                tracing::warn!("[{}] 达到最大重连次数，停止重连", self.account_id);
                break;
            }
            tokio::time::sleep(Duration::from_secs(RECONNECT_DELAY_SECS)).await;
        }
    }

    async fn connect_once(
        &self,
        token_manager: &mut TokenManager,
        outgoing_rx: &mut mpsc::UnboundedReceiver<String>,
        incoming_tx: &mpsc::UnboundedSender<IncomingMessage>,
        connected: &Arc<AtomicBool>,
        initial_tx: &mut Option<oneshot::Sender<bool>>,
    ) -> ConnectOutcome {
        let Some(token) = token_manager.refresh().await else {
            let msg = "获取 Token 失败（Cookie 可能已过期或网络异常）";
            tracing::error!("[{}] {msg}", self.account_id);
            self.backend
                .set_connected(&self.account_id, false, Some(msg));
            if let Some(tx) = initial_tx.take() {
                let _ = tx.send(false);
            }
            return ConnectOutcome {
                connected_once: false,
                error: Some(msg.into()),
            };
        };

        // 通过 IntoClientRequest 自动生成 Host/Connection/Upgrade/Sec-WebSocket-Key/Version
        let mut request = match WS_URL.into_client_request() {
            Ok(r) => r,
            Err(e) => {
                let msg = format!("构建 WebSocket 请求失败: {e}");
                tracing::error!("[{}] {msg}", self.account_id);
                self.backend
                    .set_connected(&self.account_id, false, Some(&msg));
                if let Some(tx) = initial_tx.take() {
                    let _ = tx.send(false);
                }
                return ConnectOutcome {
                    connected_once: false,
                    error: Some(msg),
                };
            }
        };
        for (k, v) in [
            ("Accept-Encoding", "gzip, deflate, br, zstd"),
            ("Accept-Language", "zh-CN,zh;q=0.9"),
            ("Cache-Control", "no-cache"),
            ("Origin", "https://www.goofish.com"),
            ("Pragma", "no-cache"),
            ("User-Agent", USER_AGENT),
        ] {
            if let (Ok(name), Ok(value)) = (
                HeaderName::from_bytes(k.as_bytes()),
                HeaderValue::from_str(v),
            ) {
                request.headers_mut().insert(name, value);
            }
        }

        let (ws, _resp) = match connect_async(request).await {
            Ok(v) => v,
            Err(e) => {
                let msg = format!("WebSocket 连接失败: {e}");
                tracing::error!("[{}] {msg}", self.account_id);
                self.backend
                    .set_connected(&self.account_id, false, Some(&msg));
                if let Some(tx) = initial_tx.take() {
                    let _ = tx.send(false);
                }
                return ConnectOutcome {
                    connected_once: false,
                    error: Some(msg),
                };
            }
        };

        let (mut write, mut read) = ws.split();

        // 注册 + 同步状态
        let reg = registration_msg(&token, &self.device_id);
        if let Err(e) = write.send(Message::Text(reg.to_string().into())).await {
            let msg = format!("发送注册消息失败: {e}");
            tracing::error!("[{}] {msg}", self.account_id);
            self.backend
                .set_connected(&self.account_id, false, Some(&msg));
            if let Some(tx) = initial_tx.take() {
                let _ = tx.send(false);
            }
            return ConnectOutcome {
                connected_once: false,
                error: Some(msg),
            };
        }
        tokio::time::sleep(Duration::from_millis(1000)).await;
        let sync = sync_status_msg(now_ms());
        if let Err(e) = write.send(Message::Text(sync.to_string().into())).await {
            let msg = format!("发送同步状态失败: {e}");
            tracing::error!("[{}] {msg}", self.account_id);
            self.backend
                .set_connected(&self.account_id, false, Some(&msg));
            if let Some(tx) = initial_tx.take() {
                let _ = tx.send(false);
            }
            return ConnectOutcome {
                connected_once: false,
                error: Some(msg),
            };
        }

        connected.store(true, Ordering::Relaxed);
        self.backend.set_connected(&self.account_id, true, None);
        if let Some(tx) = initial_tx.take() {
            let _ = tx.send(true);
        }
        tracing::info!("[{}] WebSocket 已连接并完成注册", self.account_id);

        let mut heartbeat = tokio::time::interval_at(
            tokio::time::Instant::now() + Duration::from_secs(HEARTBEAT_INTERVAL_SECS),
            Duration::from_secs(HEARTBEAT_INTERVAL_SECS),
        );
        heartbeat.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        let mut token_refresh = tokio::time::interval_at(
            tokio::time::Instant::now() + Duration::from_secs(TOKEN_REFRESH_INTERVAL_SECS),
            Duration::from_secs(TOKEN_REFRESH_INTERVAL_SECS),
        );
        token_refresh.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);

        loop {
            tokio::select! {
                incoming = read.next() => {
                    match incoming {
                        Some(Ok(Message::Text(text))) => {
                            if let Some(ack_text) = self.handle_text_message(text.as_str(), incoming_tx).await {
                                let _ = write.send(Message::Text(ack_text.into())).await;
                            }
                        }
                        Some(Ok(Message::Close(_))) | None => {
                            tracing::warn!("[{}] WebSocket 连接关闭", self.account_id);
                            return ConnectOutcome { connected_once: true, error: None };
                        }
                        Some(Ok(_)) => {}
                        Some(Err(e)) => {
                            tracing::warn!("[{}] WebSocket 读取错误: {e}", self.account_id);
                            return ConnectOutcome { connected_once: true, error: Some(e.to_string()) };
                        }
                    }
                }
                out = outgoing_rx.recv() => {
                    if let Some(text) = out {
                        if let Err(e) = write.send(Message::Text(text.into())).await {
                            return ConnectOutcome { connected_once: true, error: Some(e.to_string()) };
                        }
                    }
                }
                _ = heartbeat.tick() => {
                    let msg = heartbeat_msg();
                    if write.send(Message::Text(msg.to_string().into())).await.is_ok() {
                        self.backend.set_heartbeat(&self.account_id);
                    }
                }
                _ = token_refresh.tick() => {
                    if let Some(_new_token) = token_manager.refresh().await {
                        self.backend.set_token_refresh(&self.account_id);
                    }
                }
            }
        }
    }

    async fn handle_text_message(
        &self,
        text: &str,
        incoming_tx: &mpsc::UnboundedSender<IncomingMessage>,
    ) -> Option<String> {
        let value: Value = match serde_json::from_str(text) {
            Ok(v) => v,
            Err(e) => {
                tracing::debug!("[{}] 解析 WS 消息失败: {e}", self.account_id);
                return None;
            }
        };
        if value.get("code").and_then(|v| v.as_i64()) == Some(200) {
            return None;
        }
        let lwp = value
            .get("lwp")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        if lwp == "/r" {
            let code = value
                .pointer("/headers/code")
                .and_then(|v| {
                    v.as_str()
                        .map(|s| s.to_string())
                        .or_else(|| v.as_i64().map(|n| n.to_string()))
                })
                .unwrap_or_default();
            if code != "200" {
                tracing::error!("[{}] WebSocket 注册失败: {}", self.account_id, value);
            }
            return None;
        }

        let is_sync = lwp == "/s/sync" || lwp.to_lowercase().contains("/sync");
        let is_push = lwp == "/p";
        if !is_sync && !is_push {
            return None;
        }

        let headers = value.get("headers");
        let ack = ack_msg(headers).to_string();

        if let Some(body) = value.get("body") {
            let mut data_list: Vec<Value> = Vec::new();
            if let Some(arr) = body
                .get("syncPushPackage")
                .and_then(|p| p.get("data"))
                .and_then(|d| d.as_array())
            {
                data_list.extend(arr.iter().cloned());
            } else if let Some(arr) = body.get("data").and_then(|d| d.as_array()) {
                data_list.extend(arr.iter().cloned());
            } else if let Some(arr) = body.as_array() {
                data_list.extend(arr.iter().cloned());
            }

            for item in data_list {
                let data_value = item.get("data").cloned().unwrap_or(item.clone());
                let decrypted = match &data_value {
                    Value::String(s) => decrypt_sync_data(s),
                    Value::Object(_) => {
                        // 有些同步项本身已是解密后的对象
                        if data_value.get("1").is_some() {
                            Some(data_value.clone())
                        } else {
                            None
                        }
                    }
                    _ => None,
                };
                let Some(message) = decrypted else { continue };
                let Some(mut chat) = extract_chat_message(&message, &self.my_id) else {
                    continue;
                };
                chat.account_id = self.account_id.clone();
                let _ = incoming_tx.send(IncomingMessage {
                    account_id: self.account_id.clone(),
                    message: chat,
                });
            }
        }

        Some(ack)
    }
}
