//! Minimal WebSocket endpoint: authenticated broadcast chat.
use axum::{
    extract::{
        State, WebSocketUpgrade,
        ws::{Message, WebSocket},
    },
    response::IntoResponse,
};
use axum_login::AuthSession;
use futures_util::{SinkExt, StreamExt};

use crate::{modules::auth::backend::AuthBackend, state::AppState};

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

    let _ = sender
        .send(Message::Text(format!("welcome, {name}").into()))
        .await;

    let send_task = tokio::spawn(async move {
        while let Ok(msg) = rx.recv().await {
            if sender.send(Message::Text(msg.into())).await.is_err() {
                break;
            }
        }
    });

    while let Some(Ok(msg)) = receiver.next().await {
        if let Message::Text(text) = msg {
            let _ = tx.send(format!("{name}: {text}"));
        }
    }

    send_task.abort();
}
