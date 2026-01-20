use crate::state::Backend;
use crate::state::WsEvent;
use axum::{
    extract::{
        State,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    response::IntoResponse,
};
use axum_login::AuthSession;
use futures::{sink::SinkExt, stream::StreamExt};
use std::sync::Arc;
use tokio::sync::mpsc;
use std::time::Duration;

pub async fn msg_handler(
    ws: WebSocketUpgrade,
    State(state): State<Arc<crate::state::State>>,
    auth_session: AuthSession<Backend>,
) -> impl IntoResponse {
    match auth_session.user {
        Some(user) => ws.on_upgrade(move |socket| handle_socket(socket, state, user.id)),
        None => axum::http::StatusCode::UNAUTHORIZED.into_response(),
    }
}

async fn handle_socket(socket: WebSocket, state: Arc<crate::state::State>, user_id: i32) {
    let (mut sender, mut receiver) = socket.split();
    let (tx, mut rx) = mpsc::unbounded_channel::<WsEvent>();

    {
        let mut users = state.active_users.write().await;
        users.insert(user_id, tx);
    }
    tracing::info!("User {} connected via WS", user_id);

    let send_task = tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(3));

        loop {
            tokio::select! {
                Some(event) = rx.recv() => {
                    if let Ok(msg_json) = serde_json::to_string(&event) {
                        if sender.send(Message::Text(msg_json.into())).await.is_err() {
                            break;
                        }
                    }
                }
                _ = interval.tick() => {
                    if sender.send(Message::Ping(vec![].into())).await.is_err() {
                        break;
                    }
                }
                else => break,
            }
        }
    });

    while let Some(Ok(msg)) = receiver.next().await {
        match msg {
            Message::Close(_) => break,
 
            Message::Ping(_) => {}, 
            Message::Pong(_) => {}, 
            _ => {}
        }
    }

    {
        let mut users = state.active_users.write().await;
        users.remove(&user_id);
    }
    send_task.abort();
    tracing::info!("User {} disconnected", user_id);
}