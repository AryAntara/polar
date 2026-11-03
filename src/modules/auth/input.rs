use crate::modules::auth::dto::RegisterRequest;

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
