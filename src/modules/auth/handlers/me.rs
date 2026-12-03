use axum_login::AuthSession;

use crate::{
    modules::{auth::backend::AuthBackend, user::dto::UserResponse},
    util::http::{HttpResult, error::AppError, res::ApiResponse},
};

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
