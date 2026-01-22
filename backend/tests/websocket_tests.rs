use axum::{
    body::Body,
    http::{self, Request, StatusCode},
};
use backend::traits::db_traits::DBTraits;
use futures::StreamExt;
use serde_json::json;
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::net::TcpListener;
use tokio_tungstenite::{connect_async, tungstenite::client::IntoClientRequest};
use tower::ServiceExt;

mod common;

use common::{login, setup_test_app, signup};

#[tokio::test]
async fn test_websocket_realtime_push() {
    let (app, state) = setup_test_app().await;

    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let email_receiver = format!("ws_recv_{}@chat.com", ts);
    let email_sender = format!("ws_send_{}@chat.com", ts);

    let u_recv_id = signup(&app, &email_receiver, "Receiver").await;
    let u_send_id = signup(&app, &email_sender, "Sender").await;

    state
        .db
        .add_friend(u_recv_id, u_send_id)
        .await
        .expect("Failed to add friend");

    // Frontend hashes passwords before sending, so we need to send SHA256 hash
    // SHA256("password123") = ef92b778bafe771e89245b89ecbc08a44a4e166c06659911881f383d4473e94f
    let password_hash = "ef92b778bafe771e89245b89ecbc08a44a4e166c06659911881f383d4473e94f";
    let cookie_recv = login(
        &app,
        json!({
            "email": email_receiver,
            "password": password_hash
        }),
    )
    .await;

    let cookie_str = cookie_recv.to_str().unwrap().to_string();

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();

    let server_app = app.clone();
    tokio::spawn(async move {
        axum::serve(listener, server_app).await.unwrap();
    });

    let ws_url = format!("ws://{}/msg_handle_ws", addr);
    let mut request = ws_url.into_client_request().unwrap();
    request.headers_mut().insert(
        http::header::COOKIE,
        http::HeaderValue::from_str(&cookie_str).unwrap(),
    );

    let (mut ws_stream, _) = connect_async(request)
        .await
        .expect("Failed to connect to WS");

    tracing::info!("WS Connected, waiting for message...");

    // Frontend hashes passwords before sending, so we need to send SHA256 hash
    let password_hash = "ef92b778bafe771e89245b89ecbc08a44a4e166c06659911881f383d4473e94f";
    let cookie_sender = login(
        &app,
        json!({
            "email": email_sender,
            "password": password_hash
        }),
    )
    .await;

    let send_req = Request::builder()
        .method(http::Method::POST)
        .uri("/chat/send_text")
        .header(http::header::CONTENT_TYPE, "application/json")
        .header(http::header::COOKIE, cookie_sender)
        .body(Body::from(
            serde_json::to_vec(&json!({
                "receiver_id": u_recv_id,
                "content": "Hello via WS!"
            }))
            .unwrap(),
        ))
        .unwrap();

    let res = app.clone().oneshot(send_req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    // Server sends Ping every 3s for keepalive; skip non-Text frames until we get the push
    let mut text_msg = None;
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while std::time::Instant::now() < deadline {
        let msg_future = ws_stream.next();
        let msg = match tokio::time::timeout(std::time::Duration::from_secs(2), msg_future).await {
            Ok(Some(Ok(m))) => m,
            Ok(Some(Err(e))) => panic!("WS error: {:?}", e),
            Ok(None) => panic!("WS stream closed unexpectedly"),
            Err(_) => continue,
        };
        if let tokio_tungstenite::tungstenite::Message::Text(t) = msg {
            text_msg = Some(t);
            break;
        }
        // Skip Ping, Pong, etc.
    }

    let text = text_msg.expect("Timeout waiting for Text message");
    let _event: serde_json::Value = serde_json::from_str(&text).unwrap();

    tracing::info!("Received WS Msg: {}", text);

    assert!(text.contains("Hello via WS!"));
    assert!(text.contains("\"message_type\":\"text\""));
}
