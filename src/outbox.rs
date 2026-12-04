use std::time::Duration;

use sqlx::{MySqlPool, Row};
use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;

use crate::queues;

/// Enqueue an email into the outbox so it can be retried later.
pub async fn enqueue(db: &MySqlPool, email: &str) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO email_outbox (email, status) VALUES (?, 'pending')")
        .bind(email)
        .execute(db)
        .await?;
    Ok(())
}

pub struct OutboxHandle {
    shutdown: CancellationToken,
    handle: JoinHandle<()>,
}

impl OutboxHandle {
    pub async fn shutdown(self) {
        self.shutdown.cancel();
        if let Err(error) = self.handle.await {
            tracing::error!(?error, "email outbox task panicked");
        }
    }
}

/// Start a background task that retries pending welcome emails.
pub fn spawn(db: MySqlPool) -> OutboxHandle {
    let shutdown = CancellationToken::new();
    let token = shutdown.clone();

    let handle = tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(30));
        interval.tick().await; // skip the immediate tick

        loop {
            tokio::select! {
                _ = token.cancelled() => break,
                _ = interval.tick() => reconcile(&db).await,
            }
        }
    });

    OutboxHandle { shutdown, handle }
}

async fn reconcile(db: &MySqlPool) {
    let rows = match sqlx::query(
        "SELECT id, email FROM email_outbox WHERE status = 'pending' AND attempts < 5",
    )
    .fetch_all(db)
    .await
    {
        Ok(rows) => rows,
        Err(error) => {
            tracing::error!(?error, "failed to load email outbox");
            return;
        }
    };

    for row in rows {
        let id: i64 = row.get("id");
        let email: String = row.get("email");

        match queues::dispatch_email_retry(db, email.clone(), 1).await {
            Ok(()) => {
                if let Err(error) = sqlx::query(
                    "UPDATE email_outbox SET status = 'sent', updated_at = NOW() WHERE id = ?",
                )
                .bind(id)
                .execute(db)
                .await
                {
                    tracing::error!(?error, "failed to mark email outbox row as sent");
                }
            }
            Err(error) => {
                if let Err(update_error) = sqlx::query(
                    "UPDATE email_outbox SET attempts = attempts + 1, last_error = ?, \
                     status = IF(attempts + 1 >= 5, 'failed', 'pending'), updated_at = NOW() \
                     WHERE id = ?",
                )
                .bind(error.to_string())
                .bind(id)
                .execute(db)
                .await
                {
                    tracing::error!(?update_error, "failed to update email outbox row");
                }
            }
        }
    }
}
