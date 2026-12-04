use crate::{
    modules::user::{
        contract::repository::UserRepositoryContract,
        entity::{User, UserField},
    },
    shared::{contract::repository::RepositoryContract, repository::Repository},
    util::http::error::AppError,
    util::password::hash_password,
};

use sqlx::{Error, MySqlPool};

pub struct UserRepository {
    db: MySqlPool,
    pub base: Repository<User>,
}

impl UserRepository {
    pub async fn is_taken(&self, email: &str) -> Result<bool, Error> {
        self.base
            .exists_with_keys(&[(UserField::Email, email)])
            .await
    }

    pub async fn find(&self, field: UserField, value: &str) -> Result<Option<User>, Error> {
        self.base.find_by::<&str>(field, value).await
    }

    pub async fn find_by_email(&self, email: &str) -> Result<User, AppError> {
        match self.find(UserField::Email, email).await? {
            Some(user) => Ok(user),
            None => Err(AppError::NotFound),
        }
    }

    pub async fn find_by_id(&self, id: i64) -> Result<Option<User>, Error> {
        self.base.find_by(UserField::Id, id).await
    }

    pub async fn create(
        &self,
        name: String,
        email: String,
        password: String,
    ) -> Result<User, AppError> {
        let db = &self.db;
        let password_hash = hash_password(&password)
            .map_err(|_| AppError::Internal("Failed to hash password".into()))?;
        let res = sqlx::query(
            "INSERT INTO users (name, email, password_hash, role) VALUES (?, ?, ?, 'user')",
        )
        .bind(&name)
        .bind(&email)
        .bind(&password_hash)
        .execute(db)
        .await
        .map_err(|error| {
            if let sqlx::Error::Database(db_error) = &error
                && db_error.is_unique_violation()
            {
                return AppError::Conflict("Email is already taken".to_string());
            }
            AppError::Sqlx(error)
        })?;

        Ok(User {
            id: res.last_insert_id() as i64,
            name,
            email,
            password_hash,
            role: "user".to_string(),
        })
    }
}
impl UserRepositoryContract for UserRepository {
    async fn is_taken(&self, email: &str) -> Result<bool, Error> {
        self.is_taken(email).await
    }

    async fn find_by_email(&self, email: &str) -> Result<User, AppError> {
        self.find_by_email(email).await
    }

    async fn find_by_id(&self, id: i64) -> Result<Option<User>, Error> {
        self.find_by_id(id).await
    }

    async fn create(
        &self,
        name: String,
        email: String,
        password: String,
    ) -> Result<User, AppError> {
        self.create(name, email, password).await
    }
}

impl RepositoryContract for UserRepository {
    fn boot(db: MySqlPool) -> Self {
        Self {
            db: db.clone(),
            base: Repository::<User>::boot(db),
        }
    }
}
