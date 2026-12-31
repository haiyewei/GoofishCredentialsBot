/// 协议层回调接口：由 automation / server 实现，避免 goofish 依赖存储层。
pub trait GoofishBackend: Send + Sync {
    fn get_cookies(&self, account_id: &str) -> Option<String>;
    fn save_cookies(&self, account_id: &str, cookies: &str);
    fn set_connected(&self, account_id: &str, connected: bool, error: Option<&str>);
    fn set_heartbeat(&self, account_id: &str);
    fn set_token_refresh(&self, account_id: &str);
}
