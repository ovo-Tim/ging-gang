use axum::{
    Router,
    routing::{get, post},
};
use backend::apis;
use backend::pg_session_store::PgSessionStore;
use backend::state;
use backend::state::Backend;
use http::{Method, header};
use std::sync::Arc;
use tower::ServiceBuilder;
use tower_http::cors::{Any, CorsLayer};
use tracing::Level;
use tracing::info;
use tracing_subscriber::{filter::EnvFilter, prelude::*};

#[tokio::main]
async fn main() {
    // Set up logging
    let filter = EnvFilter::builder()
        .with_default_directive(Level::INFO.into())
        .from_env_lossy();
    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        .with(filter)
        .init();

    // Set up states
    let backend_state = Arc::new(
        state::State::new()
            .await
            .expect("Error occurred while initializing state"),
    );
    let backend = Backend {
        state: backend_state,
    };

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

    let app = Router::new()
        .route("/", get(|| async { "Hello, Ging Gang!" }))
        .route("/me", get(apis::get_me))
        .route("/signup", post(apis::sign_up))
        .route("/login", post(apis::login))
        .route("/logout", post(apis::logout))
        .with_state(Arc::clone(&backend.state))
        .layer(ServiceBuilder::new().layer(cors_layer).layer(auth_layer));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .expect("Error occurred while binding to port 3000");

    info!("listening on {}", listener.local_addr().unwrap());

    axum::serve(listener, app)
        .await
        .expect("Error occurred while serving requests");
}
