use sqlx::{MySql, Pool};

use crate::{http::error::AppError, modules::user::entity::User, util::password::hash_password};

pub async fn create(
    db: &Pool<MySql>,
    username: String,
    name: String,
    email: String,
    password: String,
) -> Result<User, AppError> {
    let password_hash = hash_password(&password)
        .map_err(|_| AppError::Internal("Gagal memproses password".into()))?;

    let result =
        sqlx::query("INSERT INTO users (username, name, email, password_hash) VALUES (?, ?, ?, ?)")
            .bind(&username)
            .bind(&name)
            .bind(&email)
            .bind(&password_hash)
            .execute(db)
            .await?;

    let user = sqlx::query_as::<_, User>(
        "SELECT username, name, email, password_hash FROM users WHERE id = ?",
    )
    .bind(result.last_insert_id())
    .fetch_one(db)
    .await?;

    Ok(user)
}
