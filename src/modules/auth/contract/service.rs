use crate::{
    modules::{
        auth::input::{LoginInput, RegisterInput},
        user::{entity::User, result::LoginResult},
    },
    shared::contract::service::AsyncResult,
    util::http::error::AppError,
};

pub trait AuthServiceContract {
    /// Register a new user with the provided account details.
    fn register(&self, input: RegisterInput) -> impl AsyncResult<Result<User, AppError>>;
    /// Verify credentials and issue access and refresh tokens.
    fn login(&self, input: LoginInput) -> impl AsyncResult<Result<LoginResult, AppError>>;
}
