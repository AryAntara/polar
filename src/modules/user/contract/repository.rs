use crate::{modules::user::entity::User, util::http::error::AppError};
use sqlx::Error;

use crate::shared::contract::service::AsyncResult;

/// Abstraction over `UserRepository` so services and tests can depend on a
/// trait instead of the concrete SQL implementation.
pub trait UserRepositoryContract {
    /// Return `true` when the username or email is already taken.
    fn is_taken(&self, username: &str, email: &str) -> impl AsyncResult<Result<bool, Error>>;

    /// Find a user by username, or return an error when none exists.
    fn find_by_username(&self, username: &str) -> impl AsyncResult<Result<User, AppError>>;

    /// Find a user by id.
    fn find_by_id(&self, id: i64) -> impl AsyncResult<Result<Option<User>, Error>>;

    /// Insert a new user and return the persisted entity.
    fn create(
        &self,
        username: String,
        name: String,
        email: String,
        password: String,
    ) -> impl AsyncResult<Result<User, AppError>>;
}
