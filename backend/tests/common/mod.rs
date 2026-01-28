use axum::{
    Router,
    body::Body,
    extract::connect_info::ConnectInfo,
    http::{self, Request, StatusCode},
};
use backend::router;
use backend::state;
use http::HeaderValue;
use http_body_util::BodyExt;
use serde_json::json;
use std::net::SocketAddr;
use std::sync::Arc;
use tower::ServiceExt;
use tracing::Level;
use tracing_subscriber::{filter::EnvFilter, prelude::*}; // for `oneshot`

/// Helper to build the app specifically for testing using `router::init`.
pub async fn setup_test_app() -> (Router, Arc<state::State>) {
    // Initialize logging once for tests (subsequent calls are no-ops).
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
        state: backend_state.clone(),
    };

    let router = router::init(&backend)
        .await
        // Add a mock connect info layer for testing rate limiting
        .layer(axum::middleware::from_fn(
            |mut req: Request<Body>, next: axum::middleware::Next| async {
                req.extensions_mut()
                    .insert(ConnectInfo(SocketAddr::from(([127, 0, 0, 1], 3000))));
                next.run(req).await
            },
        ));

    (router, backend_state)
}

pub async fn login(app: &Router, login_payload: serde_json::Value) -> HeaderValue {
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

pub async fn signup(app: &Router, email: &str, nickname: &str) -> i32 {
    // Frontend hashes passwords before sending, so we need to send SHA256 hash
    // SHA256("password123") = ef92b778bafe771e89245b89ecbc08a44a4e166c06659911881f383d4473e94f
    let password_hash = "ef92b778bafe771e89245b89ecbc08a44a4e166c06659911881f383d4473e94f";
    let payload = json!({
        "email": email,
        "password": password_hash,
        "nickname": nickname
    });

    let req = Request::builder()
        .method(http::Method::POST)
        .uri("/signup")
        .header(http::header::CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_vec(&payload).unwrap()))
        .unwrap();

    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();

    let body_bytes = res.into_body().collect().await.unwrap().to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();

    if status != StatusCode::OK {
        panic!(
            "Signup failed with status {}. Body: {}",
            status,
            serde_json::to_string_pretty(&body).unwrap()
        );
    }

    // Check for error field in response (signup endpoint returns 200 OK even on error)
    if body.get("error").is_some() {
        panic!(
            "Signup failed. Response body: {}",
            serde_json::to_string_pretty(&body).unwrap()
        );
    }

    body["user_id"].as_i64().unwrap_or_else(|| {
        panic!(
            "Signup should return user_id. Response body: {}",
            serde_json::to_string_pretty(&body).unwrap()
        )
    }) as i32
}
