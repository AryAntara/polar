use axum::{Router, routing::post};

use crate::{
    modules::auth::handlers::{login::login, register::register},
    state::AppState,
};

pub mod contract;
pub mod dto;
pub mod entity;
pub mod handlers;
pub mod input;
pub mod repository;
pub mod service;

/// Routes are mounted under `/api/v1/auth` by `main`.
pub fn create_router() -> Router<AppState> {
    Router::<AppState>::new()
        .route("/register", post(register))
        .route("/login", post(login))
}
