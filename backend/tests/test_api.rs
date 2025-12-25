#[cfg(test)]
mod tests {
    use axum::{
        Router,
        body::Body,
        http::{self, Request, StatusCode},
    };
    use backend::router; // Import router module
    use backend::state;
    use http::HeaderValue;
    use http_body_util::BodyExt;
    use serde_json::json; // for collect().await.to_bytes()
    use std::sync::Arc;
    use tower::ServiceExt; // for oneshot
    use tracing::Level;
    use tracing_subscriber::{filter::EnvFilter, prelude::*};

    /// Helper to build the app specifically for testing using router::init
    async fn setup_test_app() -> Router {
        // Initialize logging
        let filter = EnvFilter::builder()
            .with_default_directive(Level::INFO.into())
            .from_env_lossy();
        let _ = tracing_subscriber::registry()
            .with(tracing_subscriber::fmt::layer())
            .with(filter)
            .try_init();

        // Initialize State
        let backend_state = Arc::new(state::State::new().await.expect("Failed to init state"));

        let backend = state::Backend {
            state: backend_state,
        };

        // Call router::init directly, which handles all routes, Session, and Auth layers
        router::init(&backend).await
    }

    async fn login(app: &Router, login_payload: serde_json::Value) -> HeaderValue {
        let login_req = Request::builder()
            .method(http::Method::POST)
            .uri("/login")
            .header(http::header::CONTENT_TYPE, "application/json")
            .body(Body::from(serde_json::to_vec(&login_payload).unwrap()))
            .unwrap();
        let login_res = app.clone().oneshot(login_req).await.unwrap();

        let status = login_res.status();
        if status != StatusCode::OK {
            let body_bytes = login_res.into_body().collect().await.unwrap().to_bytes();
            let body_str = String::from_utf8_lossy(&body_bytes);
            panic!(
                "Login request failed with status {}. Body: {}",
                status, body_str
            );
        }

        login_res
            .headers()
            .get(http::header::SET_COOKIE)
            .expect("Login succeeded but 'Set-Cookie' header was missing")
            .clone()
    }

    #[tokio::test]
    async fn test_login_flow() {
        let app = setup_test_app().await;

        // --- STEP 1: LOGIN ---
        let login_payload = serde_json::json!({
            "email": "dummy@example.com",
            "password": "password_hash123"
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

    #[tokio::test]
    async fn test_llm_flow() {
        let app = setup_test_app().await;

        // --- STEP 1: LOGIN ---
        let login_payload = serde_json::json!({
            "email": "dummy@example.com",
            "password": "password_hash123"
        });

        let cookie = login(&app, login_payload).await;

        let payload = serde_json::json!({ "prompt": "你好" });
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
}
