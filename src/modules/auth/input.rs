use crate::modules::{
    auth::dto::{LoginRequest, RegisterRequest},
    user::input::CreateInput,
};

pub struct RegisterInput {
    pub username: String,
    pub name: String,
    pub email: String,
    pub password: String,
    pub confirm_password: String,
}

impl From<RegisterRequest> for RegisterInput {
    fn from(payload: RegisterRequest) -> Self {
        Self {
            username: payload.username,
            name: payload.name,
            email: payload.email,
            password: payload.password,
            confirm_password: payload.confirm_password,
        }
    }
}

impl From<RegisterInput> for CreateInput {
    fn from(input: RegisterInput) -> Self {
        Self {
            username: input.username,
            name: input.name,
            email: input.email,
            password: input.password,
        }
    }
}

pub struct LoginInput {
    pub username: String,
    pub password: String,
}

impl From<LoginRequest> for LoginInput {
    fn from(payload: LoginRequest) -> Self {
        Self {
            username: payload.username,
            password: payload.password,
        }
    }
}
