use serde::{Deserialize, Serialize};
use validator::Validate;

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

#[derive(Serialize)]
pub struct RegisterResponse {
    pub username: String,
    pub name: String,
    pub email: String,
}
