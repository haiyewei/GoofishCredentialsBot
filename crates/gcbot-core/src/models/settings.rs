use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsView {
    pub ai_enabled: bool,
    pub ai_base_url: String,
    pub ai_model: String,
    pub ai_system_prompt: String,
    pub ai_api_key_configured: bool,
    pub log_level: String,
    pub session_ttl_hours: i64,
    pub app_timezone: String,
}

impl Default for SettingsView {
    fn default() -> Self {
        Self {
            ai_enabled: false,
            ai_base_url: "https://api.openai.com/v1".into(),
            ai_model: "gpt-4o-mini".into(),
            ai_system_prompt: String::new(),
            ai_api_key_configured: false,
            log_level: "info".into(),
            session_ttl_hours: 24 * 7,
            app_timezone: "Asia/Shanghai".into(),
        }
    }
}
