use dotenvy::dotenv;
use std::{
    env,
    error::Error,
    fmt::{self, Display, Formatter, Result as FmtResult},
    str::FromStr,
};

#[derive(Clone)]
pub struct Config {
    pub db_url: String,
    pub host: String,
    pub port: i16,
    /// Session lifetime, refreshed on activity.
    pub session_ttl_secs: u64,
    /// Hard cap on session lifetime, even with activity.
    pub session_absolute_secs: u64,
    /// Set to true when the app is served over HTTPS.
    pub session_secure: bool,
    /// Origin allowed by CORS. Use "*" only in local development.
    pub cors_origin: String,
    /// Maximum request body size in bytes.
    pub request_body_limit: usize,
    /// Per-request timeout in seconds.
    pub request_timeout_secs: u64,
}

#[derive(Debug)]
pub enum ConfigError {
    Missing(&'static str),
    Invalid { key: &'static str, reason: String },
}

impl Error for ConfigError {}
impl Display for ConfigError {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::Missing(k) => write!(f, "{k} was not provided"),
            Self::Invalid { key, reason } => write!(f, "{key} is invalid: {reason}"),
        }
    }
}
impl Config {
    pub fn parse() -> Result<Self, ConfigError> {
        dotenv().ok();
        Ok(Self {
            db_url: require("DB_URL")?,
            host: optional("HOST", "localhost".to_string()),
            port: parse_or("PORT", 8000)?,
            session_ttl_secs: parse_or("SESSION_TTL_SECS", 60 * 60 * 24 * 14)?,
            session_absolute_secs: parse_or("SESSION_ABSOLUTE_SECS", 60 * 60 * 24 * 30)?,
            session_secure: parse_or("SESSION_SECURE", false)?,
            cors_origin: optional("CORS_ORIGIN", "http://localhost:5173".to_string()),
            request_body_limit: parse_or("REQUEST_BODY_LIMIT", 1_048_576)?,
            request_timeout_secs: parse_or("REQUEST_TIMEOUT_SECS", 30)?,
        })
    }
}

fn require(key: &'static str) -> Result<String, ConfigError> {
    env::var(key).map_err(|_| ConfigError::Missing(key))
}
fn optional(key: &'static str, default: String) -> String {
    env::var(key).unwrap_or(default)
}
fn parse_or<T>(key: &'static str, default: T) -> Result<T, ConfigError>
where
    T: FromStr,
    T::Err: fmt::Display,
{
    match env::var(key) {
        Ok(v) => v.parse().map_err(|e: T::Err| ConfigError::Invalid {
            key,
            reason: e.to_string(),
        }),
        Err(_) => Ok(default),
    }
}
