use axum::{
    extract::{ws::{Message, WebSocket, WebSocketUpgrade}, State},
    response::IntoResponse,
};
use futures::{sink::SinkExt, stream::StreamExt};
use tokio::sync::mpsc;
use crate::state::WsEvent;
use axum_login::AuthSession;
use std::sync::Arc;
use crate::state::Backend;


pub async fn ws_handler(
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
        while let Some(event) = rx.recv().await {
            if let Ok(msg_json) = serde_json::to_string(&event) {
                if sender.send(Message::Text(msg_json.into())).await.is_err() {
                    break; 
                }
            }
        }
    });


    while let Some(Ok(msg)) = receiver.next().await {
        match msg {
            Message::Close(_) => break,
            Message::Ping(_) => {}, 
            _ => {}, 
        }
    }

    {
        let mut users = state.active_users.write().await;
        users.remove(&user_id);
    }
    send_task.abort(); 
    tracing::info!("User {} disconnected", user_id);
}