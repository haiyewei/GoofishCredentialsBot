use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use gcbot_core::events::WsEvent;
use gcbot_goofish::{ClientManager, IncomingMessage};
use gcbot_storage::Db;
use serde_json::Value;
use tokio::sync::{broadcast, mpsc};

use crate::backend::{build_backend, DbGoofishBackend};
use crate::qr_login::PendingQrLogin;

pub struct AppServices {
    pub db: Db,
    pub master_key: [u8; 32],
    pub backend: Arc<DbGoofishBackend>,
    pub http: reqwest::Client,
    pub manager: Arc<ClientManager>,
    pub ws_tx: broadcast::Sender<WsEvent>,
    pub qr_sessions: Mutex<HashMap<String, PendingQrLogin>>,
    incoming_rx: Mutex<Option<mpsc::UnboundedReceiver<IncomingMessage>>>,
}

impl AppServices {
    pub fn new(db: Db, master_key: [u8; 32]) -> Arc<Self> {
        let backend = build_backend(db.clone(), master_key);
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());
        let (incoming_tx, incoming_rx) = mpsc::unbounded_channel::<IncomingMessage>();
        let manager = Arc::new(ClientManager::new(
            backend.clone(),
            http.clone(),
            incoming_tx,
        ));
        let (ws_tx, _) = broadcast::channel::<WsEvent>(256);
        Arc::new(Self {
            db,
            master_key,
            backend,
            http,
            manager,
            ws_tx,
            qr_sessions: Mutex::new(HashMap::new()),
            incoming_rx: Mutex::new(Some(incoming_rx)),
        })
    }

    pub fn subscribe_events(&self) -> broadcast::Receiver<WsEvent> {
        self.ws_tx.subscribe()
    }

    pub fn emit(&self, event: &str, payload: Value) {
        let _ = self.ws_tx.send(WsEvent::new(event, payload));
    }

    pub fn spawn_pipeline(self: &Arc<Self>) {
        let rx = self
            .incoming_rx
            .lock()
            .ok()
            .and_then(|mut guard| guard.take());
        let Some(mut rx) = rx else { return };
        let services = self.clone();
        tokio::spawn(async move {
            while let Some(incoming) = rx.recv().await {
                let svc = services.clone();
                tokio::spawn(async move {
                    if let Err(e) = svc.handle_incoming(incoming).await {
                        tracing::error!("处理消息流水线失败: {e}");
                    }
                });
            }
        });
    }
}
