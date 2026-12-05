//! WebSocket event parsing and envelope helpers.
use axum::{
    extract::{
        State, WebSocketUpgrade,
        ws::{Message, WebSocket},
    },
    response::IntoResponse,
};
use axum_login::AuthSession;
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{modules::auth::backend::AuthBackend, state::AppState, ws::registry};

#[derive(Deserialize)]
pub struct Incoming {
    #[serde(default = "default_event")]
    pub event: String,
    #[serde(default)]
    pub data: Value,
}

fn default_event() -> String {
    "chat".to_string()
}

/// Parse a raw WebSocket text frame into an [`Incoming`] event.
pub fn parse(text: &str) -> Incoming {
    serde_json::from_str(text).unwrap_or(Incoming {
        event: "chat".to_string(),
        data: Value::String(text.to_string()),
    })
}

/// Normalize aliases so handlers only deal with canonical names.
pub fn normalize_event(name: &str) -> &'static str {
    match name {
        "message" => "chat",
        "stock-updated" => "stock-updated",
        _ => "chat",
    }
}

#[derive(Serialize)]
pub struct Outgoing<'a> {
    pub event: &'a str,
    pub from: &'a str,
    pub data: Value,
}

pub async fn ws_handler(
    ws: WebSocketUpgrade,
    auth_session: AuthSession<AuthBackend>,
    State(state): State<AppState>,
) -> impl IntoResponse {
    let Some(user) = auth_session.user().await else {
        return (axum::http::StatusCode::UNAUTHORIZED, "unauthorized").into_response();
    };

    let name = user.name.clone();
    let tx = state.ws_broadcast.clone();
    ws.on_upgrade(move |socket| handle_socket(socket, name, tx))
}

async fn handle_socket(
    socket: WebSocket,
    name: String,
    tx: tokio::sync::broadcast::Sender<String>,
) {
    let (mut sender, mut receiver) = socket.split();
    let mut rx = tx.subscribe();

    let welcome = serde_json::to_string(&Outgoing {
        event: "welcome",
        from: "server",
        data: serde_json::json!({ "name": name }),
    })
    .unwrap_or_else(|_| format!("welcome, {name}"));
    let _ = sender.send(Message::Text(welcome.into())).await;

    let send_task = tokio::spawn(async move {
        while let Ok(msg) = rx.recv().await {
            if sender.send(Message::Text(msg.into())).await.is_err() {
                break;
            }
        }
    });

    while let Some(Ok(msg)) = receiver.next().await {
        let Message::Text(text) = msg else { continue };

        let incoming: Incoming = parse(&text);
        let event = normalize_event(&incoming.event);

        let data = match registry().get(event) {
            Some(handler) => handler(incoming.data),
            None => incoming.data,
        };

        let outgoing = serde_json::to_string(&Outgoing {
            event,
            from: &name,
            data,
        })
        .unwrap_or_default();

        if !outgoing.is_empty() {
            let _ = tx.send(outgoing);
        }
    }

    send_task.abort();
}
