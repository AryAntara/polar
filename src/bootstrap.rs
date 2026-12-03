use std::{error::Error, sync::Arc, time::Duration};

use axum_login::AuthManagerLayerBuilder;
use time::Duration as TimeDuration;
use tower_sessions::{
    Expiry, SessionManagerLayer, cookie::SameSite, session_store::ExpiredDeletion,
};
use tower_sessions_sqlx_store::MySqlStore;

use crate::{
    app::AppAuthLayer,
    config::{db, env::Config},
    modules::{auth::backend::AuthBackend, user::service::UserService},
    queue,
    state::AppState,
};

pub struct AppParts {
    pub state: AppState,
    pub auth_layer: AppAuthLayer,
}

/// Set up config, database, sessions, auth, and background workers.
pub async fn build() -> Result<AppParts, Box<dyn Error>> {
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
            .continuously_delete_expired(Duration::from_secs(60)),
    );

    let session_layer = SessionManagerLayer::new(session_store)
        .with_name("session")
        .with_http_only(true)
        .with_same_site(SameSite::Lax)
        .with_secure(config.session_secure)
        .with_expiry(Expiry::OnInactivity(TimeDuration::seconds(
            config.session_ttl_secs as i64,
        )));

    let users = Arc::new(UserService::new(pool.clone()));
    let auth_backend = AuthBackend::new(users.clone());
    let auth_layer = AuthManagerLayerBuilder::new(auth_backend, session_layer).build();

    queue::spawn(pool.clone());

    let state = AppState::new(pool, config, users);

    Ok(AppParts { state, auth_layer })
}
