use apalis::prelude::BoxDynError;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SendEmail {
    pub to: String,
}

pub async fn handle_send_email(job: SendEmail) -> Result<(), BoxDynError> {
    // shortcut: no email provider yet; replace with a real sender.
    tracing::info!(to = %job.to, "send_email job received (no-op)");
    Ok(())
}
