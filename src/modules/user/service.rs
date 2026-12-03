use std::{collections::HashMap, sync::Arc};

use sqlx::MySqlPool;

use crate::{
    modules::user::{
        contract::service::UserServiceContract, entity::User, input::CreateInput,
        repository::UserRepository,
    },
    queues::send_email::SendEmail,
    shared::contract::{repository::RepositoryContract, service::ServiceContract},
    state::AppState,
    util::{http::error::AppError, queue::broker::Queue},
};

#[derive(Clone)]
pub struct UserService {
    db: MySqlPool,
    user_repository: Arc<UserRepository>,
}

impl UserService {
    pub fn new(db: MySqlPool) -> Self {
        let user_repository = Arc::new(UserRepository::boot(db.clone()));

        Self {
            db,
            user_repository,
        }
    }

    pub async fn find_by_id(&self, id: i64) -> Result<Option<User>, AppError> {
        Ok(self.user_repository.find_by_id(id).await?)
    }
}

impl UserServiceContract for UserService {
    async fn create(&self, input: CreateInput) -> Result<User, AppError> {
        let taken = self
            .user_repository
            .is_taken(&input.username, &input.email)
            .await?;

        if taken {
            let mut errors = HashMap::new();
            errors.insert(
                "email".to_string(),
                "Username or email is already taken".to_string(),
            );

            return Err(AppError::BadRequest(
                "Validation failed".into(),
                Some(errors),
            ));
        }

        let email = input.email.clone();
        let user = self
            .user_repository
            .create(input.username, input.name, input.email, input.password)
            .await?;

        let queue = Queue::client(self.db.clone());
        if let Err(error) = queue.dispatch(SendEmail { to: email }).await {
            tracing::error!(?error, "failed to enqueue welcome email");
        }

        Ok(user)
    }

    async fn find_by_username(&self, username: &str) -> Result<User, AppError> {
        self.user_repository.find_by_username(username).await
    }
}

impl ServiceContract for UserService {
    type Deps = ();

    fn boot(state: AppState, _: ()) -> Self {
        Self::new(state.db)
    }
}
