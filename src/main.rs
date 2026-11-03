use axum::{Router, extract::State, routing::get};

use crate::{
    config::{db, env::Config, logger},
    state::AppState,
};

pub mod config;
pub mod http;
pub mod modules;
pub mod shared;
pub mod state;
pub mod util;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Logger initiated
    let _guard = logger::watch();

    // Configuration
    let config = Config::parse();

    // DB config
    let db_url = config.db_url;
    let pool = db::init_pool(&db_url).await?;
    let _ = db::migrate(&pool).await;

    tracing::info!("Database was initiated!");

    // State registration
    let app_state = state::AppState::new(pool);
    let app: Router = Router::<AppState>::new()
        .route("/health", get(|| async { "OK" }))
        // Register sub-router atau handler di sini
        .nest(
            "/api/v1/auth",
            modules::auth::create_router(app_state.clone()),
        )
        .with_state(app_state); // <-- Inject state di sini

    // Setup server
    let bind_address = format!("{}:{}", config.host, config.port);
    let listener = tokio::net::TcpListener::bind(&bind_address).await?;

    tracing::info!("Server running on {}", bind_address);
    axum::serve(listener, app).await?;

    Ok(())
}
