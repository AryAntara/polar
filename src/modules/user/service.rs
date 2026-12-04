use std::{collections::HashMap, sync::Arc};

use sqlx::MySqlPool;

use crate::{
    modules::user::{
        contract::repository::UserRepositoryContract, contract::service::UserServiceContract,
        entity::User, input::CreateInput, repository::UserRepository,
    },
    outbox,
    shared::contract::repository::RepositoryContract,
    util::http::error::AppError,
};

pub struct UserService<R = UserRepository> {
    db: MySqlPool,
    user_repository: Arc<R>,
}

// Production constructor: builds the concrete repository from the pool.
impl UserService<UserRepository> {
    pub fn new(db: MySqlPool) -> Self {
        let user_repository = Arc::new(UserRepository::boot(db.clone()));

        Self {
            db,
            user_repository,
        }
    }
}

// Generic operations available for any repository implementing the contract.
impl<R> UserService<R>
where
    R: UserRepositoryContract + Send + Sync,
{
    pub fn with_repository(db: MySqlPool, repository: R) -> Self {
        Self {
            db,
            user_repository: Arc::new(repository),
        }
    }

    pub async fn find_by_id(&self, id: i64) -> Result<Option<User>, AppError> {
        Ok(self.user_repository.find_by_id(id).await?)
    }
}

impl<R> UserServiceContract for UserService<R>
where
    R: UserRepositoryContract + Send + Sync,
{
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
            crate::queues::send_email::dispatch_retry(&self.db, email.clone(), 3).await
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

// Manual Clone so the bound on R is not required.
impl<R> Clone for UserService<R> {
    fn clone(&self) -> Self {
        Self {
            db: self.db.clone(),
            user_repository: self.user_repository.clone(),
        }
    }
}
