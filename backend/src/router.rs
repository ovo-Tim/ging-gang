use crate::apis;
use crate::ws;
use crate::pg_session_store::PgSessionStore;
use crate::state::Backend;
use axum::Router;
use axum::http::Method;
use axum::http::header;
use axum::routing::{get, post};
use axum::extract::DefaultBodyLimit;
use std::sync::Arc;
use tower::ServiceBuilder;
use tower_http::cors::{Any, CorsLayer};

/// Init router
pub async fn init(backend: &Backend) -> Router {
    // Set up CORS layer
    let cors_layer = CorsLayer::new()
        .allow_origin(Any) // Open access to selected route
        .allow_methods(vec![Method::GET, Method::POST])
        .allow_headers(vec![header::CONTENT_TYPE]);

    // Set up session layer
    let session_store = PgSessionStore::new(&backend.state.config.session_db_config)
        .await
        .expect("Error occurred while initializing session store");
    let session_layer = tower_sessions::SessionManagerLayer::new(session_store)
        .with_secure(false)
        .with_expiry(tower_sessions::Expiry::OnInactivity(time::Duration::days(
            7,
        )));
    let auth_layer =
        axum_login::AuthManagerLayerBuilder::new(backend.clone(), session_layer).build();

    Router::new()
        .route("/", get(|| async { "Hello, Ging Gang!" }))
        .route("/me", get(apis::get_me))
        .route("/signup", post(apis::sign_up))
        .route("/login", post(apis::login))
        .route("/logout", post(apis::logout))
        .route("/chat", post(apis::get_chat))
        .route("/chat/send_text", post(apis::send_text_message))
        .route("/chat/send_image", post(apis::send_image_message).layer(DefaultBodyLimit::max(10 * 1024 * 1024)))
        .route("/chat/history", get(apis::get_chat_history))
        .route("/chat/image/{msg_id}", get(apis::get_chat_image))
        .route("/chat/mark_read", post(apis::mark_chat_read)) 
        .route("/chat/unread_summary", get(apis::get_unread_summary)) 
        .route("/ws", get(ws::ws_handler))
        .with_state(Arc::clone(&backend.state))
        .layer(ServiceBuilder::new().layer(cors_layer).layer(auth_layer))
}
