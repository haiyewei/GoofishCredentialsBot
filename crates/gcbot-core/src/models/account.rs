use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Account {
    pub id: String,
    pub name: String,
    pub platform_user_id: Option<String>,
    pub nickname: Option<String>,
    pub avatar_url: Option<String>,
    pub enabled: bool,
    pub remark: String,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AccountStatus {
    pub account_id: String,
    pub connected: bool,
    pub last_heartbeat_at: Option<i64>,
    pub last_token_refresh_at: Option<i64>,
    pub last_error: Option<String>,
    pub connected_at: Option<i64>,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountView {
    #[serde(flatten)]
    pub account: Account,
    pub status: AccountStatus,
    pub has_cookies: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GoodsItem {
    pub item_id: String,
    pub title: String,
    pub price: Option<String>,
    pub image_url: Option<String>,
    pub status: Option<String>,
}
