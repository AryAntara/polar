use axum_login::AuthSession;

use crate::{
    modules::{
        auth::{backend::AuthBackend, dto::LoginRequest},
        user::dto::UserResponse,
    },
    util::http::{HttpResult, error::AppError, extractor::ValidJson, res::ApiResponse},
};

#[axum::debug_handler]
pub async fn login(
    auth_session: AuthSession<AuthBackend>,
    ValidJson(request): ValidJson<LoginRequest>,
) -> HttpResult<UserResponse> {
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

    Ok(ApiResponse::success(
        UserResponse::from(user),
        "Logged in successfully",
    ))
}
