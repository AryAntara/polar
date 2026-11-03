use dotenvy::dotenv;
use std::env;

pub struct Config {
    pub db_url: String,
    pub host: String,
    pub port: i16,
}

impl Config {
    pub fn parse() -> Self {
        dotenv().ok();

        let db_url = env::var("DB_URL").expect("DB_URL was not set");
        let host = env::var("HOST").expect("HOST was not set");
        let port = env::var("PORT")
            .expect("PORT was not set")
            .parse::<i16>()
            .expect("PORT is not a number");

        return Self { db_url, host, port };
    }
}
