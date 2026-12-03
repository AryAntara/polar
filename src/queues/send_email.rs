use serde::{Deserialize, Serialize};

use crate::util::queue::{job::JobResult, registry::Queueable};

#[derive(Deserialize, Serialize)]
pub struct SendEmail {
    pub to: String,
}

impl Queueable for SendEmail {
    const NAME: &'static str = "send_email";

    fn handle(self) -> JobResult {
        // shortcut: no email provider yet; replace with a real sender.
        tracing::info!(to = %self.to, "send_email job received (no-op)");
        Ok(())
    }
}
