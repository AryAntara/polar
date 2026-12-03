use std::sync::Arc;

use crate::{
    config::env::Config,
    modules::{
        auth::{
            contract::service::AuthServiceContract,
            input::{LoginInput, RegisterInput},
            repository::AuthRepository,
        },
        user::{
            contract::service::UserServiceContract, entity::User, result::LoginResult,
            service::UserService,
        },
    },
    shared::contract::{repository::RepositoryContract, service::ServiceContract},
    state::AppState,
    util::{
        http::error::AppError,
        jwt::{create_access_token, generate_refresh_token},
        password::verify_password,
    },
};

pub struct AuthService {
    config: Config,
    user_service: Arc<UserService>,
    auth_repository: Arc<AuthRepository>,
}

impl AuthServiceContract for AuthService {
    async fn register(&self, input: RegisterInput) -> Result<User, AppError> {
        self.user_service.create(input.into()).await
    }

    async fn login(&self, input: LoginInput) -> Result<LoginResult, AppError> {
        let user = match self.user_service.find_by_username(&input.username).await {
            Ok(user) => user,
            Err(AppError::NotFound) => return Err(AppError::invalid_cred()),
            Err(error) => return Err(error),
        };

        if !verify_password(&input.password, &user.password_hash) {
            return Err(AppError::invalid_cred());
        }

        let token = create_access_token(
            &user.id.to_string(),
            &self.config.jwt_secret,
            self.config.jwt_ttl,
        )
        .map_err(|error| {
            tracing::error!("failed to create access token: {error}");
            AppError::Internal("Failed to create access token".to_string())
        })?;

        let (refresh_token, token_hash) = generate_refresh_token();
        self.auth_repository
            .create_refresh_token(user.id, token_hash, self.config.jwt_refresh_ttl)
            .await?;

        Ok(LoginResult {
            user,
            token,
            refresh_token,
            expires_in: self.config.jwt_ttl,
        })
    }
}

impl ServiceContract for AuthService {
    type Deps = ();

    fn boot(state: AppState, _: ()) -> Self {
        let user_service = Arc::new(UserService::boot(state.clone(), ()));
        let auth_repository = Arc::new(AuthRepository::boot(state.db.clone()));

        Self {
            config: state.config,
            user_service,
            auth_repository,
        }
    }
}
