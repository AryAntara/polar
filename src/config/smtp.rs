use std::env;

#[derive(Clone, Debug)]
pub struct SmtpConfig {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    pub from: String,
}

impl SmtpConfig {
    /// Load SMTP settings from the environment. Returns `None` when `SMTP_HOST`
    /// is unset, so development can run without a mail server.
    pub fn from_env() -> Option<Self> {
        let host = env::var("SMTP_HOST")
            .ok()
            .filter(|value| !value.is_empty())?;
        let port = env::var("SMTP_PORT")
            .ok()
            .and_then(|value| value.parse().ok())
            .unwrap_or(587);
        let username = env::var("SMTP_USERNAME").unwrap_or_default();
        let password = env::var("SMTP_PASSWORD").unwrap_or_default();
        let from = env::var("SMTP_FROM").unwrap_or_else(|_| "noreply@localhost".to_string());

        Some(Self {
            host,
            port,
            username,
            password,
            from,
        })
    }
}
