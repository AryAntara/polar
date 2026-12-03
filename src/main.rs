//! HTTP server bootstrap: config, database, queue worker, router, listener.
use std::sync::Arc;

use axum::{Router, routing::get};
use axum_login::AuthManagerLayerBuilder;
use time::Duration as TimeDuration;
use tower_sessions::{
    Expiry, SessionManagerLayer, cookie::SameSite, session_store::ExpiredDeletion,
};
use tower_sessions_sqlx_store::MySqlStore;

use crate::{
    config::{db, env::Config, logger},
    modules::{auth::backend::AuthBackend, user::service::UserService},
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

    let session_schema: String = sqlx::query_scalar("SELECT DATABASE()")
        .fetch_one(&pool)
        .await?;
    let session_store = MySqlStore::new(pool.clone())
        .with_schema_name(&session_schema)
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidInput, error))?
        .with_table_name("sessions")
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidInput, error))?;
    session_store.migrate().await?;
    let _deletion_task = tokio::spawn(
        session_store
            .clone()
            .continuously_delete_expired(std::time::Duration::from_secs(60)),
    );

    let session_layer = SessionManagerLayer::new(session_store)
        .with_name("session")
        .with_http_only(true)
        .with_same_site(SameSite::Lax)
        .with_secure(config.session_secure)
        .with_expiry(Expiry::OnInactivity(TimeDuration::seconds(
            config.session_ttl_secs as i64,
        )));

    let auth_backend = AuthBackend::new(Arc::new(UserService::new(pool.clone())));
    let auth_layer = AuthManagerLayerBuilder::new(auth_backend, session_layer).build();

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
        .layer(auth_layer)
        .layer(middleware::cors::boot())
        .with_state(app_state);

    tracing::info!("Server running on {}", bind_address);
    axum::serve(listener, app).await?;

    Ok(())
}
