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
async fn test_accept_friend_request_success() {
    let (app, _) = setup_test_app().await;
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let e1 = format!("acc1_{}@chat.com", ts);
    let e2 = format!("acc2_{}@chat.com", ts);
    let u1 = signup(&app, &e1, "Acc1").await;
    let u2 = signup(&app, &e2, "Acc2").await;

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
    let req_accept = Request::builder()
        .method(http::Method::POST)
        .uri("/friends/accept")
        .header(http::header::CONTENT_TYPE, "application/json")
        .header(http::header::COOKIE, cookie2.clone())
        .body(Body::from(
            serde_json::to_vec(&json!({ "user_id": u1 })).unwrap(),
        ))
        .unwrap();

    let res = app.clone().oneshot(req_accept).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    let body_bytes = res.into_body().collect().await.unwrap().to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();
    assert_eq!(body["msg"].as_str(), Some("Friend request accepted"));

    let friends_req = Request::builder()
        .method(http::Method::GET)
        .uri("/friends")
        .header(http::header::COOKIE, cookie2.clone())
        .body(Body::empty())
        .unwrap();
    let res = app.clone().oneshot(friends_req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body_bytes = res.into_body().collect().await.unwrap().to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();
    let friends = body["friends"].as_array().unwrap();
    assert_eq!(friends.len(), 1);
    assert_eq!(friends[0]["id"].as_i64().unwrap() as i32, u1);

    let cookie1 = login(&app, json!({ "email": e1, "password": PASSWORD_HASH })).await;
    let friends_req_u1 = Request::builder()
        .method(http::Method::GET)
        .uri("/friends")
        .header(http::header::COOKIE, cookie1)
        .body(Body::empty())
        .unwrap();
    let res = app.oneshot(friends_req_u1).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body_bytes = res.into_body().collect().await.unwrap().to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();
    let friends = body["friends"].as_array().unwrap();
    assert_eq!(friends.len(), 1);
    assert_eq!(friends[0]["id"].as_i64().unwrap() as i32, u2);
}

#[tokio::test]
async fn test_accept_friend_request_no_pending() {
    let (app, _) = setup_test_app().await;
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let e1 = format!("acn1_{}@chat.com", ts);
    let e2 = format!("acn2_{}@chat.com", ts);
    let u1 = signup(&app, &e1, "Acn1").await;
    let _u2 = signup(&app, &e2, "Acn2").await;

    let cookie2 = login(&app, json!({ "email": e2, "password": PASSWORD_HASH })).await;
    let req = Request::builder()
        .method(http::Method::POST)
        .uri("/friends/accept")
        .header(http::header::CONTENT_TYPE, "application/json")
        .header(http::header::COOKIE, cookie2)
        .body(Body::from(
            serde_json::to_vec(&json!({ "user_id": u1 })).unwrap(),
        ))
        .unwrap();

    let res = app.oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::NOT_FOUND);

    let body_bytes = res.into_body().collect().await.unwrap().to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();
    assert!(
        body["error"]
            .as_str()
            .unwrap()
            .to_lowercase()
            .contains("pending")
    );
}

#[tokio::test]
async fn test_accept_friend_request_unauthorized() {
    let (app, _) = setup_test_app().await;
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let e2 = format!("acu2_{}@chat.com", ts);
    let u2 = signup(&app, &e2, "Acu2").await;

    let req = Request::builder()
        .method(http::Method::POST)
        .uri("/friends/accept")
        .header(http::header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            serde_json::to_vec(&json!({ "user_id": u2 })).unwrap(),
        ))
        .unwrap();

    let res = app.oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn test_deny_friend_request_success() {
    let (app, _) = setup_test_app().await;
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let e1 = format!("den1_{}@chat.com", ts);
    let e2 = format!("den2_{}@chat.com", ts);
    let u1 = signup(&app, &e1, "Den1").await;
    let u2 = signup(&app, &e2, "Den2").await;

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
    let req_deny = Request::builder()
        .method(http::Method::POST)
        .uri("/friends/deny")
        .header(http::header::CONTENT_TYPE, "application/json")
        .header(http::header::COOKIE, cookie2.clone())
        .body(Body::from(
            serde_json::to_vec(&json!({ "user_id": u1 })).unwrap(),
        ))
        .unwrap();

    let res = app.clone().oneshot(req_deny).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    let body_bytes = res.into_body().collect().await.unwrap().to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();
    assert_eq!(body["msg"].as_str(), Some("Friend request denied"));

    let req_pending = Request::builder()
        .method(http::Method::GET)
        .uri("/friends/pending")
        .header(http::header::COOKIE, cookie2)
        .body(Body::empty())
        .unwrap();
    let res = app.oneshot(req_pending).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body_bytes = res.into_body().collect().await.unwrap().to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();
    let pending = body["pending"].as_array().unwrap();
    assert_eq!(pending.len(), 0);
}

#[tokio::test]
async fn test_deny_friend_request_no_pending() {
    let (app, _) = setup_test_app().await;
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let e1 = format!("dnn1_{}@chat.com", ts);
    let e2 = format!("dnn2_{}@chat.com", ts);
    let u1 = signup(&app, &e1, "Dnn1").await;
    let _u2 = signup(&app, &e2, "Dnn2").await;

    let cookie2 = login(&app, json!({ "email": e2, "password": PASSWORD_HASH })).await;
    let req = Request::builder()
        .method(http::Method::POST)
        .uri("/friends/deny")
        .header(http::header::CONTENT_TYPE, "application/json")
        .header(http::header::COOKIE, cookie2)
        .body(Body::from(
            serde_json::to_vec(&json!({ "user_id": u1 })).unwrap(),
        ))
        .unwrap();

    let res = app.oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::NOT_FOUND);

    let body_bytes = res.into_body().collect().await.unwrap().to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();
    assert!(
        body["error"]
            .as_str()
            .unwrap()
            .to_lowercase()
            .contains("pending")
    );
}

#[tokio::test]
async fn test_deny_friend_request_unauthorized() {
    let (app, _) = setup_test_app().await;
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let e2 = format!("dnu2_{}@chat.com", ts);
    let u2 = signup(&app, &e2, "Dnu2").await;

    let req = Request::builder()
        .method(http::Method::POST)
        .uri("/friends/deny")
        .header(http::header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            serde_json::to_vec(&json!({ "user_id": u2 })).unwrap(),
        ))
        .unwrap();

    let res = app.oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
}
