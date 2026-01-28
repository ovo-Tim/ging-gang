use axum::{
    body::Body,
    http::{self, Request, StatusCode},
};
use http_body_util::BodyExt;
use serde_json::json;
use std::time::{SystemTime, UNIX_EPOCH};
use tower::ServiceExt;

mod common;

use common::{login, setup_test_app, signup};

#[tokio::test]
async fn test_login_flow() {
    let (app, _) = setup_test_app().await;

    // --- STEP 0: SIGNUP ---
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    // Add nanoseconds to make email more unique
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .subsec_nanos();
    let email = format!("dummy_{}_{}@example.com", ts, nanos);
    let _user_id = signup(&app, &email, "DummyUser").await;

    // --- STEP 1: LOGIN ---
    // Frontend hashes passwords before sending, so we need to send SHA256 hash
    // SHA256("password123") = ef92b778bafe771e89245b89ecbc08a44a4e166c06659911881f383d4473e94f
    let password_hash = "ef92b778bafe771e89245b89ecbc08a44a4e166c06659911881f383d4473e94f";
    let login_payload = json!({
        "email": email,
        "password": password_hash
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
    assert_eq!(body["user"]["email"], email);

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

    // --- STEP 0: SIGNUP ---
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    // Add nanoseconds to make email more unique
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .subsec_nanos();
    let email = format!("dummy_{}_{}@example.com", ts, nanos);
    let _user_id = signup(&app, &email, "DummyUser").await;

    // --- STEP 1: LOGIN ---
    // Frontend hashes passwords before sending, so we need to send SHA256 hash
    // SHA256("password123") = ef92b778bafe771e89245b89ecbc08a44a4e166c06659911881f383d4473e94f
    let password_hash = "ef92b778bafe771e89245b89ecbc08a44a4e166c06659911881f383d4473e94f";
    let login_payload = json!({
        "email": email,
        "password": password_hash
    });

    let cookie = login(&app, login_payload).await;

    let payload = json!({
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
async fn test_registration_rate_limit() {
    let (app, _) = setup_test_app().await;

    let get_unique_email = || {
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .subsec_nanos();
        format!("rate_limit_dummy_{}_{}@example.com", ts, nanos)
    };

    // First 3 requests should succeed
    for i in 0..3 {
        let email = get_unique_email();
        let create_user_payload = json!({
            "email": email,
            "password": "password123",
            "nickname": format!("RateLimitUser{}", i)
        });

        let request = Request::builder()
            .method(http::Method::POST)
            .uri("/signup")
            .header(http::header::CONTENT_TYPE, "application/json")
            .body(Body::from(serde_json::to_vec(&create_user_payload).unwrap()))
            .unwrap();

        let response = app.clone().oneshot(request).await.unwrap();
        assert_eq!(
            response.status(),
            StatusCode::OK,
            "Expected signup to succeed for attempt {}",
            i + 1
        );
        let body_bytes = response.into_body().collect().await.unwrap().to_bytes();
        let body: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();
        assert!(body.get("user_id").is_some(), "Expected user_id in response");
    }

    // 4th request should fail due to rate limit
    let email = get_unique_email();
    let create_user_payload = json!({
        "email": email,
        "password": "password123",
        "nickname": "RateLimitUserFail"
    });

    let request = Request::builder()
        .method(http::Method::POST)
        .uri("/signup")
        .header(http::header::CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_vec(&create_user_payload).unwrap()))
        .unwrap();

    let response = app.clone().oneshot(request).await.unwrap();
    assert_eq!(
        response.status(),
        StatusCode::TOO_MANY_REQUESTS,
        "Expected signup to be rate-limited"
    );

    let body_bytes = response.into_body().collect().await.unwrap().to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();
    assert!(
        body.get("error").is_some(),
        "Expected an error message in response"
    );
    assert!(
        body["error"].as_str().unwrap().contains("maximum 3 requests per minute"),
        "Expected rate limit error message"
    );
}
