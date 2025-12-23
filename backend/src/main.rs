use axum::{
    Router,
    routing::{get, post},
};
use backend::apis;
use backend::state;
use http::{Method, header};
use std::sync::Arc;
use tower::ServiceBuilder;
use tower_http::cors::{Any, CorsLayer};
use tracing::Level;
use tracing::info;
use tracing_subscriber::{filter::EnvFilter, prelude::*};

#[tokio::main]
async fn main() {
    let filter = EnvFilter::builder()
        .with_default_directive(Level::INFO.into())
        .from_env_lossy();
    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        .with(filter)
        .init();

    let shared_state = Arc::new(
        state::State::new()
            .await
            .expect("Error occurred while initializing state"),
    );

    let cors_layer = CorsLayer::new()
        .allow_origin(Any) // Open access to selected route
        .allow_methods(vec![Method::GET, Method::POST])
        .allow_headers(vec![header::CONTENT_TYPE]);

    let app = Router::new()
        .route("/", get(|| async { "Hello, Ging Gang!" }))
        .route("/signup", post(apis::sign_up))
        .with_state(shared_state)
        .layer(ServiceBuilder::new().layer(cors_layer));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .expect("Error occurred while binding to port 3000");

    info!("listening on {}", listener.local_addr().unwrap());

    axum::serve(listener, app)
        .await
        .expect("Error occurred while serving requests");
}
