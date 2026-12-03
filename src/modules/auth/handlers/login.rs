use axum::extract::State;
use axum_extra::extract::CookieJar;

use crate::{
    modules::auth::{
        contract::service::AuthServiceContract,
        dto::{LoginRequest, LoginResponse, LoginTokenType, UserResponse},
        service::AuthService,
    },
    shared::contract::service::ServiceContract,
    state::AppState,
    util::http::{WithCookieResult, cookie::set_cookie, extractor::ValidJson, res::ApiResponse},
};

const REFRESH_COOKIE_PATH: &str = "/api/v1/auth";

#[axum::debug_handler]
pub async fn login(
    State(state): State<AppState>,
    jar: CookieJar,
    ValidJson(request): ValidJson<LoginRequest>,
) -> WithCookieResult<LoginResponse> {
    let auth_service = AuthService::boot(state.clone(), ());
    let res = auth_service.login(request.into()).await?;

    let jar = jar.add(set_cookie(
        "REFRESH_TOKEN".to_string(),
        res.refresh_token,
        state.config.jwt_refresh_ttl,
        true,
        REFRESH_COOKIE_PATH,
    ));

    Ok(ApiResponse::<LoginResponse>::success_with_cookie(
        jar,
        LoginResponse {
            access_token: res.token,
            token_type: LoginTokenType::Bearer,
            user: UserResponse::from(res.user),
            expires_in: res.expires_in,
        },
        "Logged in successfully".to_string(),
    ))
}
