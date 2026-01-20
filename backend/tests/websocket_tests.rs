use axum::{
    body::Body,
    http::{self, Request, StatusCode},
};
use backend::traits::db_traits::DBTraits;
use futures::StreamExt;
use http_body_util::BodyExt;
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

    let cookie_recv = login(
        &app,
        json!({
            "email": email_receiver,
            "password": "password123"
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

    let ws_url = format!("ws://{}/ws", addr);
    let mut request = ws_url.into_client_request().unwrap();
    request.headers_mut().insert(
        http::header::COOKIE,
        http::HeaderValue::from_str(&cookie_str).unwrap(),
    );

    let (mut ws_stream, _) = connect_async(request)
        .await
        .expect("Failed to connect to WS");

    tracing::info!("WS Connected, waiting for message...");

    let cookie_sender = login(
        &app,
        json!({
            "email": email_sender,
            "password": "password123"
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

    let msg_future = ws_stream.next();
    let msg = tokio::time::timeout(std::time::Duration::from_secs(2), msg_future)
        .await
        .expect("Timeout waiting for WS message")
        .expect("WS stream closed unexpectedly")
        .expect("WS error");

    if let tokio_tungstenite::tungstenite::Message::Text(text) = msg {
        let _event: serde_json::Value = serde_json::from_str(&text).unwrap();

        tracing::info!("Received WS Msg: {}", text);

        assert!(text.contains("Hello via WS!"));
        assert!(text.contains("\"message_type\":\"text\""));
    } else {
        panic!("Expected Text message, got {:?}", msg);
    }
}

