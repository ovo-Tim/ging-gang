#[cfg(test)]
mod tests {
    use axum::{
        Router,
        body::Body,
        http::{self, Request, StatusCode},
        routing::{get, post},
    };
    use backend::state::Backend;
    use backend::{apis, state};
    use http_body_util::BodyExt; // for collect().await.to_bytes()
    use std::sync::Arc;
    use tower::ServiceExt; // for oneshot // Assuming your logic is in a crate named 'backend'
    use tracing::Level;
    use tracing::error;
    use tracing_subscriber::{filter::EnvFilter, prelude::*};

    // Helper to build the app specifically for testing
    async fn setup_test_app() -> Router {
        let filter = EnvFilter::builder()
            .with_default_directive(Level::DEBUG.into())
            .from_env_lossy();
        tracing_subscriber::registry()
            .with(tracing_subscriber::fmt::layer())
            .with(filter)
            .init();

        // Initialize state as you do in main.rs
        let backend_state = Arc::new(state::State::new().await.expect("Failed to init state"));

        let backend = Backend {
            state: backend_state.clone(),
        };

        // For tests, you can use a MemoryStore instead of PgSessionStore
        // to avoid needing a live database for every test run.
        let session_store = tower_sessions::MemoryStore::default();
        let session_layer =
            tower_sessions::SessionManagerLayer::new(session_store).with_secure(false);

        let auth_layer = axum_login::AuthManagerLayerBuilder::new(backend, session_layer).build();

        Router::new()
            .route("/login", post(apis::login))
            .route("/me", get(apis::get_me))
            .with_state(backend_state)
            .layer(auth_layer)
    }

    #[tokio::test]
    async fn test_login_flow() {
        let app = setup_test_app().await;

        // --- STEP 1: LOGIN ---
        let login_payload = serde_json::json!({
            "email": "dummy@example.com",
            "password": "password_hash123"
        });

        let login_req = Request::builder()
            .method(http::Method::POST)
            .uri("/login")
            .header(http::header::CONTENT_TYPE, "application/json")
            .body(Body::from(serde_json::to_vec(&login_payload).unwrap()))
            .unwrap();

        // Use clone() so we can use the app again for the next request
        let login_res = app.clone().oneshot(login_req).await.unwrap();

        if login_res.status() != StatusCode::OK {
            let status = login_res.status();
            error!("Login failed with status: {:?}", status);
            panic!("Login failed with status: {:?}", status);
        }

        // Extract the session cookie
        let cookie = login_res
            .headers()
            .get(http::header::SET_COOKIE)
            .expect("No Set-Cookie header found")
            .clone();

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
        assert_eq!(body["user"]["email"], "dummy@example.com");

        // --- STEP 3: GET ME (Unauthenticated/No Cookie) ---
        let anon_req = Request::builder()
            .method(http::Method::GET)
            .uri("/me")
            .body(Body::empty())
            .unwrap();

        let anon_res = app.oneshot(anon_req).await.unwrap();
        assert_eq!(anon_res.status(), StatusCode::UNAUTHORIZED);
    }
}
