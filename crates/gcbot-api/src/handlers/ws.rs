use std::sync::Arc;

use crate::error::ApiError;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::Response;
use gcbot_automation::AppServices;

use crate::middleware::require_auth;
use crate::state::AppState;

pub async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    if let (Some(origin), Some(host)) = (
        headers.get("origin").and_then(|v| v.to_str().ok()),
        headers.get("host").and_then(|v| v.to_str().ok()),
    ) {
        let ok = url::Url::parse(origin)
            .map(|u| u.authority().eq_ignore_ascii_case(host))
            .unwrap_or(false);
        if !ok {
            return Err(ApiError::Forbidden("WebSocket Origin 校验失败".into()));
        }
    }
    require_auth(&state, &headers)?;
    let services = state.services.clone();
    Ok(ws.on_upgrade(move |socket| handle_socket(socket, services)))
}

async fn handle_socket(mut socket: WebSocket, services: Arc<AppServices>) {
    let mut rx = services.subscribe_events();
    loop {
        tokio::select! {
            event = rx.recv() => {
                match event {
                    Ok(event) => {
                        let Ok(text) = serde_json::to_string(&event) else { continue };
                        if socket.send(Message::Text(text.into())).await.is_err() {
                            break;
                        }
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
                }
            }
            incoming = socket.recv() => {
                match incoming {
                    Some(Ok(Message::Close(_))) | None => break,
                    Some(Ok(Message::Ping(payload))) => {
                        let _ = socket.send(Message::Pong(payload)).await;
                    }
                    Some(Ok(_)) => {}
                    Some(Err(_)) => break,
                }
            }
        }
    }
}
