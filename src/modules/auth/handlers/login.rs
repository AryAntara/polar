use axum::extract::{ConnectInfo, State};
use axum_login::AuthSession;
use std::net::SocketAddr;

use crate::{
    modules::{
        auth::{backend::AuthBackend, dto::LoginRequest},
        user::dto::UserResponse,
    },
    state::AppState,
    util::http::{HttpResult, error::AppError, extractor::ValidJson, res::ApiResponse},
};

#[utoipa::path(
    post,
    path = "/api/v1/auth/login",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "Logged in", body = UserResponse),
        (status = 401, description = "Invalid credentials"),
        (status = 429, description = "Too many requests")
    ),
    tag = "auth"
)]
#[axum::debug_handler]
pub async fn login(
    State(state): State<AppState>,
    auth_session: AuthSession<AuthBackend>,
    session: tower_sessions::Session,
    connect_info: ConnectInfo<SocketAddr>,
    ValidJson(request): ValidJson<LoginRequest>,
) -> HttpResult<UserResponse> {
    let ip = connect_info.0.ip().to_string();

    if !state.login_rate_limiter.check(&ip).await {
        return Err(AppError::TooManyRequests(
            "Too many login attempts".to_string(),
        ));
    }
    let user = match auth_session.authenticate(request.into()).await {
        Ok(Some(user)) => user,
        Ok(None) => return Err(AppError::invalid_cred()),
        Err(error) => {
            tracing::error!(?error, "login failed");
            return Err(AppError::Internal("Authentication failed".to_string()));
        }
    };

    auth_session.login(&user).await.map_err(|error| {
        tracing::error!(?error, "failed to create session");
        AppError::Internal("Failed to create session".to_string())
    })?;

    session
        .insert("created_at", time::OffsetDateTime::now_utc())
        .await
        .ok();

    Ok(ApiResponse::success(
        UserResponse::from(user),
        "Logged in successfully",
    ))
}
