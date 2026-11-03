use axum::{
    Router,
    http::StatusCode,
    routing::{get, post},
};
use sqlx::MySqlPool;

use crate::{http::res::ApiResponse, state::AppState};

pub mod dto;
pub mod handlers;
pub mod input;
pub mod queries;
pub mod service;

use handlers::register::register;

pub fn create_router(state: AppState) -> Router<AppState> {
    Router::<AppState>::new()
        .route(
            "/health",
            get(|| async { ApiResponse::<String>::message(StatusCode::OK, "Halo") }),
        )
        .route("/register", post(register))
        .with_state(state)
}
