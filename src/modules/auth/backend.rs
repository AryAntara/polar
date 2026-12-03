use std::sync::Arc;

use axum_login::{AuthUser, AuthnBackend};

use crate::{
    modules::{
        auth::input::LoginInput,
        user::{contract::service::UserServiceContract, entity::User, service::UserService},
    },
    util::{http::error::AppError, password::verify_password},
};

/// Session authentication backend used by `axum-login`.
#[derive(Clone)]
pub struct AuthBackend {
    user_service: Arc<UserService>,
}

impl AuthBackend {
    pub fn new(user_service: Arc<UserService>) -> Self {
        Self { user_service }
    }
}

impl AuthUser for User {
    type Id = i64;

    fn id(&self) -> Self::Id {
        self.id
    }

    fn session_auth_hash(&self) -> &[u8] {
        self.password_hash.as_bytes()
    }
}

impl AuthnBackend for AuthBackend {
    type User = User;
    type Credentials = LoginInput;
    type Error = AppError;

    async fn authenticate(
        &self,
        credentials: Self::Credentials,
    ) -> Result<Option<Self::User>, Self::Error> {
        let user = match self
            .user_service
            .find_by_username(&credentials.username)
            .await
        {
            Ok(user) => user,
            Err(AppError::NotFound) => return Ok(None),
            Err(error) => return Err(error),
        };

        if !verify_password(&credentials.password, &user.password_hash) {
            return Ok(None);
        }

        Ok(Some(user))
    }

    async fn get_user(&self, user_id: &i64) -> Result<Option<Self::User>, Self::Error> {
        self.user_service.find_by_id(*user_id).await
    }
}
