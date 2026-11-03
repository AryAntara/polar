use std::collections::HashMap;

use crate::http::HttpResult;
use crate::http::error::AppError;
use crate::http::extractor::ValidJson;
use crate::http::res::ApiResponse;
use crate::modules::auth::service::register_user;
use crate::{
    modules::auth::dto::{RegisterRequest, RegisterResponse}, // Sesuaikan nama DTO milikmu
    state::AppState,
};
use axum::Error;
use axum::{Json, extract::State, http::StatusCode};

pub async fn register(
    State(state): State<AppState>,
    ValidJson(payload): ValidJson<RegisterRequest>,
) -> HttpResult<RegisterResponse> {
    tracing::info!("{:?}", payload);

    let user_crerated = register_user(&state.db, payload.into()).await;
    match user_crerated {
        Ok(user) => Ok(ApiResponse::<RegisterResponse>::created(
            RegisterResponse::from(user),
            "Berhasil mendaftarkan user baru",
        )),
        Err(e) => Err(e),
    }
}
