use crate::modules::{
    auth::dto::{LoginRequest, RegisterRequest},
    user::input::CreateInput,
};

pub struct RegisterInput {
    pub name: String,
    pub email: String,
    pub password: String,
    pub confirm_password: String,
}

impl From<RegisterRequest> for RegisterInput {
    fn from(payload: RegisterRequest) -> Self {
        Self {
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
            name: input.name,
            email: input.email,
            password: input.password,
        }
    }
}

pub struct LoginInput {
    pub email: String,
    pub password: String,
}

impl From<LoginRequest> for LoginInput {
    fn from(payload: LoginRequest) -> Self {
        Self {
            email: payload.email,
            password: payload.password,
        }
    }
}
