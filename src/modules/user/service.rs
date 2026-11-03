use std::collections::HashMap;

use sqlx::{MySql, Pool};

use crate::{
    http::error::AppError,
    modules::user::{entity::User, queries},
    shared,
};

pub async fn register(
    db: &Pool<MySql>,
    username: String,
    name: String,
    email: String,
    password: String,
) -> Result<User, AppError> {
    let taken =
        shared::queries::find_taken(db, "users", &[("email", &email), ("username", &username)])
            .await?;

    if !taken.is_empty() {
        let errors: HashMap<String, String> = taken
            .into_iter()
            .map(|f| (f.to_string(), format!("{} sudah dipakai", f)))
            .collect();

        return Err(AppError::BadRequest(
            "Validation failed".into(),
            Some(errors),
        ));
    }

    return queries::create(db, username, name, email, password).await;
}
