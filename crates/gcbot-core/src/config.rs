use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub host: String,
    pub port: u16,
    pub db_path: String,
    pub data_dir: String,
    pub log_dir: String,
    pub log_level: String,
    pub log_retention_days: i64,
    pub session_ttl_hours: i64,
    /// 32-byte AES master key (derived from APP_SECRET_KEY or generated key file)
    pub master_key: Vec<u8>,
    /// 1 if the key is auto-generated/dev, 0 if from env
    pub dev_key: bool,
    /// 是否给 Session Cookie 添加 Secure 标记
    pub cookie_secure: bool,
    /// 是否信任反向代理的 X-Forwarded-For / X-Forwarded-Proto
    pub trust_proxy: bool,
}

impl AppConfig {
    pub fn bind_addr(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }
}
