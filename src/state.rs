use std::sync::Arc;

use sqlx::MySqlPool;
use tokio::sync::broadcast;

use crate::{
    config::env::Config, modules::user::service::UserService, util::rate_limit::RateLimiter,
};

#[derive(Clone)]
pub struct AppState {
    pub db: MySqlPool,
    pub config: Config,
    pub users: Arc<UserService>,
    pub login_rate_limiter: Arc<RateLimiter>,
    pub register_rate_limiter: Arc<RateLimiter>,
    pub ws_broadcast: broadcast::Sender<String>,
}

impl AppState {
    pub fn new(
        db: MySqlPool,
        config: Config,
        users: Arc<UserService>,
        login_rate_limiter: Arc<RateLimiter>,
        register_rate_limiter: Arc<RateLimiter>,
        ws_broadcast: broadcast::Sender<String>,
    ) -> Self {
        Self {
            db,
            config,
            users,
            login_rate_limiter,
            register_rate_limiter,
            ws_broadcast,
        }
    }
}
