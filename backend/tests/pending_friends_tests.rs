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

const PASSWORD_HASH: &str = "ef92b778bafe771e89245b89ecbc08a44a4e166c06659911881f383d4473e94f";

#[tokio::test]
async fn test_get_pending_friends() {
    let (app, _) = setup_test_app().await;
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let e1 = format!("pend1_{}@chat.com", ts);
    let e2 = format!("pend2_{}@chat.com", ts);
    let u1 = signup(&app, &e1, "Pend1").await;
    let u2 = signup(&app, &e2, "Pend2").await;

    let cookie1 = login(&app, json!({ "email": e1, "password": PASSWORD_HASH })).await;
    let req_send = Request::builder()
        .method(http::Method::POST)
        .uri("/friends/request")
        .header(http::header::CONTENT_TYPE, "application/json")
        .header(http::header::COOKIE, cookie1)
        .body(Body::from(
            serde_json::to_vec(&json!({ "target_user_id": u2 })).unwrap(),
        ))
        .unwrap();
    let r = app.clone().oneshot(req_send).await.unwrap();
    assert_eq!(r.status(), StatusCode::OK);

    let cookie2 = login(&app, json!({ "email": e2, "password": PASSWORD_HASH })).await;
    let req_pending = Request::builder()
        .method(http::Method::GET)
        .uri("/friends/pending")
        .header(http::header::COOKIE, cookie2)
        .body(Body::empty())
        .unwrap();

    let res = app.clone().oneshot(req_pending).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    let body_bytes = res.into_body().collect().await.unwrap().to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();
    let pending = body["pending"].as_array().unwrap();
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0]["id"].as_i64().unwrap() as i32, u1);
    assert_eq!(pending[0]["nickname"].as_str(), Some("Pend1"));
}

#[tokio::test]
async fn test_get_pending_friends_empty() {
    let (app, _) = setup_test_app().await;
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let e1 = format!("empty_{}@chat.com", ts);
    signup(&app, &e1, "Empty").await;
    let cookie = login(&app, json!({ "email": e1, "password": PASSWORD_HASH })).await;

    let req = Request::builder()
        .method(http::Method::GET)
        .uri("/friends/pending")
        .header(http::header::COOKIE, cookie)
        .body(Body::empty())
        .unwrap();

    let res = app.oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    let body_bytes = res.into_body().collect().await.unwrap().to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();
    let pending = body["pending"].as_array().unwrap();
    assert_eq!(pending.len(), 0);
}

#[tokio::test]
async fn test_get_pending_friends_unauthorized() {
    let (app, _) = setup_test_app().await;

    let req = Request::builder()
        .method(http::Method::GET)
        .uri("/friends/pending")
        .body(Body::empty())
        .unwrap();

    let res = app.oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
}
