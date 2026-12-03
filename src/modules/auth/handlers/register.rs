use axum::extract::State;
use axum_login::AuthSession;

use crate::{
    modules::auth::{
        backend::AuthBackend,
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
    auth_session: AuthSession<AuthBackend>,
    ValidJson(payload): ValidJson<RegisterRequest>,
) -> HttpResult<UserResponse> {
    let auth_service = AuthService::boot(state, ());
    let user = auth_service.register(payload.into()).await?;

    auth_session.login(&user).await.map_err(|error| {
        tracing::error!(?error, "failed to create session after registration");
        crate::util::http::error::AppError::Internal("Failed to create session".to_string())
    })?;

    Ok(ApiResponse::created(
        UserResponse::from(user),
        "User registered successfully",
    ))
}
