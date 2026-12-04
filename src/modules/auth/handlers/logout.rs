use axum::http::StatusCode;
use axum_login::AuthSession;

use crate::{
    modules::auth::backend::AuthBackend,
    util::http::{HttpResult, error::AppError, res::ApiResponse},
};

#[utoipa::path(
    post,
    path = "/api/v1/auth/logout",
    responses((status = 200, description = "Logged out")),
    tag = "auth"
)]
pub async fn logout(auth_session: AuthSession<AuthBackend>) -> HttpResult<()> {
    auth_session.logout().await.map_err(|error| {
        tracing::error!(?error, "failed to destroy session");
        AppError::Internal("Failed to destroy session".to_string())
    })?;

    Ok(ApiResponse::message(
        StatusCode::OK,
        "Logged out successfully",
    ))
}
