use macros::Table;
use sqlx::FromRow;

#[derive(FromRow, Table, Debug, Clone)]
#[table(name = "users")]
pub struct User {
    pub id: i64,
    pub username: String,
    pub name: String,
    pub email: String,
    pub password_hash: String,
}
