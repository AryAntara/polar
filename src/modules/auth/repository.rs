use crate::{
    modules::auth::entity::RefreshToken, shared::contract::repository::RepositoryContract,
};
use chrono::{Duration, Utc};
use sqlx::{Error, MySqlPool};

pub struct AuthRepository {
    db: MySqlPool,
}

impl AuthRepository {
    pub async fn create_refresh_token(
        &self,
        user_id: i64,
        token_hash: String,
        ttl_secs: u64,
    ) -> Result<RefreshToken, Error> {
        let db = &self.db;
        let expires_at = (Utc::now() + Duration::seconds(ttl_secs as i64)).naive_utc();
        let res = sqlx::query(
            "INSERT INTO refresh_tokens (user_id, token_hash, expires_at) VALUES (?, ?, ?)",
        )
        .bind(user_id)
        .bind(&token_hash)
        .bind(expires_at)
        .execute(db)
        .await?;

        let res = RefreshToken {
            id: res.last_insert_id() as i64,
            user_id,
            token_hash,
            revoked_at: None,
            expires_at,
        };

        Ok(res)
    }
}
impl RepositoryContract for AuthRepository {
    fn boot(db: MySqlPool) -> Self {
        Self { db }
    }
}
