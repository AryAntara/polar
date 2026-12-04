use utoipa::OpenApi;

use crate::modules::auth::dto::{LoginRequest, RegisterRequest};
use crate::modules::user::dto::UserResponse;

#[derive(OpenApi)]
#[openapi(
    paths(
        crate::modules::auth::handlers::register::register,
        crate::modules::auth::handlers::login::login,
        crate::modules::auth::handlers::logout::logout,
        crate::modules::auth::handlers::me::me
    ),
    components(schemas(UserResponse, RegisterRequest, LoginRequest)),
    tags((name = "auth", description = "Session authentication"))
)]
pub struct ApiDoc;
