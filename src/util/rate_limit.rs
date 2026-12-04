use std::{
    collections::HashMap,
    sync::Arc,
    time::{Duration, Instant},
};

use tokio::sync::Mutex;

/// Simple in-memory sliding-window rate limiter.
///
/// It is intentionally small and process-local; replace it with a shared
/// store (Redis) when running more than one instance.
#[derive(Clone)]
pub struct RateLimiter {
    max: usize,
    window: Duration,
    buckets: Arc<Mutex<HashMap<String, Vec<Instant>>>>,
}

impl RateLimiter {
    pub fn new(max: usize, window: Duration) -> Self {
        Self {
            max,
            window,
            buckets: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Return `true` when the key is allowed to proceed.
    pub async fn check(&self, key: &str) -> bool {
        let mut buckets = self.buckets.lock().await;
        let now = Instant::now();
        let entry = buckets.entry(key.to_string()).or_default();
        entry.retain(|instant| now.duration_since(*instant) < self.window);

        if entry.len() >= self.max {
            return false;
        }

        entry.push(now);
        true
    }
}
