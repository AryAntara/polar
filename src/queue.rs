//! Queue setup: dispatch jobs and start Apalis workers.
use std::time::Duration;

use apalis::prelude::*;
use apalis_mysql::MySqlStorage;
use sqlx::MySqlPool;
use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;

use crate::queues::send_email::{SendEmail, handle_send_email};

/// Handle used to stop the worker gracefully on process shutdown.
pub struct QueueHandle {
    shutdown: CancellationToken,
    handle: JoinHandle<()>,
}

impl QueueHandle {
    pub async fn shutdown(self) {
        self.shutdown.cancel();
        if let Err(error) = self.handle.await {
            tracing::error!(?error, "queue worker task panicked");
        }
    }
}

/// Push a welcome email job using the standard Apalis MySQL storage.
pub async fn dispatch_email(db: &MySqlPool, to: String) -> Result<(), BoxDynError> {
    let mut storage = MySqlStorage::<SendEmail>::new(db);
    storage.push(SendEmail { to }).await?;
    Ok(())
}

/// Push a welcome email job, retrying transient failures.
pub async fn dispatch_email_retry(
    db: &MySqlPool,
    to: String,
    max_attempts: usize,
) -> Result<(), BoxDynError> {
    let mut last_error = None;

    for attempt in 1..=max_attempts {
        match dispatch_email(db, to.clone()).await {
            Ok(()) => return Ok(()),
            Err(error) => {
                last_error = Some(error);
                if attempt < max_attempts {
                    tokio::time::sleep(std::time::Duration::from_millis(100 * attempt as u64))
                        .await;
                }
            }
        }
    }

    Err(last_error.expect("max_attempts is at least 1"))
}

/// Start one worker per job type. Add new workers here when adding job types.
pub fn spawn(db: MySqlPool) -> QueueHandle {
    let shutdown = CancellationToken::new();
    let token = shutdown.clone();

    let handle = tokio::spawn(async move {
        let storage =
            MySqlStorage::<SendEmail>::new(&db).poll_with_interval(Duration::from_secs(1));
        let worker_name = uuid::Uuid::new_v4().to_string();
        let worker = WorkerBuilder::new(worker_name)
            .backend(storage)
            .build(handle_send_email);

        // `run_until` drains in-flight work before returning.
        let result = worker
            .run_until(async move {
                token.cancelled().await;
                Ok::<(), WorkerError>(())
            })
            .await;

        if let Err(error) = result {
            tracing::error!(?error, "send_email worker stopped");
        } else {
            tracing::info!("send_email worker stopped");
        }
    });

    QueueHandle { shutdown, handle }
}
