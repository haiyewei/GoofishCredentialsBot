use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Conversation {
    pub id: i64,
    pub account_id: String,
    pub chat_id: String,
    pub buyer_id: Option<String>,
    pub buyer_name: Option<String>,
    pub buyer_avatar_url: Option<String>,
    pub last_message: Option<String>,
    pub last_message_at: i64,
    pub unread_count: i64,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserAvatar {
    pub user_id: String,
    pub display_name: Option<String>,
    pub avatar_url: Option<String>,
    pub ip_location: Option<String>,
    pub introduction: Option<String>,
    pub updated_at: i64,
}
