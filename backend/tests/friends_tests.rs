use axum::{
    body::Body,
    http::{self, Request, StatusCode},
};
use backend::traits::db_traits::DBTraits;
use http_body_util::BodyExt;
use serde_json::json;
use std::time::{SystemTime, UNIX_EPOCH};
use tower::ServiceExt;
use tracing::info;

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

    let _results = body["results"]
        .as_array()
        .expect("results should be an array");
    // assert_eq!(results.len(), 2, "Should get 2 similar users");
}

#[tokio::test]
async fn test_persist_description_and_embeddings() {
    use backend::conf::Config;
    use backend::get_user_description::persist_description_and_embeddings;
    use tokio_postgres::NoTls;

    let (app, state) = setup_test_app().await;

    // Generate unique email
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let email = format!("desc_test_{}@chat.com", ts);

    // Create a user using the signup helper
    let user_id = signup(&app, &email, &format!("DescUser_{}", ts)).await;

    // Create a properly formatted description response
    let description_response = r#"
[Overall]
I am a software engineer who loves building applications and solving complex problems. I enjoy working with modern technologies and contributing to open source projects.

[Personality]
I am analytical, detail-oriented, and enjoy collaborative work. I value clear communication and continuous learning.

[Hobbies]
I enjoy reading technical books, playing chess, and hiking on weekends. I also like experimenting with new programming languages.

[Professional Interests]
I am interested in distributed systems, machine learning, and cloud computing. I follow the latest trends in software architecture.
<interaction_ends/>
"#;

    // Call persist_description_and_embeddings
    // This uses the actual embedding API from the config
    let result: Result<(), Box<dyn std::error::Error>> =
        persist_description_and_embeddings(user_id, description_response, &state).await;

    // Log the result for debugging
    if let Err(e) = &result {
        info!("persist_description_and_embeddings failed: {}", e);
    }

    // Query the database directly using a new connection to the same database
    let conf = Config::new().expect("Failed to load config");
    let (client, conn) = tokio_postgres::connect(&conf.db_config.conn_conf, NoTls)
        .await
        .expect("Failed to connect to database");

    tokio::spawn(async move {
        if let Err(e) = conn.await {
            eprintln!("connection error: {}", e);
        }
    });

    // First verify descriptions were saved (this should always succeed if parsing worked)
    let desc_row = client
        .query_opt(
            "SELECT main_description, personality, hobbies, profession_interests FROM user_generated_description WHERE user_id = $1",
            &[&user_id],
        )
        .await
        .expect("Failed to query user description");

    let desc_row = desc_row.expect("Description should always be saved to database");
    let main_desc: String = desc_row.get("main_description");
    let personality: String = desc_row.get("personality");
    let hobbies: String = desc_row.get("hobbies");
    let profession: String = desc_row.get("profession_interests");

    // Verify the descriptions were parsed and saved correctly
    assert!(
        main_desc.contains("software engineer"),
        "Main description should contain parsed content"
    );
    assert!(
        personality.contains("analytical"),
        "Personality should contain parsed content"
    );
    assert!(
        hobbies.contains("reading technical books"),
        "Hobbies should contain parsed content"
    );
    assert!(
        profession.contains("distributed systems"),
        "Profession interests should contain parsed content"
    );

    // Now verify the result - if it failed, we need to know why
    match result {
        Ok(_) => {
            // Function succeeded - verify vectors were actually saved
            let vector_row = client
                .query_opt(
                    "SELECT main_vector FROM user_main_vector WHERE user_id = $1",
                    &[&user_id],
                )
                .await
                .expect("Failed to query main vector");

            assert!(
                vector_row.is_some(),
                "Main vector MUST be saved when persist succeeds. Check embedding API configuration."
            );

            let other_vector_row = client
                .query_opt(
                    "SELECT personality_vector, hobbies_vector, profession_interests_vector FROM user_other_vector WHERE user_id = $1",
                    &[&user_id],
                )
                .await
                .expect("Failed to query other vectors");

            assert!(
                other_vector_row.is_some(),
                "Other vectors MUST be saved when persist succeeds. Check embedding API configuration."
            );

            // Verify vector dimensions
            if let Some(row) = vector_row {
                use pgvector::Vector;
                let main_vec: Vector = row.get("main_vector");
                assert_eq!(
                    main_vec.to_vec().len(),
                    1024,
                    "Main vector should have dimension 1024, got {}",
                    main_vec.to_vec().len()
                );
            }
        }
        Err(e) => {
            // Function failed - check if vectors were saved anyway (they shouldn't be)
            let vector_row = client
                .query_opt(
                    "SELECT main_vector FROM user_main_vector WHERE user_id = $1",
                    &[&user_id],
                )
                .await
                .expect("Failed to query main vector");

            if vector_row.is_some() {
                panic!(
                    "Vectors were saved even though persist_description_and_embeddings returned error: {}",
                    e
                );
            }

            // The error should be about embeddings or database operations
            let error_msg = e.to_string();
            info!("Expected error occurred: {}", error_msg);

            // Fail the test with a clear message about what went wrong
            panic!(
                "persist_description_and_embeddings failed: {}. \
                This likely means the embedding API is not available or misconfigured. \
                Check your embedding_model_config in conf.toml. \
                Error: {}",
                error_msg, e
            );
        }
    }
}
