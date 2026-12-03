use axum::{
    Router,
    routing::{get, post},
};

use crate::{
    modules::auth::handlers::{login::login, logout::logout, me::me, register::register},
    state::AppState,
};

pub mod backend;
pub mod contract;
pub mod dto;
pub mod handlers;
pub mod input;
pub mod service;

/// Routes are mounted under `/api/v1/auth` by `main`.
pub fn create_router() -> Router<AppState> {
    Router::<AppState>::new()
        .route("/register", post(register))
        .route("/login", post(login))
        .route("/logout", post(logout))
        .route("/me", get(me))
}
