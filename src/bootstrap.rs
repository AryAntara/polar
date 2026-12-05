use std::{error::Error, sync::Arc, time::Duration};

use axum_login::AuthManagerLayerBuilder;
use sqlx::MySqlPool;
use time::Duration as TimeDuration;
use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;
use tower_sessions::{
    Expiry, SessionManagerLayer, cookie::SameSite, session_store::ExpiredDeletion,
};
use tower_sessions_sqlx_store::MySqlStore;

use crate::{
    app::AppAuthLayer,
    config::{db, env::Config},
    modules::{auth::backend::AuthBackend, user::service::UserService},
    outbox, queues,
    state::AppState,
    util::rate_limit::RateLimiter,
};

/// HTTP stack built on top of a connected, migrated database.
pub struct HttpParts {
    pub state: AppState,
    pub auth_layer: AppAuthLayer,
    /// Kept so the caller can start the expired-session cleanup task.
    pub session_store: MySqlStore,
}

/// Background tasks that must be stopped when the process exits.
pub struct Background {
    queue: queues::QueueHandle,
    session_cleanup: SessionCleanup,
    outbox: outbox::OutboxHandle,
}

impl Background {
    /// Ask every background task to finish, then wait for it.
    pub async fn shutdown(self) {
        self.queue.shutdown().await;
        self.session_cleanup.shutdown().await;
        self.outbox.shutdown().await;
    }
}

/// Set up config, database, sessions, auth, and background workers.
pub async fn build() -> Result<(HttpParts, Background), Box<dyn Error>> {
    let config = Config::parse()?;

    let pool = db::init_pool(&config.db_url).await?;
    db::migrate(&pool).await?;
    tracing::info!("Database connection ready");

    let parts = build_http(pool.clone(), config).await?;
    let session_cleanup = SessionCleanup::spawn(parts.session_store.clone());
    let queue = queues::spawn(pool.clone());

    Ok((
        parts,
        Background {
            queue,
            session_cleanup,
            outbox: outbox::spawn(pool.clone()),
        },
    ))
}

/// Build the HTTP stack for an already-connected and migrated database.
///
/// Integration tests call this directly with a disposable `sqlx::test` pool,
/// so they share the exact same session and auth wiring as production.
pub async fn build_http(pool: MySqlPool, config: Config) -> Result<HttpParts, Box<dyn Error>> {
    let session_schema: String = sqlx::query_scalar("SELECT DATABASE()")
        .fetch_one(&pool)
        .await?;
    let session_store = MySqlStore::new(pool.clone())
        .with_schema_name(&session_schema)
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidInput, error))?
        .with_table_name("sessions")
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidInput, error))?;
    session_store.migrate().await?;

    let session_layer = SessionManagerLayer::new(session_store.clone())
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

    let login_rate_limiter = Arc::new(RateLimiter::new(5, Duration::from_secs(60)));
    let register_rate_limiter = Arc::new(RateLimiter::new(3, Duration::from_secs(60)));
    let (ws_broadcast, _) = tokio::sync::broadcast::channel(100);

    let state = AppState::new(
        pool,
        config,
        users,
        login_rate_limiter,
        register_rate_limiter,
        ws_broadcast,
    );

    Ok(HttpParts {
        state,
        auth_layer,
        session_store,
    })
}

/// Periodically delete expired rows from the session table.
struct SessionCleanup {
    shutdown: CancellationToken,
    handle: JoinHandle<()>,
}

impl SessionCleanup {
    fn spawn(store: MySqlStore) -> Self {
        let shutdown = CancellationToken::new();
        let token = shutdown.clone();
        let handle = tokio::spawn(async move {
            tokio::select! {
                _ = token.cancelled() => {}
                result = store.continuously_delete_expired(Duration::from_secs(60)) => {
                    if let Err(error) = result {
                        tracing::error!(?error, "session cleanup task stopped");
                    }
                }
            }
        });

        Self { shutdown, handle }
    }

    async fn shutdown(self) {
        self.shutdown.cancel();
        if let Err(error) = self.handle.await {
            tracing::error!(?error, "session cleanup task panicked");
        }
    }
}
