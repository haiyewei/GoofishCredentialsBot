use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AutoSellRule {
    pub id: i64,
    pub account_id: Option<String>,
    pub name: String,
    pub enabled: bool,
    pub priority: i32,
    pub item_id: Option<String>,
    pub trigger_on: String,
    pub delivery_type: String,
    pub delivery_content: Option<String>,
    pub api_config: Option<Value>,
    pub workflow_id: Option<i64>,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StockItem {
    pub id: i64,
    pub rule_id: i64,
    pub content: String,
    pub status: String,
    pub used_order_id: Option<String>,
    pub used_at: Option<i64>,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct StockStats {
    pub total: i64,
    pub used: i64,
    pub available: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeliveryLog {
    pub id: i64,
    pub rule_id: Option<i64>,
    pub order_id: Option<String>,
    pub account_id: Option<String>,
    pub delivery_type: Option<String>,
    pub content_snapshot: Option<String>,
    pub status: String,
    pub error_message: Option<String>,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiConfig {
    pub url: String,
    pub method: Option<String>,
    pub headers: Option<std::collections::HashMap<String, String>>,
    pub body: Option<String>,
    pub response_field: Option<String>,
}
