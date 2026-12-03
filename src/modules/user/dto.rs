use serde::Serialize;

use crate::modules::user::entity::User;

/// Public user data safe to return from HTTP handlers.
#[derive(Debug, Clone, Serialize)]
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
