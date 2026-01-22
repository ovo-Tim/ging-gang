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
async fn test_get_friend_list() {
    let (app, state) = setup_test_app().await;

    // Generate unique emails
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let email_user1 = format!("user1_{}@chat.com", ts);
    let email_user2 = format!("user2_{}@chat.com", ts);
    let email_user3 = format!("user3_{}@chat.com", ts);

    // Sign up users
    let u1 = signup(&app, &email_user1, "User1").await;
    let u2 = signup(&app, &email_user2, "User2").await;
    let u3 = signup(&app, &email_user3, "User3").await;

    // Add friend relations: U1 is friends with U2 and U3
    state
        .db
        .add_friend(u1, u2)
        .await
        .expect("Failed to add friend relation u1-u2");
    state
        .db
        .add_friend(u1, u3)
        .await
        .expect("Failed to add friend relation u1-u3");

    // Login as U1
    // Frontend hashes passwords before sending, so we need to send SHA256 hash
    let cookie_u1 = login(
        &app,
        json!({
            "email": email_user1,
            "password": PASSWORD_HASH
        }),
    )
    .await;

    // Test 1: Get friend list for U1
    let friends_req = Request::builder()
        .method(http::Method::GET)
        .uri("/friends")
        .header(http::header::COOKIE, cookie_u1.clone())
        .body(Body::empty())
        .unwrap();

    let res = app.clone().oneshot(friends_req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    let body_bytes = res.into_body().collect().await.unwrap().to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();

    // Verify response structure
    assert!(
        body.get("friends").is_some(),
        "Response should contain 'friends' field"
    );
    let friends = body["friends"].as_array().unwrap();
    assert_eq!(friends.len(), 2, "U1 should have 2 friends");

    // Verify friend IDs are present (order may vary)
    let friend_ids: Vec<i32> = friends
        .iter()
        .map(|f| f["id"].as_i64().unwrap() as i32)
        .collect();
    assert!(friend_ids.contains(&u2), "U1's friends should include U2");
    assert!(friend_ids.contains(&u3), "U1's friends should include U3");

    // Verify friend details
    let friend2 = friends
        .iter()
        .find(|f| f["id"].as_i64().unwrap() as i32 == u2)
        .unwrap();
    assert_eq!(friend2["nickname"], "User2");
    assert_eq!(friend2["email"], email_user2);

    let friend3 = friends
        .iter()
        .find(|f| f["id"].as_i64().unwrap() as i32 == u3)
        .unwrap();
    assert_eq!(friend3["nickname"], "User3");
    assert_eq!(friend3["email"], email_user3);
}

#[tokio::test]
async fn test_get_friend_list_empty() {
    let (app, _) = setup_test_app().await;

    // Generate unique email
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let email_user = format!("lonely_{}@chat.com", ts);

    // Sign up user
    let _u1 = signup(&app, &email_user, "LonelyUser").await;

    // Login
    // Frontend hashes passwords before sending, so we need to send SHA256 hash
    let cookie = login(
        &app,
        json!({
            "email": email_user,
            "password": PASSWORD_HASH
        }),
    )
    .await;

    // Get friend list (should be empty)
    let friends_req = Request::builder()
        .method(http::Method::GET)
        .uri("/friends")
        .header(http::header::COOKIE, cookie)
        .body(Body::empty())
        .unwrap();

    let res = app.clone().oneshot(friends_req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    let body_bytes = res.into_body().collect().await.unwrap().to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();

    let friends = body["friends"].as_array().unwrap();
    assert_eq!(
        friends.len(),
        0,
        "User with no friends should return empty array"
    );
}

#[tokio::test]
async fn test_get_friend_list_unauthorized() {
    let (app, _) = setup_test_app().await;

    // Try to get friend list without authentication
    let friends_req = Request::builder()
        .method(http::Method::GET)
        .uri("/friends")
        .body(Body::empty())
        .unwrap();

    let res = app.oneshot(friends_req).await.unwrap();
    assert_eq!(
        res.status(),
        StatusCode::UNAUTHORIZED,
        "Unauthenticated request should return 401"
    );
}

#[tokio::test]
async fn test_get_friend_list_bidirectional() {
    let (app, state) = setup_test_app().await;

    // Generate unique emails
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let email_user1 = format!("bidir1_{}@chat.com", ts);
    let email_user2 = format!("bidir2_{}@chat.com", ts);

    // Sign up users
    let u1 = signup(&app, &email_user1, "User1").await;
    let u2 = signup(&app, &email_user2, "User2").await;

    // Add friend relation (u1 < u2, so it will be stored as (u1, u2))
    state
        .db
        .add_friend(u1, u2)
        .await
        .expect("Failed to add friend relation");

    // Test from U1's perspective
    // Frontend hashes passwords before sending, so we need to send SHA256 hash
    let cookie_u1 = login(
        &app,
        json!({
            "email": email_user1,
            "password": PASSWORD_HASH
        }),
    )
    .await;

    let friends_req_u1 = Request::builder()
        .method(http::Method::GET)
        .uri("/friends")
        .header(http::header::COOKIE, cookie_u1)
        .body(Body::empty())
        .unwrap();

    let res = app.clone().oneshot(friends_req_u1).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body_bytes = res.into_body().collect().await.unwrap().to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();
    let friends = body["friends"].as_array().unwrap();
    assert_eq!(friends.len(), 1, "U1 should see U2 as friend");
    assert_eq!(friends[0]["id"].as_i64().unwrap() as i32, u2);

    // Test from U2's perspective (bidirectional friendship)
    // Frontend hashes passwords before sending, so we need to send SHA256 hash
    let cookie_u2 = login(
        &app,
        json!({
            "email": email_user2,
            "password": PASSWORD_HASH
        }),
    )
    .await;

    let friends_req_u2 = Request::builder()
        .method(http::Method::GET)
        .uri("/friends")
        .header(http::header::COOKIE, cookie_u2)
        .body(Body::empty())
        .unwrap();

    let res = app.oneshot(friends_req_u2).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body_bytes = res.into_body().collect().await.unwrap().to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();
    let friends = body["friends"].as_array().unwrap();
    assert_eq!(friends.len(), 1, "U2 should see U1 as friend");
    assert_eq!(friends[0]["id"].as_i64().unwrap() as i32, u1);
}
