use serde::{Deserialize, Serialize};

pub mod order_status {
    pub const PENDING_PAYMENT: &str = "pending_payment";
    pub const PAID: &str = "paid";
    pub const PENDING_SHIPMENT: &str = "pending_shipment";
    pub const PENDING_RECEIPT: &str = "pending_receipt";
    pub const COMPLETED: &str = "completed";
    pub const CLOSED: &str = "closed";
    pub const UNKNOWN: &str = "unknown";
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Order {
    pub order_id: String,
    pub account_id: String,
    pub conversation_id: Option<i64>,
    pub chat_id: Option<String>,
    pub item_id: Option<String>,
    pub item_title: Option<String>,
    pub item_image_url: Option<String>,
    pub price_cents: Option<i64>,
    pub currency: String,
    pub quantity: i64,
    pub buyer_id: Option<String>,
    pub buyer_nickname: Option<String>,
    pub platform_status: Option<i64>,
    pub status_key: String,
    pub status_text: Option<String>,
    pub order_at: Option<i64>,
    pub pay_at: Option<i64>,
    pub ship_at: Option<i64>,
    pub complete_at: Option<i64>,
    pub created_at: i64,
    pub updated_at: i64,
}

/// 从订单详情 API 解析出的字段（用于 upsert / 状态变化判断）
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OrderDetail {
    pub order_id: String,
    pub item_id: Option<String>,
    pub item_title: Option<String>,
    pub item_image_url: Option<String>,
    pub price_cents: Option<i64>,
    pub quantity: Option<i64>,
    pub buyer_id: Option<String>,
    pub buyer_nickname: Option<String>,
    pub platform_status: Option<i64>,
    pub status_key: Option<String>,
    pub status_text: Option<String>,
    pub order_at: Option<i64>,
    pub pay_at: Option<i64>,
    pub ship_at: Option<i64>,
    pub complete_at: Option<i64>,
}
