use chrono::NaiveDateTime;
use macros::Table;
use sqlx::prelude::FromRow;

#[derive(FromRow, Table)]
#[table(name = "refresh_tokens")]
pub struct RefreshToken {
    pub id: i64,
    pub token_hash: String,
    pub user_id: i64,
    pub expires_at: NaiveDateTime,
    pub revoked_at: Option<NaiveDateTime>,
}
