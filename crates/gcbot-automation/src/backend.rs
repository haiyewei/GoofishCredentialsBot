use gcbot_core::ids::now_ms;
use gcbot_goofish::GoofishBackend;
use gcbot_storage::Db;
use std::sync::Arc;

pub struct DbGoofishBackend {
    pub db: Db,
    pub master_key: [u8; 32],
}

impl GoofishBackend for DbGoofishBackend {
    fn get_cookies(&self, account_id: &str) -> Option<String> {
        let (cipher, nonce, _version) = self.db.get_account_cookies(account_id).ok()??;
        gcbot_core::security::decrypt_secret(&self.master_key, &cipher, &nonce).ok()
    }

    fn save_cookies(&self, account_id: &str, cookies: &str) {
        if let Ok((cipher, nonce)) = gcbot_core::security::encrypt_secret(&self.master_key, cookies)
        {
            let _ = self
                .db
                .set_account_cookies(account_id, &cipher, &nonce, 1, now_ms());
        }
    }

    fn set_connected(&self, account_id: &str, connected: bool, error: Option<&str>) {
        if let Err(e) = self
            .db
            .set_connected(account_id, connected, error, now_ms())
        {
            tracing::warn!("更新账号连接状态失败: {e}");
        }
    }

    fn set_heartbeat(&self, account_id: &str) {
        let _ = self.db.touch_heartbeat(account_id, now_ms());
    }

    fn set_token_refresh(&self, account_id: &str) {
        let _ = self.db.touch_token_refresh(account_id, now_ms());
    }
}

pub fn build_backend(db: Db, master_key: [u8; 32]) -> Arc<DbGoofishBackend> {
    Arc::new(DbGoofishBackend { db, master_key })
}
