use std::{collections::HashMap, sync::Arc};

use sqlx::MySqlPool;

use crate::{
    modules::user::{
        contract::service::UserServiceContract, entity::User, input::CreateInput,
        repository::UserRepository,
    },
    outbox,
    shared::contract::repository::RepositoryContract,
    util::http::error::AppError,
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
        let taken = self.user_repository.is_taken(&input.email).await?;

        if taken {
            let mut errors = HashMap::new();
            errors.insert("email".to_string(), "Email is already taken".to_string());

            return Err(AppError::BadRequest(
                "Validation failed".into(),
                Some(errors),
            ));
        }

        let email = input.email.clone();
        let user = self
            .user_repository
            .create(input.name, input.email, input.password)
            .await?;

        if let Err(error) =
            crate::queues::send_email::dispatch_email_retry(&self.db, email.clone(), 3).await
        {
            tracing::error!(?error, "failed to enqueue welcome email; storing in outbox");
            if let Err(outbox_error) = outbox::enqueue(&self.db, &email).await {
                tracing::error!(?outbox_error, "failed to store welcome email in outbox");
            }
        }

        Ok(user)
    }

    async fn find_by_email(&self, email: &str) -> Result<User, AppError> {
        self.user_repository.find_by_email(email).await
    }
}
