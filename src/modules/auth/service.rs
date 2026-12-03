use std::sync::Arc;

use crate::{
    modules::{
        auth::{contract::service::AuthServiceContract, input::RegisterInput},
        user::{contract::service::UserServiceContract, entity::User, service::UserService},
    },
    shared::contract::service::ServiceContract,
    state::AppState,
    util::http::error::AppError,
};

pub struct AuthService {
    user_service: Arc<UserService>,
}

impl AuthServiceContract for AuthService {
    async fn register(&self, input: RegisterInput) -> Result<User, AppError> {
        self.user_service.create(input.into()).await
    }
}

impl ServiceContract for AuthService {
    type Deps = ();

    fn boot(state: AppState, _: ()) -> Self {
        Self {
            user_service: Arc::new(UserService::new(state.db)),
        }
    }
}
