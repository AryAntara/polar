//! Session authentication backend used by `axum-login`.
pub mod backend;
pub mod dto;
pub mod extractor;
pub mod handlers;
pub mod input;

use axum::{
    Router,
    routing::{get, post},
};

use crate::{
    modules::auth::handlers::{
        admin::ping, login::login, logout::logout, me::me, register::register,
    },
    state::AppState,
};

/// Routes are mounted under `/api/v1/auth` by `app.rs`.
pub fn create_router() -> Router<AppState> {
    Router::<AppState>::new()
        .route("/register", post(register))
        .route("/login", post(login))
        .route("/logout", post(logout))
        .route("/me", get(me))
        .route("/admin/ping", get(ping))
}
