use gcbot_core::error::AppResult;
use gcbot_core::ids::now_ms;
use gcbot_core::models::SettingsView;
use gcbot_storage::db_err;
use serde_json::{json, Value};

use crate::services::AppServices;

impl AppServices {
    pub fn get_settings_view(&self) -> AppResult<SettingsView> {
        let mut view = SettingsView::default();
        if let Some(v) = self.db.get_setting("ai.enabled")? {
            view.ai_enabled = v == "true" || v == "1";
        }
        if let Some(v) = self.db.get_setting("ai.base_url")? {
            view.ai_base_url = v;
        }
        if let Some(v) = self.db.get_setting("ai.model")? {
            view.ai_model = v;
        }
        if let Some(v) = self.db.get_setting("ai.system_prompt")? {
            view.ai_system_prompt = v;
        }
        if let Some(v) = self.db.get_setting("logging.level")? {
            view.log_level = v;
        }
        if let Some(v) = self.db.get_setting("session.ttl_hours")? {
            if let Ok(n) = v.parse::<i64>() {
                view.session_ttl_hours = n;
            }
        }
        if let Some(v) = self.db.get_setting("app.timezone")? {
            view.app_timezone = v;
        }
        view.ai_api_key_configured = self.db.get_secret("ai.api_key")?.is_some();
        Ok(view)
    }

    pub fn update_settings(
        &self,
        payload: &Value,
        user_id: Option<i64>,
    ) -> AppResult<SettingsView> {
        let now = now_ms();
        let get_bool = |key: &str| payload.get(key).and_then(|v| v.as_bool());
        let get_str = |key: &str| payload.get(key).and_then(|v| v.as_str());
        if let Some(v) = get_bool("aiEnabled") {
            self.db
                .set_setting("ai.enabled", if v { "true" } else { "false" }, user_id, now)?;
        }
        if let Some(v) = get_str("aiBaseUrl") {
            let trimmed = v.trim();
            if !trimmed.is_empty() {
                let parsed = url::Url::parse(trimmed)
                    .map_err(|_| gcbot_core::AppError::BadRequest("AI Base URL 格式无效".into()))?;
                if !matches!(parsed.scheme(), "http" | "https") {
                    return Err(gcbot_core::AppError::BadRequest(
                        "AI Base URL 仅支持 http/https".into(),
                    ));
                }
            }
            self.db.set_setting("ai.base_url", trimmed, user_id, now)?;
        }
        if let Some(v) = get_str("aiModel") {
            self.db.set_setting("ai.model", v.trim(), user_id, now)?;
        }
        if let Some(v) = get_str("aiSystemPrompt") {
            self.db.set_setting("ai.system_prompt", v, user_id, now)?;
        }
        if let Some(v) = get_str("aiApiKey") {
            if !v.trim().is_empty() {
                let (cipher, nonce) =
                    gcbot_core::security::encrypt_secret(&self.master_key, v.trim())?;
                self.db
                    .set_secret("ai.api_key", &cipher, &nonce, 1, user_id, now)?;
            }
        }
        if payload.get("clearAiApiKey").and_then(|v| v.as_bool()) == Some(true) {
            self.db.delete_secret("ai.api_key")?;
        }
        if let Some(v) = get_str("logLevel") {
            self.db.set_setting("logging.level", v, user_id, now)?;
        }
        if let Some(v) = payload.get("sessionTtlHours").and_then(|v| v.as_i64()) {
            if (1..=24 * 365).contains(&v) {
                self.db
                    .set_setting("session.ttl_hours", &v.to_string(), user_id, now)?;
            }
        }
        if let Some(v) = get_str("appTimezone") {
            self.db.set_setting("app.timezone", v, user_id, now)?;
        }
        self.get_settings_view()
    }

    pub fn dashboard_stats(&self) -> AppResult<Value> {
        let db = &self.db;
        let total_accounts: i64 = db.with_conn(|c| {
            c.query_row("SELECT COUNT(*) FROM accounts", [], |r| r.get(0))
                .map_err(db_err)
        })?;
        let connected_accounts = self.manager.active_count() as i64;
        let conversations: i64 = db.with_conn(|c| {
            c.query_row("SELECT COUNT(*) FROM conversations", [], |r| r.get(0))
                .map_err(db_err)
        })?;
        let messages: i64 = db.with_conn(|c| {
            c.query_row("SELECT COUNT(*) FROM messages", [], |r| r.get(0))
                .map_err(db_err)
        })?;
        let orders: i64 = db.with_conn(|c| {
            c.query_row("SELECT COUNT(*) FROM orders", [], |r| r.get(0))
                .map_err(db_err)
        })?;
        let pending_shipment: i64 = db.with_conn(|c| {
            c.query_row(
                "SELECT COUNT(*) FROM orders WHERE status_key = 'pending_shipment'",
                [],
                |r| r.get(0),
            )
            .map_err(db_err)
        })?;
        let workflows: i64 = db.with_conn(|c| {
            c.query_row("SELECT COUNT(*) FROM workflows", [], |r| r.get(0))
                .map_err(db_err)
        })?;
        let active_executions: i64 = db.with_conn(|c| {
            c.query_row(
                "SELECT COUNT(*) FROM workflow_executions WHERE status IN ('pending','running','waiting')",
                [],
                |r| r.get(0),
            )
            .map_err(db_err)
        })?;
        let deliveries_success: i64 = db.with_conn(|c| {
            c.query_row(
                "SELECT COUNT(*) FROM delivery_logs WHERE status = 'success'",
                [],
                |r| r.get(0),
            )
            .map_err(db_err)
        })?;
        let statuses = self.db.list_account_statuses()?;
        Ok(json!({
            "accountsTotal": total_accounts,
            "accountsConnected": connected_accounts,
            "conversations": conversations,
            "messages": messages,
            "orders": orders,
            "pendingShipment": pending_shipment,
            "workflows": workflows,
            "activeExecutions": active_executions,
            "deliveriesSuccess": deliveries_success,
            "accountStatuses": statuses,
        }))
    }
}
