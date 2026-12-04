use axum_login::AuthSession;

use crate::{
    modules::{auth::backend::AuthBackend, user::dto::UserResponse},
    util::http::{HttpResult, error::AppError, res::ApiResponse},
};

#[utoipa::path(
    get,
    path = "/api/v1/auth/me",
    responses(
        (status = 200, description = "Current user", body = UserResponse),
        (status = 401, description = "Authentication required")
    ),
    tag = "auth",
    security(("session" = []))
)]
pub async fn me(auth_session: AuthSession<AuthBackend>) -> HttpResult<UserResponse> {
    let Some(user) = auth_session.user().await else {
        return Err(AppError::Unauthorized(
            "Authentication required".to_string(),
        ));
    };

    Ok(ApiResponse::success(
        UserResponse::from(user),
        "Current user",
    ))
}
