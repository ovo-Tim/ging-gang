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
async fn test_send_friend_request_success() {
    let (app, _) = setup_test_app().await;
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let e1 = format!("req1_{}@chat.com", ts);
    let e2 = format!("req2_{}@chat.com", ts);

    let _u1 = signup(&app, &e1, "Req1").await;
    let u2 = signup(&app, &e2, "Req2").await;

    let cookie = login(&app, json!({ "email": e1, "password": PASSWORD_HASH })).await;

    let req = Request::builder()
        .method(http::Method::POST)
        .uri("/friends/request")
        .header(http::header::CONTENT_TYPE, "application/json")
        .header(http::header::COOKIE, cookie)
        .body(Body::from(
            serde_json::to_vec(&json!({ "target_user_id": u2 })).unwrap(),
        ))
        .unwrap();

    let res = app.oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    let body_bytes = res.into_body().collect().await.unwrap().to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();
    assert_eq!(body["msg"].as_str(), Some("Friend request sent"));
}

#[tokio::test]
async fn test_send_friend_request_self_add() {
    let (app, _) = setup_test_app().await;
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let e1 = format!("self_{}@chat.com", ts);
    let u1 = signup(&app, &e1, "Self").await;
    let cookie = login(&app, json!({ "email": e1, "password": PASSWORD_HASH })).await;

    let req = Request::builder()
        .method(http::Method::POST)
        .uri("/friends/request")
        .header(http::header::CONTENT_TYPE, "application/json")
        .header(http::header::COOKIE, cookie)
        .body(Body::from(
            serde_json::to_vec(&json!({ "target_user_id": u1 })).unwrap(),
        ))
        .unwrap();

    let res = app.oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);

    let body_bytes = res.into_body().collect().await.unwrap().to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();
    assert!(body["error"].as_str().unwrap().contains("yourself"));
}

#[tokio::test]
async fn test_send_friend_request_target_not_found() {
    let (app, _) = setup_test_app().await;
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let e1 = format!("nf1_{}@chat.com", ts);
    signup(&app, &e1, "Nf1").await;
    let cookie = login(&app, json!({ "email": e1, "password": PASSWORD_HASH })).await;

    let req = Request::builder()
        .method(http::Method::POST)
        .uri("/friends/request")
        .header(http::header::CONTENT_TYPE, "application/json")
        .header(http::header::COOKIE, cookie)
        .body(Body::from(
            serde_json::to_vec(&json!({ "target_user_id": 999_999 })).unwrap(),
        ))
        .unwrap();

    let res = app.oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::NOT_FOUND);

    let body_bytes = res.into_body().collect().await.unwrap().to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();
    assert!(body["error"].as_str().unwrap().contains("not found"));
}

#[tokio::test]
async fn test_send_friend_request_already_friends() {
    let (app, state) = setup_test_app().await;
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let e1 = format!("af1_{}@chat.com", ts);
    let e2 = format!("af2_{}@chat.com", ts);
    let u1 = signup(&app, &e1, "Af1").await;
    let u2 = signup(&app, &e2, "Af2").await;

    state.db.add_friend(u1, u2).await.expect("add_friend");

    let cookie = login(&app, json!({ "email": e1, "password": PASSWORD_HASH })).await;

    let req = Request::builder()
        .method(http::Method::POST)
        .uri("/friends/request")
        .header(http::header::CONTENT_TYPE, "application/json")
        .header(http::header::COOKIE, cookie)
        .body(Body::from(
            serde_json::to_vec(&json!({ "target_user_id": u2 })).unwrap(),
        ))
        .unwrap();

    let res = app.oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::CONFLICT);

    let body_bytes = res.into_body().collect().await.unwrap().to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();
    assert!(
        body["error"]
            .as_str()
            .unwrap()
            .to_lowercase()
            .contains("friend")
    );
}

#[tokio::test]
async fn test_send_friend_request_already_pending() {
    let (app, _) = setup_test_app().await;
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let e1 = format!("ap1_{}@chat.com", ts);
    let e2 = format!("ap2_{}@chat.com", ts);
    let _u1 = signup(&app, &e1, "Ap1").await;
    let u2 = signup(&app, &e2, "Ap2").await;

    let cookie = login(&app, json!({ "email": e1, "password": PASSWORD_HASH })).await;

    let payload = json!({ "target_user_id": u2 });
    let first = Request::builder()
        .method(http::Method::POST)
        .uri("/friends/request")
        .header(http::header::CONTENT_TYPE, "application/json")
        .header(http::header::COOKIE, cookie.clone())
        .body(Body::from(serde_json::to_vec(&payload).unwrap()))
        .unwrap();

    let r1 = app.clone().oneshot(first).await.unwrap();
    assert_eq!(r1.status(), StatusCode::OK);

    let second = Request::builder()
        .method(http::Method::POST)
        .uri("/friends/request")
        .header(http::header::CONTENT_TYPE, "application/json")
        .header(http::header::COOKIE, cookie)
        .body(Body::from(serde_json::to_vec(&payload).unwrap()))
        .unwrap();

    let r2 = app.oneshot(second).await.unwrap();
    assert_eq!(r2.status(), StatusCode::CONFLICT);

    let body_bytes = r2.into_body().collect().await.unwrap().to_bytes();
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
async fn test_send_friend_request_unauthorized() {
    let (app, _) = setup_test_app().await;
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let e2 = format!("ua2_{}@chat.com", ts);
    let u2 = signup(&app, &e2, "Ua2").await;

    let req = Request::builder()
        .method(http::Method::POST)
        .uri("/friends/request")
        .header(http::header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            serde_json::to_vec(&json!({ "target_user_id": u2 })).unwrap(),
        ))
        .unwrap();

    let res = app.oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
}
