use backend::router::init;
use backend::state;
use backend::state::Backend;
use std::sync::Arc;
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

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .expect("Error occurred while binding to port 3000");

    info!("listening on {}", listener.local_addr().unwrap());

    let app = init(&backend).await;

    axum::serve(listener, app)
        .await
        .expect("Error occurred while serving requests");
}
