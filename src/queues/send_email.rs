use apalis::prelude::*;
use apalis_mysql::MySqlStorage;
use serde::{Deserialize, Serialize};
use sqlx::MySqlPool;
use std::time::Duration;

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
                    tokio::time::sleep(Duration::from_millis(100 * attempt as u64)).await;
                }
            }
        }
    }

    Err(last_error.expect("max_attempts is at least 1"))
}
