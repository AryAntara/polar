use axum::extract::{ConnectInfo, State};
use axum_login::AuthSession;
use std::net::SocketAddr;

use crate::{
    modules::{
        auth::{backend::AuthBackend, dto::RegisterRequest, input::RegisterInput},
        user::{contract::service::UserServiceContract, dto::UserResponse},
    },
    state::AppState,
    util::http::{HttpResult, error::AppError, extractor::ValidJson, res::ApiResponse},
};

#[utoipa::path(
    post,
    path = "/api/v1/auth/register",
    request_body = RegisterRequest,
    responses(
        (status = 201, description = "User registered", body = UserResponse),
        (status = 400, description = "Validation failed")
    ),
    tag = "auth"
)]
pub async fn register(
    State(state): State<AppState>,
    auth_session: AuthSession<AuthBackend>,
    session: tower_sessions::Session,
    connect_info: ConnectInfo<SocketAddr>,
    ValidJson(payload): ValidJson<RegisterRequest>,
) -> HttpResult<UserResponse> {
    let ip = connect_info.0.ip().to_string();

    if !state.register_rate_limiter.check(&ip).await {
        return Err(AppError::TooManyRequests(
            "Too many registration attempts".to_string(),
        ));
    }

    let input = RegisterInput::from(payload);
    let user = state.users.create(input.into()).await?;

    auth_session.login(&user).await.map_err(|error| {
        tracing::error!(?error, "failed to create session after registration");
        AppError::Internal("Failed to create session".to_string())
    })?;

    session
        .insert("created_at", time::OffsetDateTime::now_utc())
        .await
        .ok();

    Ok(ApiResponse::created(
        UserResponse::from(user),
        "User registered successfully",
    ))
}
