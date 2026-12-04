use sqlx::FromRow;

use macros::Table;

#[derive(FromRow, Table, Debug, Clone)]
#[table(name = "users")]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub password_hash: String,
    pub role: String,
}
