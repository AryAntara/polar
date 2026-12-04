//! Integration test proving `UserService` can be wired with any repository
//! implementing `UserRepositoryContract`.
use polar::modules::user::{
    contract::repository::UserRepositoryContract, entity::User, service::UserService,
};
use sqlx::MySqlPool;

struct MockUserRepository;

impl UserRepositoryContract for MockUserRepository {
    async fn is_taken(&self, _email: &str) -> Result<bool, sqlx::Error> {
        Ok(false)
    }

    async fn find_by_email(
        &self,
        _email: &str,
    ) -> Result<User, polar::util::http::error::AppError> {
        Err(polar::util::http::error::AppError::NotFound)
    }

    async fn find_by_id(&self, _id: i64) -> Result<Option<User>, sqlx::Error> {
        Ok(None)
    }

    async fn create(
        &self,
        _name: String,
        _email: String,
        _password: String,
    ) -> Result<User, polar::util::http::error::AppError> {
        Err(polar::util::http::error::AppError::Internal(
            "not implemented".into(),
        ))
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn service_works_with_a_mock_repository(pool: MySqlPool) {
    let service = UserService::with_repository(pool, MockUserRepository);

    let found = service
        .find_by_id(42)
        .await
        .expect("find_by_id should succeed");
    assert!(found.is_none());
}
