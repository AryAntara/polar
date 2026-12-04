use axum::{Router, extract::State, http::StatusCode, response::IntoResponse, routing::get};
use axum_login::AuthManagerLayer;
use tower_sessions_sqlx_store::MySqlStore;

use crate::{
    modules::auth::{backend::AuthBackend, create_router},
    state::AppState,
    util::http::middleware,
};

pub type AppAuthLayer = AuthManagerLayer<AuthBackend, MySqlStore>;

/// Build the HTTP router. Kept separate from startup so tests can reuse it.
pub fn router(state: AppState, auth_layer: AppAuthLayer) -> Router {
    Router::<AppState>::new()
        .route("/health", get(|| async { "OK" }))
        .route("/health/ready", get(ready))
        .nest("/api/v1/auth", create_router())
        .layer(auth_layer)
        .layer(middleware::cors::boot())
        .with_state(state)
}

async fn ready(State(state): State<AppState>) -> impl IntoResponse {
    match sqlx::query("SELECT 1").execute(&state.db).await {
        Ok(_) => (StatusCode::OK, "OK").into_response(),
        Err(_) => (StatusCode::SERVICE_UNAVAILABLE, "not ready").into_response(),
    }
}
