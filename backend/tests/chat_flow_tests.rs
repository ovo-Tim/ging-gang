use axum::{
    body::Body,
    http::{self, Request, StatusCode},
};
use backend::traits::db_traits::DBTraits;
use http_body_util::BodyExt;
use serde_json::json;
use std::time::{SystemTime, UNIX_EPOCH};
use tower::ServiceExt;

mod common;

use common::{login, setup_test_app, signup};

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
    // Frontend hashes passwords before sending, so we need to send SHA256 hash
    // SHA256("password123") = ef92b778bafe771e89245b89ecbc08a44a4e166c06659911881f383d4473e94f
    let password_hash = "ef92b778bafe771e89245b89ecbc08a44a4e166c06659911881f383d4473e94f";
    let cookie_u1 = login(
        &app,
        json!({
            "email": email1,
            "password": password_hash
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
    // Frontend hashes passwords before sending, so we need to send SHA256 hash
    let password_hash = "ef92b778bafe771e89245b89ecbc08a44a4e166c06659911881f383d4473e94f";
    let cookie_u2 = login(
        &app,
        json!({
            "email": email2,
            "password": password_hash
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
