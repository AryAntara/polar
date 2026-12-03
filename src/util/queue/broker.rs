use std::time::Duration;

use chrono::{Duration as ChronoDuration, Utc};
use sqlx::{FromRow, MySqlPool};
use uuid::Uuid;

use crate::util::queue::registry::{Queueable, Registry};

const POLL_INTERVAL: Duration = Duration::from_secs(1);
const RETRY_DELAY_SECS: i64 = 5;

pub struct Queue;

impl Queue {
    pub fn client(db: MySqlPool) -> Client {
        Client { db }
    }

    pub fn pool(db: MySqlPool, registry: Registry) -> Pool {
        Pool { db, registry }
    }
}

#[derive(Clone)]
pub struct Client {
    db: MySqlPool,
}

impl Client {
    pub async fn dispatch<T: Queueable>(&self, job: T) -> Result<Uuid, Box<dyn std::error::Error>> {
        let id = Uuid::new_v4();
        let payload = serde_json::to_string(&job)?;

        sqlx::query("INSERT INTO jobs (id, name, payload) VALUES (?, ?, ?)")
            .bind(id.to_string())
            .bind(T::NAME)
            .bind(payload)
            .execute(&self.db)
            .await?;

        Ok(id)
    }
}

#[derive(FromRow)]
struct PendingJob {
    id: String,
    name: String,
    payload: String,
    attempts: u32,
    max_attempts: u32,
}

pub struct Pool {
    db: MySqlPool,
    registry: Registry,
}

impl Pool {
    /// Poll the `jobs` table and run at most one job per tick.
    pub async fn work(self) {
        let mut ticker = tokio::time::interval(POLL_INTERVAL);

        loop {
            ticker.tick().await;

            if let Err(error) = self.run_once().await {
                tracing::error!(?error, "queue worker failed");
            }
        }
    }

    async fn run_once(&self) -> Result<(), sqlx::Error> {
        let job = sqlx::query_as::<_, PendingJob>(
            "SELECT id, name, payload, attempts, max_attempts
             FROM jobs
             WHERE status = 'pending' AND available_at <= NOW(3)
             ORDER BY available_at
             LIMIT 1",
        )
        .fetch_optional(&self.db)
        .await?;

        let Some(job) = job else {
            return Ok(());
        };

        // Claim atomically so two workers cannot run the same job.
        let claimed = sqlx::query(
            "UPDATE jobs
             SET status = 'running', attempts = attempts + 1, reserved_at = NOW(3)
             WHERE id = ? AND status = 'pending'",
        )
        .bind(&job.id)
        .execute(&self.db)
        .await?;

        if claimed.rows_affected() == 0 {
            return Ok(());
        }

        let failure = match self.registry.run(&job.name, &job.payload) {
            Ok(()) => None,
            Err(error) => Some(error.to_string()),
        };

        match failure {
            None => {
                sqlx::query("UPDATE jobs SET status = 'done', finished_at = NOW(3) WHERE id = ?")
                    .bind(&job.id)
                    .execute(&self.db)
                    .await?;
            }
            Some(message) => self.retry_or_fail(&job, &message).await?,
        }

        Ok(())
    }

    async fn retry_or_fail(&self, job: &PendingJob, error: &str) -> Result<(), sqlx::Error> {
        let attempts = job.attempts + 1;

        if attempts >= job.max_attempts {
            sqlx::query(
                "UPDATE jobs
                 SET status = 'failed', last_error = ?, finished_at = NOW(3)
                 WHERE id = ?",
            )
            .bind(error)
            .bind(&job.id)
            .execute(&self.db)
            .await?;

            return Ok(());
        }

        let available_at = Utc::now().naive_utc() + ChronoDuration::seconds(RETRY_DELAY_SECS);

        sqlx::query(
            "UPDATE jobs
             SET status = 'pending', last_error = ?, available_at = ?, reserved_at = NULL
             WHERE id = ?",
        )
        .bind(error)
        .bind(available_at)
        .bind(&job.id)
        .execute(&self.db)
        .await?;

        Ok(())
    }
}
