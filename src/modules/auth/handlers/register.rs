use axum::extract::State;
use axum_login::AuthSession;

use crate::{
    modules::{
        auth::{backend::AuthBackend, dto::RegisterRequest, input::RegisterInput},
        user::{contract::service::UserServiceContract, dto::UserResponse},
    },
    state::AppState,
    util::http::{HttpResult, error::AppError, extractor::ValidJson, res::ApiResponse},
};

pub async fn register(
    State(state): State<AppState>,
    auth_session: AuthSession<AuthBackend>,
    ValidJson(payload): ValidJson<RegisterRequest>,
) -> HttpResult<UserResponse> {
    let input = RegisterInput::from(payload);
    let user = state.users.create(input.into()).await?;

    auth_session.login(&user).await.map_err(|error| {
        tracing::error!(?error, "failed to create session after registration");
        AppError::Internal("Failed to create session".to_string())
    })?;

    Ok(ApiResponse::created(
        UserResponse::from(user),
        "User registered successfully",
    ))
}
