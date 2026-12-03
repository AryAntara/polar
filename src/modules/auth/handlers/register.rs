use axum::extract::State;

use crate::{
    modules::auth::{
        contract::service::AuthServiceContract,
        dto::{RegisterRequest, UserResponse},
        service::AuthService,
    },
    shared::contract::service::ServiceContract,
    state::AppState,
    util::http::{HttpResult, extractor::ValidJson, res::ApiResponse},
};

pub async fn register(
    State(state): State<AppState>,
    ValidJson(payload): ValidJson<RegisterRequest>,
) -> HttpResult<UserResponse> {
    let auth_service = AuthService::boot(state, ());
    let user = auth_service.register(payload.into()).await?;

    Ok(ApiResponse::created(
        UserResponse::from(user),
        "User registered successfully",
    ))
}
