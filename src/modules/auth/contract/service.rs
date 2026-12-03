use crate::{
    modules::{auth::input::RegisterInput, user::entity::User},
    shared::contract::service::AsyncResult,
    util::http::error::AppError,
};

pub trait AuthServiceContract {
    /// Register a new user with the provided account details.
    fn register(&self, input: RegisterInput) -> impl AsyncResult<Result<User, AppError>>;
}
