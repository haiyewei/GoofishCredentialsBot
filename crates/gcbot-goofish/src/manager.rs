use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use reqwest::Client;
use tokio::sync::mpsc;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;

use crate::backend::GoofishBackend;
use crate::client::{GoofishClient, IncomingMessage};
use crate::wire::send_message_msg;

struct ClientHandle {
    my_id: String,
    tx: mpsc::UnboundedSender<String>,
    task: JoinHandle<()>,
    connected: Arc<AtomicBool>,
    stop: Arc<AtomicBool>,
}

pub struct ClientManager {
    backend: Arc<dyn GoofishBackend>,
    http: Client,
    incoming_tx: mpsc::UnboundedSender<IncomingMessage>,
    handles: Mutex<HashMap<String, ClientHandle>>,
}

impl ClientManager {
    pub fn new(
        backend: Arc<dyn GoofishBackend>,
        http: Client,
        incoming_tx: mpsc::UnboundedSender<IncomingMessage>,
    ) -> Self {
        Self {
            backend,
            http,
            incoming_tx,
            handles: Mutex::new(HashMap::new()),
        }
    }

    pub fn get_cookies(&self, account_id: &str) -> Option<String> {
        self.backend.get_cookies(account_id)
    }

    pub async fn start_client(&self, account_id: &str) -> Result<(), String> {
        {
            let guard = self
                .handles
                .lock()
                .map_err(|_| "manager lock poisoned".to_string())?;
            if guard.contains_key(account_id) {
                return Err("账号已在运行中".into());
            }
        }

        let client = GoofishClient::new(
            self.backend.clone(),
            account_id.to_string(),
            self.http.clone(),
        )?;
        let my_id = client.my_id.clone();
        let (out_tx, out_rx) = mpsc::unbounded_channel::<String>();
        let (initial_tx, initial_rx) = oneshot::channel::<bool>();
        let connected = Arc::new(AtomicBool::new(false));
        let stop = Arc::new(AtomicBool::new(false));
        let task = tokio::spawn(client.run(
            out_rx,
            self.incoming_tx.clone(),
            connected.clone(),
            initial_tx,
            stop.clone(),
        ));

        let mut timed_out = false;
        let ok = match tokio::time::timeout(Duration::from_secs(20), initial_rx).await {
            Ok(Ok(v)) => v,
            _ => {
                timed_out = true;
                false
            }
        };
        if !ok {
            stop.store(true, Ordering::Relaxed);
            task.abort();
            if timed_out {
                let _ = self
                    .backend
                    .set_connected(account_id, false, Some("连接超时（20 秒）"));
            }
            return Err("连接闲鱼服务失败（请检查 Cookie 与网络）".into());
        }

        let mut guard = self
            .handles
            .lock()
            .map_err(|_| "manager lock poisoned".to_string())?;
        guard.insert(
            account_id.to_string(),
            ClientHandle {
                my_id,
                tx: out_tx,
                task,
                connected,
                stop,
            },
        );
        Ok(())
    }

    pub fn stop_client(&self, account_id: &str) -> bool {
        let handle = {
            let mut guard = match self.handles.lock() {
                Ok(g) => g,
                Err(_) => return false,
            };
            guard.remove(account_id)
        };
        match handle {
            Some(h) => {
                h.stop.store(true, Ordering::Relaxed);
                h.task.abort();
                self.backend.set_connected(account_id, false, None);
                true
            }
            None => false,
        }
    }

    pub fn stop_all(&self) {
        let ids: Vec<String> = {
            let guard = match self.handles.lock() {
                Ok(g) => g,
                Err(_) => return,
            };
            guard.keys().cloned().collect()
        };
        for id in ids {
            self.stop_client(&id);
        }
    }

    pub fn is_connected(&self, account_id: &str) -> bool {
        let guard = match self.handles.lock() {
            Ok(g) => g,
            Err(_) => return false,
        };
        guard
            .get(account_id)
            .map(|h| h.connected.load(Ordering::Relaxed) && !h.task.is_finished())
            .unwrap_or(false)
    }

    pub fn active_count(&self) -> usize {
        let guard = match self.handles.lock() {
            Ok(g) => g,
            Err(_) => return 0,
        };
        guard
            .values()
            .filter(|h| h.connected.load(Ordering::Relaxed) && !h.task.is_finished())
            .count()
    }

    pub fn send_message(
        &self,
        account_id: &str,
        chat_id: &str,
        to_user_id: &str,
        text: &str,
    ) -> bool {
        let guard = match self.handles.lock() {
            Ok(g) => g,
            Err(_) => return false,
        };
        let Some(handle) = guard.get(account_id) else {
            return false;
        };
        if !handle.connected.load(Ordering::Relaxed) {
            return false;
        }
        let msg = send_message_msg(chat_id, &handle.my_id, to_user_id, text);
        handle.tx.send(msg.to_string()).is_ok()
    }
}
