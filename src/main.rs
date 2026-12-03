//! HTTP server bootstrap: config, database, queue worker, router, listener.
use axum::{Router, routing::get};

use crate::{
    config::{db, env::Config, logger},
    state::AppState,
    util::http::middleware,
};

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

    let config = Config::parse()?;

    let pool = db::init_pool(&config.db_url).await?;
    db::migrate(&pool).await?;
    tracing::info!("Database connection ready");

    let queue = queue::boot(pool.clone());
    tokio::spawn(async move {
        tracing::info!("Starting queue worker");
        queue.work().await;
    });

    let bind_address = format!("{}:{}", config.host, config.port);
    let listener = tokio::net::TcpListener::bind(&bind_address).await?;

    let app_state = state::AppState::new(pool, config);
    let app: Router = Router::<AppState>::new()
        .route("/health", get(|| async { "OK" }))
        .nest("/api/v1/auth", modules::auth::create_router())
        .layer(middleware::cors::boot())
        .with_state(app_state);

    tracing::info!("Server running on {}", bind_address);
    axum::serve(listener, app).await?;

    Ok(())
}
