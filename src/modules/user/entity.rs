use serde::Serialize;
use sqlx::FromRow;

use crate::modules::auth::dto::RegisterResponse;

#[derive(FromRow)]
pub struct User {
    pub username: String,
    pub name: String,
    pub email: String,
    pub password_hash: String,
}

impl From<User> for RegisterResponse {
    fn from(u: User) -> Self {
        Self {
            username: u.username,
            email: u.email,
            name: u.name,
        }
    }
}
