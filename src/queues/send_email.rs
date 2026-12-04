use std::time::Duration;

use apalis::prelude::*;
use apalis_mysql::MySqlStorage;
use serde::{Deserialize, Serialize};
use sqlx::MySqlPool;
use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SendEmail {
    pub to: String,
}

pub async fn handle_send_email(job: SendEmail) -> Result<(), BoxDynError> {
    // shortcut: no email provider yet; replace with a real sender.
    tracing::info!(to = %job.to, "send_email job received (no-op)");
    Ok(())
}

/// Push a welcome email job using the standard Apalis MySQL storage.
pub async fn dispatch(db: &MySqlPool, to: String) -> Result<(), BoxDynError> {
    let mut storage = MySqlStorage::<SendEmail>::new(db);
    storage.push(SendEmail { to }).await?;
    Ok(())
}

/// Push a welcome email job, retrying transient failures.
pub async fn dispatch_retry(
    db: &MySqlPool,
    to: String,
    max_attempts: usize,
) -> Result<(), BoxDynError> {
    let mut last_error = None;

    for attempt in 1..=max_attempts {
        match dispatch(db, to.clone()).await {
            Ok(()) => return Ok(()),
            Err(error) => {
                last_error = Some(error);
                if attempt < max_attempts {
                    tokio::time::sleep(Duration::from_millis(100 * attempt as u64)).await;
                }
            }
        }
    }

    Err(last_error.expect("max_attempts is at least 1"))
}

/// Start the worker for this job type. Called from `queues::spawn`.
pub fn spawn_worker(db: MySqlPool, shutdown: CancellationToken) -> JoinHandle<()> {
    tokio::spawn(async move {
        let storage =
            MySqlStorage::<SendEmail>::new(&db).poll_with_interval(Duration::from_secs(1));
        let worker_name = uuid::Uuid::new_v4().to_string();
        let worker = WorkerBuilder::new(worker_name)
            .backend(storage)
            .build(handle_send_email);

        let result = worker
            .run_until(async move {
                shutdown.cancelled().await;
                Ok::<(), WorkerError>(())
            })
            .await;

        if let Err(error) = result {
            tracing::error!(?error, "send_email worker stopped");
        } else {
            tracing::info!("send_email worker stopped");
        }
    })
}
