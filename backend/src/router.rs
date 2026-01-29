use crate::apis;
use crate::msg_handler;
use crate::pg_session_store::PgSessionStore;
use crate::state::Backend;
use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::http::{HeaderValue, Method};
use axum::routing::{get, post};
use std::sync::Arc;
use tower::ServiceBuilder;
use tower_http::cors::CorsLayer;

/// Init router
pub async fn init(backend: &Backend) -> Router {
    // Set up CORS layer
    // let frontend_origin = HeaderValue::from_static("http://127.0.0.1:5500");

    let cors_layer = CorsLayer::new()
        // For credentialed requests, the origin must be explicit, not `*`
        // .allow_origin(frontend_origin)
        .allow_methods(vec![Method::GET, Method::POST, Method::OPTIONS])
        // With credentials, we cannot use wildcard headers; list what the frontend sends.
        .allow_headers(vec![
            axum::http::header::CONTENT_TYPE,
            axum::http::header::ACCEPT,
        ])
        .allow_credentials(true);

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
        .route("/user/description", post(apis::get_user_description))
        .route(
            "/user/customized_description",
            post(apis::set_customized_description),
        )
        .route("/chat/send_text", post(apis::send_text_message))
        .route(
            "/chat/send_image",
            post(apis::send_image_message).layer(DefaultBodyLimit::max(10 * 1024 * 1024)),
        )
        .route("/chat/history", get(apis::get_chat_history))
        .route("/chat/image/{msg_id}", get(apis::get_chat_image))
        .route("/chat/mark_read", post(apis::mark_chat_read))
        .route("/pfp/default", get(apis::get_default_pfp))
        .route("/pfp/{user_id}", get(apis::get_pfp))
        .route(
            "/pfp",
            post(apis::edit_pfp).layer(DefaultBodyLimit::max(10 * 1024 * 1024)),
        )
        .route("/chat/unread_summary", get(apis::get_unread_summary))
        .route("/friends", get(apis::get_friend_list))
        .route("/friends/pending", get(apis::get_pending_friends))
        .route("/friends/sent_pending", get(apis::get_sent_pending_friends))
        .route("/friends/request", post(apis::send_friend_request))
        .route("/friends/accept", post(apis::accept_friend_request))
        .route("/friends/deny", post(apis::deny_friend_request))
        .route("/friends/block", post(apis::block_friend))
        .route("/friends/unblock", post(apis::unblock_friend))
        .route("/friends/blocked", get(apis::get_blocked_users))
        .route("/friends/blocked_by", get(apis::get_blocked_by_users))
        .route("/friends/similar", get(apis::get_similar_friends))
        .route("/msg_handle_ws", get(msg_handler::msg_handler))
        .with_state(Arc::clone(&backend.state))
        .layer(ServiceBuilder::new().layer(cors_layer).layer(auth_layer))
}
