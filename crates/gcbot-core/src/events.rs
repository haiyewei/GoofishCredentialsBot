use serde::{Deserialize, Serialize};
use serde_json::Value;

/// 内部统一消息模型（协议层 -> 自动化层）
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatMessage {
    pub account_id: String,
    pub chat_id: String,
    pub sender_id: String,
    pub sender_name: String,
    pub content: String,
    pub msg_id: Option<String>,
    pub platform_time_at: Option<i64>,
    pub order_id: Option<String>,
    pub order_status: Option<String>,
    pub is_order_message: bool,
}

/// 推送给前端的 WebSocket 事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WsEvent {
    pub event: String,
    pub payload: Value,
}

impl WsEvent {
    pub fn new(event: impl Into<String>, payload: Value) -> Self {
        Self {
            event: event.into(),
            payload,
        }
    }
}
