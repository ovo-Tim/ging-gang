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

const PASSWORD_HASH: &str = "ef92b778bafe771e89245b89ecbc08a44a4e166c06659911881f383d4473e94f";

#[tokio::test]
async fn test_block_friend_success() {
    let (app, state) = setup_test_app().await;
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let e1 = format!("blk1_{}@chat.com", ts);
    let e2 = format!("blk2_{}@chat.com", ts);
    let u1 = signup(&app, &e1, "Blk1").await;
    let u2 = signup(&app, &e2, "Blk2").await;

    // First make them friends
    state.db.add_friend(u1, u2).await.expect("add_friend");

    let cookie1 = login(&app, json!({ "email": e1, "password": PASSWORD_HASH })).await;
    let req = Request::builder()
        .method(http::Method::POST)
        .uri("/friends/block")
        .header(http::header::CONTENT_TYPE, "application/json")
        .header(http::header::COOKIE, cookie1.clone())
        .body(Body::from(
            serde_json::to_vec(&json!({ "user_id": u2 })).unwrap(),
        ))
        .unwrap();

    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    let body_bytes = res.into_body().collect().await.unwrap().to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();
    assert_eq!(body["msg"].as_str(), Some("User blocked successfully"));

    // Verify they're no longer friends
    let friends_req = Request::builder()
        .method(http::Method::GET)
        .uri("/friends")
        .header(http::header::COOKIE, cookie1)
        .body(Body::empty())
        .unwrap();
    let res = app.oneshot(friends_req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body_bytes = res.into_body().collect().await.unwrap().to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();
    let friends = body["friends"].as_array().unwrap();
    assert_eq!(friends.len(), 0);
}

#[tokio::test]
async fn test_block_pending_friend_success() {
    let (app, _) = setup_test_app().await;
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let e1 = format!("blkp1_{}@chat.com", ts);
    let e2 = format!("blkp2_{}@chat.com", ts);
    let _u1 = signup(&app, &e1, "Blkp1").await;
    let u2 = signup(&app, &e2, "Blkp2").await;

    // Send a friend request
    let cookie1 = login(&app, json!({ "email": e1, "password": PASSWORD_HASH })).await;
    let req_send = Request::builder()
        .method(http::Method::POST)
        .uri("/friends/request")
        .header(http::header::CONTENT_TYPE, "application/json")
        .header(http::header::COOKIE, cookie1.clone())
        .body(Body::from(
            serde_json::to_vec(&json!({ "target_user_id": u2 })).unwrap(),
        ))
        .unwrap();
    let r = app.clone().oneshot(req_send).await.unwrap();
    assert_eq!(r.status(), StatusCode::OK);

    // Block the pending friend
    let req_block = Request::builder()
        .method(http::Method::POST)
        .uri("/friends/block")
        .header(http::header::CONTENT_TYPE, "application/json")
        .header(http::header::COOKIE, cookie1.clone())
        .body(Body::from(
            serde_json::to_vec(&json!({ "user_id": u2 })).unwrap(),
        ))
        .unwrap();

    let res = app.clone().oneshot(req_block).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    let body_bytes = res.into_body().collect().await.unwrap().to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();
    assert_eq!(body["msg"].as_str(), Some("User blocked successfully"));

    // Verify pending friend request is gone
    let pending_req = Request::builder()
        .method(http::Method::GET)
        .uri("/friends/pending")
        .header(http::header::COOKIE, cookie1)
        .body(Body::empty())
        .unwrap();
    let res = app.oneshot(pending_req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body_bytes = res.into_body().collect().await.unwrap().to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();
    let pending = body["pending"].as_array().unwrap();
    assert_eq!(pending.len(), 0);
}

#[tokio::test]
async fn test_block_user_self() {
    let (app, _) = setup_test_app().await;
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let e1 = format!("blks1_{}@chat.com", ts);
    let u1 = signup(&app, &e1, "Blks1").await;
    let cookie = login(&app, json!({ "email": e1, "password": PASSWORD_HASH })).await;

    let req = Request::builder()
        .method(http::Method::POST)
        .uri("/friends/block")
        .header(http::header::CONTENT_TYPE, "application/json")
        .header(http::header::COOKIE, cookie)
        .body(Body::from(
            serde_json::to_vec(&json!({ "user_id": u1 })).unwrap(),
        ))
        .unwrap();

    let res = app.oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);

    let body_bytes = res.into_body().collect().await.unwrap().to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();
    assert!(
        body["error"]
            .as_str()
            .unwrap()
            .to_lowercase()
            .contains("yourself")
    );
}

#[tokio::test]
async fn test_block_user_not_found() {
    let (app, _) = setup_test_app().await;
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let e1 = format!("blknf1_{}@chat.com", ts);
    signup(&app, &e1, "Blknf1").await;
    let cookie = login(&app, json!({ "email": e1, "password": PASSWORD_HASH })).await;

    let req = Request::builder()
        .method(http::Method::POST)
        .uri("/friends/block")
        .header(http::header::CONTENT_TYPE, "application/json")
        .header(http::header::COOKIE, cookie)
        .body(Body::from(
            serde_json::to_vec(&json!({ "user_id": 999_999 })).unwrap(),
        ))
        .unwrap();

    let res = app.oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);

    let body_bytes = res.into_body().collect().await.unwrap().to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();
    assert!(
        body["error"]
            .as_str()
            .unwrap()
            .to_lowercase()
            .contains("not found")
    );
}

#[tokio::test]
async fn test_block_user_unauthorized() {
    let (app, _) = setup_test_app().await;
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let e2 = format!("blku2_{}@chat.com", ts);
    let u2 = signup(&app, &e2, "Blku2").await;

    let req = Request::builder()
        .method(http::Method::POST)
        .uri("/friends/block")
        .header(http::header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            serde_json::to_vec(&json!({ "user_id": u2 })).unwrap(),
        ))
        .unwrap();

    let res = app.oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn test_blocked_user_cannot_send_friend_request() {
    let (app, _state) = setup_test_app().await;
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let e1 = format!("blkreq1_{}@chat.com", ts);
    let e2 = format!("blkreq2_{}@chat.com", ts);
    let u1 = signup(&app, &e1, "Blkreq1").await;
    let u2 = signup(&app, &e2, "Blkreq2").await;

    // User 1 blocks user 2
    let cookie1 = login(&app, json!({ "email": e1, "password": PASSWORD_HASH })).await;
    let req_block = Request::builder()
        .method(http::Method::POST)
        .uri("/friends/block")
        .header(http::header::CONTENT_TYPE, "application/json")
        .header(http::header::COOKIE, cookie1)
        .body(Body::from(
            serde_json::to_vec(&json!({ "user_id": u2 })).unwrap(),
        ))
        .unwrap();
    let res = app.clone().oneshot(req_block).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    // User 2 tries to send friend request to user 1 (should fail)
    let cookie2 = login(&app, json!({ "email": e2, "password": PASSWORD_HASH })).await;
    let req_send = Request::builder()
        .method(http::Method::POST)
        .uri("/friends/request")
        .header(http::header::CONTENT_TYPE, "application/json")
        .header(http::header::COOKIE, cookie2)
        .body(Body::from(
            serde_json::to_vec(&json!({ "target_user_id": u1 })).unwrap(),
        ))
        .unwrap();

    let res = app.oneshot(req_send).await.unwrap();
    assert_eq!(res.status(), StatusCode::CONFLICT);

    let body_bytes = res.into_body().collect().await.unwrap().to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();
    assert!(
        body["error"]
            .as_str()
            .unwrap()
            .to_lowercase()
            .contains("blocked")
    );
}

#[tokio::test]
async fn test_block_user_no_existing_relationship() {
    let (app, _) = setup_test_app().await;
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let e1 = format!("blknr1_{}@chat.com", ts);
    let e2 = format!("blknr2_{}@chat.com", ts);
    let _u1 = signup(&app, &e1, "Blknr1").await;
    let u2 = signup(&app, &e2, "Blknr2").await;

    let cookie1 = login(&app, json!({ "email": e1, "password": PASSWORD_HASH })).await;
    let req = Request::builder()
        .method(http::Method::POST)
        .uri("/friends/block")
        .header(http::header::CONTENT_TYPE, "application/json")
        .header(http::header::COOKIE, cookie1)
        .body(Body::from(
            serde_json::to_vec(&json!({ "user_id": u2 })).unwrap(),
        ))
        .unwrap();

    let res = app.oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    let body_bytes = res.into_body().collect().await.unwrap().to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();
    assert_eq!(body["msg"].as_str(), Some("User blocked successfully"));
}
