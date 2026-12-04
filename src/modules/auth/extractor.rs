use axum::extract::FromRequestParts;
use axum_login::AuthSession;

use crate::{
    modules::auth::backend::AuthBackend, modules::user::entity::User, util::http::error::AppError,
};

/// Extractor that requires an authenticated user with the `admin` role.
pub struct AdminUser(pub User);

impl<S> FromRequestParts<S> for AdminUser
where
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        state: &S,
    ) -> Result<Self, Self::Rejection> {
        let auth_session = AuthSession::<AuthBackend>::from_request_parts(parts, state)
            .await
            .map_err(|_| AppError::Unauthorized("Authentication required".to_string()))?;

        let user = auth_session
            .user()
            .await
            .ok_or_else(|| AppError::Unauthorized("Authentication required".to_string()))?;

        if user.role != "admin" {
            return Err(AppError::Forbidden);
        }

        Ok(AdminUser(user))
    }
}
