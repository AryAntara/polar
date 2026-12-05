//! Minimal authenticated WebSocket broadcast with typed events.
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

use crate::{modules::auth::backend::AuthBackend, state::AppState};

#[derive(Deserialize)]
struct Incoming {
    #[serde(default = "default_event")]
    event: String,
    #[serde(default)]
    data: Value,
}

fn default_event() -> String {
    "chat".to_string()
}

#[derive(Serialize)]
struct Outgoing<'a> {
    event: &'a str,
    from: &'a str,
    data: Value,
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

        let parsed: Incoming = serde_json::from_str(&text).unwrap_or(Incoming {
            event: "chat".to_string(),
            data: Value::String(text.to_string()),
        });

        let event = match parsed.event.as_str() {
            "chat" | "message" => "chat",
            "stock-updated" => {
                let result = crate::modules::stock::ws::stock_updated::handle(parsed.data.clone());
                let outgoing = serde_json::to_string(&Outgoing {
                    event: "stock-updated",
                    from: &name,
                    data: result,
                })
                .unwrap_or_default();
                if !outgoing.is_empty() {
                    let _ = tx.send(outgoing);
                }
                continue;
            }
            other => other,
        };

        let outgoing = serde_json::to_string(&Outgoing {
            event,
            from: &name,
            data: parsed.data,
        })
        .unwrap_or_default();

        if !outgoing.is_empty() {
            let _ = tx.send(outgoing);
        }
    }

    send_task.abort();
}
