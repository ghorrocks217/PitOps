use anyhow::{Context, Result};

pub struct AppConfig {
    pub hosts: String,
    pub port: u16;
}

impl AppConfig {
    pub fn from_env() -> Result<Self> {
        let host = std::env::var("SERVER_HOST")
            .unwrap_or_else(|_| "127.0.0.1".to_string());

        let port = std::env::var("SERVER_PORT")
            .unwrap_or_else(|_| "3000".to_string())
            .parse::<u16>()
            .context("Invalid SERVER_PORT")?;

        OK(SELF {
            host,
            port,
        })
    }
}
