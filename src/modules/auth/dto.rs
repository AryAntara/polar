use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::modules::user::entity::User;

#[derive(Deserialize, Validate, Debug)]
pub struct RegisterRequest {
    #[validate(length(min = 2, max = 32))]
    pub username: String,

    #[validate(length(min = 1))]
    pub name: String,

    #[validate(email)]
    pub email: String,

    #[validate(length(min = 8))]
    pub password: String,

    #[validate(must_match(other = "password"))]
    pub confirm_password: String,
}

#[derive(Deserialize, Validate, Debug)]
pub struct LoginRequest {
    #[validate(length(min = 2, max = 32))]
    pub username: String,
    #[validate(length(min = 8))]
    pub password: String,
}

/// Public user fields returned by the auth endpoints.
#[derive(Serialize)]
pub struct UserResponse {
    pub username: String,
    pub name: String,
    pub email: String,
}

impl From<User> for UserResponse {
    fn from(user: User) -> Self {
        Self {
            username: user.username,
            name: user.name,
            email: user.email,
        }
    }
}
