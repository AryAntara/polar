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
    pub jwt_secret: String,
    pub jwt_ttl: u64,
    pub jwt_refresh_ttl: u64,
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
            jwt_secret: require("JWT_SECRET")?,
            jwt_ttl: parse("JWT_ACCESS_TTL_SECS")?,
            jwt_refresh_ttl: parse("JWT_REFRESH_TTL_SECS")?,
        })
    }
}

fn require(key: &'static str) -> Result<String, ConfigError> {
    env::var(key).map_err(|_| ConfigError::Missing(key))
}
fn optional(key: &'static str, default: String) -> String {
    env::var(key).unwrap_or(default)
}
fn parse<T>(key: &'static str) -> Result<T, ConfigError>
where
    T: FromStr,
    T::Err: fmt::Display,
{
    require(key)?
        .parse()
        .map_err(|e: T::Err| ConfigError::Invalid {
            key,
            reason: e.to_string(),
        })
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
