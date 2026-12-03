//! Entry point: initialize logging, build the app, and serve the listener.
use crate::config::logger;

pub mod app;
pub mod bootstrap;
pub mod config;
pub mod modules;
pub mod queue;
pub mod queues;
pub mod shared;
pub mod state;
pub mod util;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _guard = logger::watch();

    let parts = bootstrap::build().await?;
    let bind_address = format!("{}:{}", parts.state.config.host, parts.state.config.port);
    let listener = tokio::net::TcpListener::bind(&bind_address).await?;
    let app = app::router(parts.state, parts.auth_layer);

    tracing::info!("Server running on {}", bind_address);
    axum::serve(listener, app).await?;

    Ok(())
}
