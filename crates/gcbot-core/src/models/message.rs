use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Message {
    pub id: i64,
    pub conversation_id: i64,
    pub account_id: String,
    pub chat_id: String,
    pub sender_id: Option<String>,
    pub sender_name: Option<String>,
    pub direction: String,
    pub content: String,
    pub msg_id: Option<String>,
    pub source: String,
    pub platform_time_at: Option<i64>,
    pub created_at: i64,
    pub message_type: String,
    pub media_url: Option<String>,
}
