#[cfg(test)]
mod tests {
    use axum::{
        Router,
        body::Body,
        http::{self, Request, StatusCode},
    };
    use backend::router; // Import router module
    use backend::state;
    use backend::traits::db_traits::DBTraits;
    use futures::StreamExt;
    use http::HeaderValue;
    use http_body_util::BodyExt;
    use serde_json::json; // for collect().await.to_bytes()
    use std::sync::Arc;
    use std::time::{SystemTime, UNIX_EPOCH};
    use tokio::net::TcpListener;
    use tokio_tungstenite::{connect_async, tungstenite::client::IntoClientRequest};
    use tower::ServiceExt; // for oneshot
    use tracing::Level;
    use tracing_subscriber::{filter::EnvFilter, prelude::*}; // for websocket stream next()

    /// Helper to build the app specifically for testing using router::init
    async fn setup_test_app() -> (Router, Arc<state::State>) {
        // Initialize logging
        let filter = EnvFilter::builder()
            .with_default_directive(Level::INFO.into())
            .from_env_lossy();
        let _ = tracing_subscriber::registry()
            .with(tracing_subscriber::fmt::layer())
            .with(filter)
            .try_init();

        // Initialize State
        let backend_state = Arc::new(state::State::new().await.expect("Failed to init state"));

        let backend = state::Backend {
            state: backend_state.clone(),
        };

        let router = router::init(&backend).await;

        (router, backend_state)
    }

    async fn login(app: &Router, login_payload: serde_json::Value) -> HeaderValue {
        let login_req = Request::builder()
            .method(http::Method::POST)
            .uri("/login")
            .header(http::header::CONTENT_TYPE, "application/json")
            .body(Body::from(serde_json::to_vec(&login_payload).unwrap()))
            .unwrap();
        let login_res = app.clone().oneshot(login_req).await.unwrap();

        let status = login_res.status();
        if status != StatusCode::OK {
            let body_bytes = login_res.into_body().collect().await.unwrap().to_bytes();
            let body_str = String::from_utf8_lossy(&body_bytes);
            panic!(
                "Login request failed with status {}. Body: {}",
                status, body_str
            );
        }

        login_res
            .headers()
            .get(http::header::SET_COOKIE)
            .expect("Login succeeded but 'Set-Cookie' header was missing")
            .clone()
    }

    async fn signup(app: &Router, email: &str, nickname: &str) -> i32 {
        let payload = serde_json::json!({
            "email": email,
            "password": "password123",
            "nickname": nickname
        });

        let req = Request::builder()
            .method(http::Method::POST)
            .uri("/signup")
            .header(http::header::CONTENT_TYPE, "application/json")
            .body(Body::from(serde_json::to_vec(&payload).unwrap()))
            .unwrap();

        let res = app.clone().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);

        let body_bytes = res.into_body().collect().await.unwrap().to_bytes();
        let body: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();

        body["user_id"]
            .as_i64()
            .expect("Signup should return user_id") as i32
    }

    #[tokio::test]
    async fn test_login_flow() {
        let (app, _) = setup_test_app().await;

        // --- STEP 1: LOGIN ---
        let login_payload = serde_json::json!({
            "email": "dummy@example.com",
            "password": "password_hash123"
        });

        let cookie = login(&app, login_payload).await;

        // --- STEP 2: GET ME (Authenticated) ---
        let me_req = Request::builder()
            .method(http::Method::GET)
            .uri("/me")
            // Attach the cookie we just received
            .header(http::header::COOKIE, cookie)
            .body(Body::empty())
            .unwrap();

        let me_res = app.clone().oneshot(me_req).await.unwrap();
        assert_eq!(me_res.status(), StatusCode::OK);

        let body_bytes = me_res.into_body().collect().await.unwrap().to_bytes();
        let body: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();

        // Verify that the user object is present in the response
        assert!(
            body.get("user").is_some(),
            "User should be logged in and returned"
        );
        assert_eq!(body["user"]["email"], "dummy@example.com");

        // --- STEP 3: GET ME (Unauthenticated/No Cookie) ---
        let anon_req = Request::builder()
            .method(http::Method::GET)
            .uri("/me")
            .body(Body::empty())
            .unwrap();

        let anon_res = app.oneshot(anon_req).await.unwrap();
        assert_eq!(anon_res.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn test_llm_flow() {
        let (app, _) = setup_test_app().await;

        // --- STEP 1: LOGIN ---
        let login_payload = serde_json::json!({
            "email": "dummy@example.com",
            "password": "password_hash123"
        });

        let cookie = login(&app, login_payload).await;

        let payload = serde_json::json!({
            "messages": [
                { "role": "system", "content": "You are a helpful assistant." },
                { "role": "user", "content": "你好" }
            ]
        });
        let body = Body::from(serde_json::to_vec(&payload).unwrap());

        // --- STEP 2: CALL LLM ---
        let llm_req = Request::builder()
            .method(http::Method::POST)
            .uri("/chat")
            .header(http::header::CONTENT_TYPE, "application/json")
            .header(http::header::COOKIE, cookie)
            .body(body)
            .unwrap();

        let llm_res = app.clone().oneshot(llm_req).await.unwrap();
        let status = llm_res.status();

        let body_bytes = llm_res.into_body().collect().await.unwrap().to_bytes();
        let body: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap_or_default();

        if status != StatusCode::OK {
            tracing::error!("LLM call failed with status {}: {:?}", status, body);
            panic!("LLM call failed with status {}. Body: {:?}", status, body);
        }
        tracing::info!("LLM call succeeded with status {}: {:?}", status, body);
    }

    #[tokio::test]
    async fn test_llm_flow_with_prompt_backward_compat() {
        let (app, _) = setup_test_app().await;

        // --- STEP 1: LOGIN ---
        let login_payload = serde_json::json!({
            "email": "dummy@example.com",
            "password": "password_hash123"
        });

        let cookie = login(&app, login_payload).await;

        // Old single-prompt format should still be accepted
        let payload = serde_json::json!({ "prompt": "你好" });
        let body = Body::from(serde_json::to_vec(&payload).unwrap());

        let llm_req = Request::builder()
            .method(http::Method::POST)
            .uri("/chat")
            .header(http::header::CONTENT_TYPE, "application/json")
            .header(http::header::COOKIE, cookie)
            .body(body)
            .unwrap();

        let llm_res = app.clone().oneshot(llm_req).await.unwrap();
        let status = llm_res.status();

        let body_bytes = llm_res.into_body().collect().await.unwrap().to_bytes();
        let body: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap_or_default();

        if status != StatusCode::OK {
            tracing::error!(
                "LLM (prompt) call failed with status {}: {:?}",
                status,
                body
            );
            panic!(
                "LLM (prompt) call failed with status {}. Body: {:?}",
                status, body
            );
        }
        tracing::info!(
            "LLM (prompt) call succeeded with status {}: {:?}",
            status,
            body
        );
    }

    #[tokio::test]
    async fn test_chat_api_flow() {
        let (app, state) = setup_test_app().await;

        // Generate unique emails
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let email1 = format!("u1_{}@chat.com", ts);
        let email2 = format!("u2_{}@chat.com", ts);

        // Sign up users
        let u1 = signup(&app, &email1, "User1").await;
        let u2 = signup(&app, &email2, "User2").await;

        // Add friend relation
        state
            .db
            .add_friend(u1, u2)
            .await
            .expect("Failed to add friend relation in DB");

        // --- Step 1: Login U1 & Send Messages ---
        let cookie_u1 = login(
            &app,
            json!({
                "email": email1,
                "password": "password123"
            }),
        )
        .await;

        // 1.1 Send Text
        let text_req = Request::builder()
            .method(http::Method::POST)
            .uri("/chat/send_text")
            .header(http::header::CONTENT_TYPE, "application/json")
            .header(http::header::COOKIE, cookie_u1.clone())
            .body(Body::from(
                serde_json::to_vec(&json!({
                    "receiver_id": u2,
                    "content": "Msg 1: Hello Text"
                }))
                .unwrap(),
            ))
            .unwrap();
        let res = app.clone().oneshot(text_req).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);

        // 1.2 Send Image
        let boundary = "X-BOUNDARY";
        let png_data = vec![0x89, 0x50, 0x4E, 0x47];
        let body_str = format!(
            "--{b}\r\nContent-Disposition: form-data; name=\"receiver_id\"\r\n\r\n{rid}\r\n--{b}\r\nContent-Disposition: form-data; name=\"image\"; filename=\"p.png\"\r\nContent-Type: image/png\r\n\r\n",
            b = boundary,
            rid = u2
        );
        let mut body_bytes = body_str.into_bytes();
        body_bytes.extend_from_slice(&png_data);
        body_bytes.extend_from_slice(format!("\r\n--{}--\r\n", boundary).as_bytes());

        let img_req = Request::builder()
            .method(http::Method::POST)
            .uri("/chat/send_image")
            .header(
                http::header::CONTENT_TYPE,
                format!("multipart/form-data; boundary={}", boundary),
            )
            .header(http::header::COOKIE, cookie_u1.clone())
            .body(Body::from(body_bytes))
            .unwrap();

        let res = app.clone().oneshot(img_req).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);

        let resp_body: serde_json::Value =
            serde_json::from_slice(&res.into_body().collect().await.unwrap().to_bytes()).unwrap();
        let msg_id = resp_body["message_id"].as_i64().expect("msg_id missing");

        // --- Step 2: Login U2 (Receiver) to check Unread & History ---
        let cookie_u2 = login(
            &app,
            json!({
                "email": email2,
                "password": "password123"
            }),
        )
        .await;

        // 2.1 Check Unread Summary
        let unread_req = Request::builder()
            .method(http::Method::GET)
            .uri("/chat/unread_summary")
            .header(http::header::COOKIE, cookie_u2.clone())
            .body(Body::empty())
            .unwrap();
        let res = app.clone().oneshot(unread_req).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);

        let body: serde_json::Value =
            serde_json::from_slice(&res.into_body().collect().await.unwrap().to_bytes()).unwrap();
        // U2 should see 2 unread messages from U1 (ID stringified)
        assert_eq!(body["unread"][u1.to_string()], 2);

        // 2.2 Get History (Pagination Test)
        // Fetch Page 1 (Limit 1)
        let uri = format!("/chat/history?target_user_id={}&limit=1", u1);

        let hist_req1 = Request::builder()
            .method(http::Method::GET) // GET
            .uri(uri)
            .header(http::header::COOKIE, cookie_u2.clone())
            .body(Body::empty())
            .unwrap();

        let res = app.clone().oneshot(hist_req1).await.unwrap();
        let body: serde_json::Value =
            serde_json::from_slice(&res.into_body().collect().await.unwrap().to_bytes()).unwrap();

        let messages = body["messages"].as_array().unwrap();
        assert_eq!(messages.len(), 1);
        let first_msg_type = messages[0]["message_type"].as_str().unwrap();
        // Since sorted by ID DESC, the Image (sent last) should be first
        assert_eq!(first_msg_type, "image");

        let next_cursor = body["next_cursor"].as_i64().expect("Should have cursor");

        // Fetch Page 2 (Using Cursor)
        let uri_cursor = format!(
            "/chat/history?target_user_id={}&limit=1&last_message_id={}",
            u1, next_cursor
        );

        let hist_req2 = Request::builder()
            .method(http::Method::GET)
            .uri(uri_cursor)
            .header(http::header::COOKIE, cookie_u2.clone())
            .body(Body::empty())
            .unwrap();

        let res = app.clone().oneshot(hist_req2).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);

        let body: serde_json::Value =
            serde_json::from_slice(&res.into_body().collect().await.unwrap().to_bytes()).unwrap();
        let messages = body["messages"].as_array().unwrap();
        assert_eq!(messages.len(), 1);
        assert_eq!(messages[0]["message_type"], "text");

        // 2.3 Download Image
        let dl_req = Request::builder()
            .method(http::Method::GET)
            .uri(format!("/chat/image/{}", msg_id))
            .header(http::header::COOKIE, cookie_u2.clone()) // U2 is authorized
            .body(Body::empty())
            .unwrap();
        let res = app.clone().oneshot(dl_req).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let dl_data = res.into_body().collect().await.unwrap().to_bytes();
        assert_eq!(dl_data.to_vec(), png_data);

        // 2.4 Mark Read
        let uri_mark = format!("/chat/mark_read?sender_id={}", u1);

        let mark_req = Request::builder()
            .method(http::Method::POST)
            .uri(uri_mark)
            .header(http::header::COOKIE, cookie_u2.clone())
            .body(Body::empty())
            .unwrap();

        let res = app.clone().oneshot(mark_req).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);

        // 2.5 Verify Unread is now 0
        let unread_req2 = Request::builder()
            .method(http::Method::GET)
            .uri("/chat/unread_summary")
            .header(http::header::COOKIE, cookie_u2.clone())
            .body(Body::empty())
            .unwrap();
        let res = app.clone().oneshot(unread_req2).await.unwrap();
        let body: serde_json::Value =
            serde_json::from_slice(&res.into_body().collect().await.unwrap().to_bytes()).unwrap();

        assert!(body["unread"].get(&u1.to_string()).is_none());
    }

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
}
