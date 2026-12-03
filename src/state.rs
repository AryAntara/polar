use std::sync::Arc;

use sqlx::MySqlPool;

use crate::{config::env::Config, modules::user::service::UserService};

#[derive(Clone)]
pub struct AppState {
    pub db: MySqlPool,
    pub config: Config,
    pub users: Arc<UserService>,
}

impl AppState {
    pub fn new(db: MySqlPool, config: Config, users: Arc<UserService>) -> Self {
        Self { db, config, users }
    }
}
