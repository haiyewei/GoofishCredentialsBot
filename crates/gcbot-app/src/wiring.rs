use std::sync::Arc;

use gcbot_api::AppState;
use gcbot_automation::AppServices;
use gcbot_storage::Db;

pub fn build_app_state(db: Db, config: Arc<gcbot_core::config::AppConfig>) -> AppState {
    let master_key: [u8; 32] = config
        .master_key
        .as_slice()
        .try_into()
        .expect("master key must be 32 bytes");
    let services = AppServices::new(db, master_key);
    services.spawn_pipeline();
    AppState::new(services, config)
}
