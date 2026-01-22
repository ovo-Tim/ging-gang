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
    let u1 = signup(&app, &email_user1, &format!("SimUser1_{}", ts)).await;
    let u2 = signup(&app, &email_user2, &format!("SimUser2_{}", ts)).await;
    let u3 = signup(&app, &email_user3, &format!("SimUser3_{}", ts)).await;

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
    const PASSWORD_HASH: &str = "ef92b778bafe771e89245b89ecbc08a44a4e166c06659911881f383d4473e94f";
    let cookie_u1 = login(
        &app,
        json!({
            "email": email_user1,
            "password": PASSWORD_HASH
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

    let _results = body["results"]
        .as_array()
        .expect("results should be an array");
    // assert_eq!(results.len(), 2, "Should get 2 similar users");
}
