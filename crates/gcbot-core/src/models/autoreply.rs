use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AutoReplyRule {
    pub id: i64,
    pub account_id: Option<String>,
    pub name: String,
    pub enabled: bool,
    pub priority: i32,
    pub match_type: String,
    pub match_pattern: String,
    pub reply_content: Option<String>,
    pub exclude_match: bool,
    pub created_at: i64,
    pub updated_at: i64,
}
