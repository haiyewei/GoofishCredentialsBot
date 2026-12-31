use gcbot_ai::AiConfig;
use gcbot_core::error::AppResult;
use gcbot_core::ids::now_ms;

use crate::services::AppServices;

pub const AI_KEYS: &[(&str, &str)] = &[
    ("ai.enabled", "false"),
    ("ai.base_url", "https://api.openai.com/v1"),
    ("ai.model", "gpt-4o-mini"),
    ("ai.system_prompt", ""),
    ("logging.level", "info"),
    ("session.ttl_hours", "168"),
    ("app.timezone", "Asia/Shanghai"),
];

impl AppServices {
    pub fn load_ai_config(&self) -> AppResult<AiConfig> {
        let enabled = self
            .db
            .get_setting("ai.enabled")?
            .map(|v| v == "true" || v == "1")
            .unwrap_or(false);
        let base_url = self
            .db
            .get_setting("ai.base_url")?
            .unwrap_or_else(|| "https://api.openai.com/v1".into());
        let model = self
            .db
            .get_setting("ai.model")?
            .unwrap_or_else(|| "gpt-4o-mini".into());
        let system_prompt = self.db.get_setting("ai.system_prompt")?.unwrap_or_default();
        let api_key = match self.db.get_secret("ai.api_key")? {
            Some((cipher, nonce, _v)) => {
                gcbot_core::security::decrypt_secret(&self.master_key, &cipher, &nonce)
                    .unwrap_or_default()
            }
            None => String::new(),
        };
        Ok(AiConfig {
            enabled,
            base_url,
            api_key,
            model,
            system_prompt,
        })
    }

    pub fn save_ai_settings(
        &self,
        enabled: Option<bool>,
        base_url: Option<&str>,
        model: Option<&str>,
        system_prompt: Option<&str>,
        api_key: Option<&str>,
        updated_by: Option<i64>,
    ) -> AppResult<()> {
        let now = now_ms();
        if let Some(v) = enabled {
            self.db.set_setting(
                "ai.enabled",
                if v { "true" } else { "false" },
                updated_by,
                now,
            )?;
        }
        if let Some(v) = base_url {
            self.db
                .set_setting("ai.base_url", v.trim(), updated_by, now)?;
        }
        if let Some(v) = model {
            self.db.set_setting("ai.model", v.trim(), updated_by, now)?;
        }
        if let Some(v) = system_prompt {
            self.db
                .set_setting("ai.system_prompt", v, updated_by, now)?;
        }
        if let Some(key) = api_key {
            if !key.trim().is_empty() {
                let (cipher, nonce) =
                    gcbot_core::security::encrypt_secret(&self.master_key, key.trim())?;
                self.db
                    .set_secret("ai.api_key", &cipher, &nonce, 1, updated_by, now)?;
            }
        }
        Ok(())
    }

    pub async fn test_ai_connection(&self) -> Result<(), String> {
        let cfg = self.load_ai_config().map_err(|e| e.to_string())?;
        let mut cfg = cfg;
        cfg.enabled = true;
        gcbot_ai::test_connection(&self.http, &cfg).await
    }
}

pub fn settings_default_fill() -> Vec<(&'static str, &'static str)> {
    AI_KEYS.to_vec()
}
