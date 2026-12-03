//! Queue setup: dispatch jobs and start Apalis workers.
use apalis::prelude::*;
use apalis_mysql::MySqlStorage;
use sqlx::MySqlPool;

use crate::queues::send_email::{SendEmail, handle_send_email};

/// Push a welcome email job using the standard Apalis MySQL storage.
pub async fn dispatch_email(db: &MySqlPool, to: String) -> Result<(), BoxDynError> {
    let mut storage = MySqlStorage::<SendEmail>::new(db);
    storage.push(SendEmail { to }).await?;
    Ok(())
}

/// Start one worker per job type. Add new workers here when adding job types.
pub fn spawn(db: MySqlPool) {
    tokio::spawn(async move {
        let storage = MySqlStorage::<SendEmail>::new(&db)
            .poll_with_interval(std::time::Duration::from_secs(1));
        let worker_name = uuid::Uuid::new_v4().to_string();
        let worker = WorkerBuilder::new(worker_name)
            .backend(storage)
            .build(handle_send_email);

        if let Err(error) = worker.run().await {
            tracing::error!(?error, "send_email worker stopped");
        }
    });
}
