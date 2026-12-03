//! Queue setup: register every job handler here.
use crate::{
    queues::send_email::SendEmail,
    util::queue::{
        broker::{Pool, Queue},
        registry::Registry,
    },
};

pub fn boot(db: sqlx::Pool<sqlx::MySql>) -> Pool {
    let mut registry = Registry::new();

    // Add one `register::<T>()` line per job type.
    registry.register::<SendEmail>();

    Queue::pool(db, registry)
}
