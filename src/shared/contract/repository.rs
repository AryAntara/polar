use sqlx::MySqlPool;

pub trait RepositoryContract {
    /// Create a repository using the shared database pool.
    fn boot(db: MySqlPool) -> Self;
}
