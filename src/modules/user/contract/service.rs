use crate::{
    modules::user::{entity::User, input::CreateInput},
    shared::contract::service::AsyncResult,
    util::http::error::AppError,
};

pub trait UserServiceContract {
    /// Create a user after checking whether the username or email is taken.
    fn create(&self, input: CreateInput) -> impl AsyncResult<Result<User, AppError>>;
    /// Find a user by username or return an error if none exists.
    fn find_by_username(&self, username: &str) -> impl AsyncResult<Result<User, AppError>>;
}
