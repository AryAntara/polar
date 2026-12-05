use apalis::prelude::*;
use apalis_mysql::MySqlStorage;
use lettre::{
    AsyncTransport, Message, message::header::ContentType, transport::smtp::AsyncSmtpTransport,
};
use serde::{Deserialize, Serialize};
use sqlx::MySqlPool;
use std::time::Duration;

use crate::config::smtp::SmtpConfig;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SendEmail {
    pub to: String,
}

pub async fn handle_send_email(job: SendEmail) -> Result<(), BoxDynError> {
    let Some(config) = SmtpConfig::from_env() else {
        // No SMTP configured: keep the job a no-op in development.
        tracing::warn!(to = %job.to, "SMTP not configured; skipping send_email");
        return Ok(());
    };

    let email = Message::builder()
        .from(config.from.parse().map_err(BoxDynError::from)?)
        .to(job.to.parse().map_err(BoxDynError::from)?)
        .subject("Welcome")
        .header(ContentType::TEXT_PLAIN)
        .body("Welcome to polar.".to_string())
        .map_err(BoxDynError::from)?;

    let transport = if config.username.is_empty() {
        AsyncSmtpTransport::<lettre::Tokio1Executor>::builder_dangerous(&config.host)
            .port(config.port)
            .build()
    } else {
        AsyncSmtpTransport::<lettre::Tokio1Executor>::starttls_relay(&config.host)
            .map_err(BoxDynError::from)?
            .credentials(lettre::transport::smtp::authentication::Credentials::new(
                config.username.clone(),
                config.password.clone(),
            ))
            .port(config.port)
            .build()
    };

    transport.send(email).await.map_err(BoxDynError::from)?;

    tracing::info!(to = %job.to, "welcome email sent");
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
pub fn spawn_worker(
    db: MySqlPool,
    shutdown: tokio_util::sync::CancellationToken,
) -> tokio::task::JoinHandle<()> {
    use std::time::Duration;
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
