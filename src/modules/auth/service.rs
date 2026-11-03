use sqlx::{MySql, Pool};

use crate::{
    http::error::AppError,
    modules::{
        auth::{input::RegisterInput, queries},
        user::{self, entity::User},
    },
};

pub async fn register_user(db: &Pool<MySql>, user: RegisterInput) -> Result<User, AppError> {
    return user::service::register(db, user.username, user.name, user.email, user.password).await;
}
