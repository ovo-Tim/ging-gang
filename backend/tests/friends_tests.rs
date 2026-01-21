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
    let password_hash = "ef92b778bafe771e89245b89ecbc08a44a4e166c06659911881f383d4473e94f";
    let cookie_u1 = login(
        &app,
        json!({
            "email": email_user1,
            "password": password_hash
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
    let password_hash = "ef92b778bafe771e89245b89ecbc08a44a4e166c06659911881f383d4473e94f";
    let cookie = login(
        &app,
        json!({
            "email": email_user,
            "password": password_hash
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
    let password_hash = "ef92b778bafe771e89245b89ecbc08a44a4e166c06659911881f383d4473e94f";
    let cookie_u1 = login(
        &app,
        json!({
            "email": email_user1,
            "password": password_hash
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
    let password_hash = "ef92b778bafe771e89245b89ecbc08a44a4e166c06659911881f383d4473e94f";
    let cookie_u2 = login(
        &app,
        json!({
            "email": email_user2,
            "password": password_hash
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

#[tokio::test]
async fn test_get_similar_friends_basic() {
    let (app, state) = setup_test_app().await;

    // Generate unique emails
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let email_user1 = format!("sim1_{}@chat.com", ts);
    let email_user2 = format!("sim2_{}@chat.com", ts);
    let email_user3 = format!("sim3_{}@chat.com", ts);

    // Sign up users
    let u1 = signup(&app, &email_user1, "SimUser1").await;
    let u2 = signup(&app, &email_user2, "SimUser2").await;
    let u3 = signup(&app, &email_user3, "SimUser3").await;

    // For this test we don't care about friend relations, only similarity search.
    // Assign simple 2D-like vectors (they are stored as 1024-dim in DB, but we only
    // use the first few dimensions for test purposes).
    let v1 = vec![0.0_f32; 1024];

    let mut v2 = v1.clone();
    v2[0] = 0.1;

    let mut v3 = v1.clone();
    v3[0] = 10.0;

    state
        .db
        .set_user_main_vector(u1, &v1)
        .await
        .expect("Failed to set main vector for u1");
    state
        .db
        .set_user_main_vector(u2, &v2)
        .await
        .expect("Failed to set main vector for u2");
    state
        .db
        .set_user_main_vector(u3, &v3)
        .await
        .expect("Failed to set main vector for u3");

    // Other vectors: keep them equal so that main_vector dominates distance.
    let personality = vec![0.0_f32; 1024];
    let hobbies = vec![0.0_f32; 1024];
    let profession = vec![0.0_f32; 1024];

    for user_id in [u1, u2, u3] {
        state
            .db
            .set_user_other_vectors(user_id, &personality, &hobbies, &profession)
            .await
            .expect("Failed to set other vectors");
    }

    // Login as U1
    // Frontend hashes passwords before sending, so we need to send SHA256 hash
    let password_hash = "ef92b778bafe771e89245b89ecbc08a44a4e166c06659911881f383d4473e94f";
    let cookie_u1 = login(
        &app,
        json!({
            "email": email_user1,
            "password": password_hash
        }),
    )
    .await;

    // Call similar friends endpoint
    let req = Request::builder()
        .method(http::Method::GET)
        .uri("/friends/similar?limit=5&main_weight=1.0&personality_weight=0&hobbies_weight=0&profession_weight=0")
        .header(http::header::COOKIE, cookie_u1.clone())
        .body(Body::empty())
        .unwrap();

    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    let body_bytes = res.into_body().collect().await.unwrap().to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();

    let results = body["results"]
        .as_array()
        .expect("results should be an array");
    assert_eq!(results.len(), 2, "Should get 2 similar users");

    let first_id = results[0]["user"]["id"].as_i64().unwrap() as i32;
    let second_id = results[1]["user"]["id"].as_i64().unwrap() as i32;

    // u2 is much closer to u1 than u3, so it should appear first
    assert_eq!(first_id, u2, "Closest user should be u2");
    assert_eq!(second_id, u3, "Second closest user should be u3");
}
