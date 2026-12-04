//! Background jobs: one module per job type, plus the worker registry.
pub mod send_email;

use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;

/// Handle used to stop all workers gracefully on process shutdown.
pub struct QueueHandle {
    shutdown: CancellationToken,
    handles: Vec<JoinHandle<()>>,
}

impl QueueHandle {
    pub async fn shutdown(self) {
        self.shutdown.cancel();
        for handle in self.handles {
            if let Err(error) = handle.await {
                tracing::error!(?error, "queue worker task panicked");
            }
        }
    }
}

/// Start one worker per job type. Add a line here when adding a job.
pub fn spawn(db: sqlx::MySqlPool) -> QueueHandle {
    let shutdown = CancellationToken::new();
    let handles = vec![send_email::spawn_worker(db, shutdown.clone())];

    QueueHandle { shutdown, handles }
}
