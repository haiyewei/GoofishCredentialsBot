use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use gcbot_automation::AppServices;
use gcbot_core::config::AppConfig;

#[derive(Clone)]
pub struct AppState {
    pub services: Arc<AppServices>,
    pub config: Arc<AppConfig>,
    pub login_limiter: Arc<Mutex<HashMap<String, (u32, Instant)>>>,
}

impl AppState {
    pub fn new(services: Arc<AppServices>, config: Arc<AppConfig>) -> Self {
        Self {
            services,
            config,
            login_limiter: Arc::new(Mutex::new(HashMap::new())),
        }
    }
}
