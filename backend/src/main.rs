use anyhow::{Context, Result};

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub host: String,
    pub port: u16,
}

impl AppConfig {
    pub fn from_env() -> Result<Self> {
        let host = std::env::var("SERVER_HOST").unwrap_or_else(|_| "127.0.0.1".to_string());

        let port = std::env::var("SERVER_PORT")
            .unwrap_or_else(|_| "3000".to_string())
            .parse::<u16>()
            .context("SERVER_PORT must be a valid port number")?;

        if host.trim().is_empty() {
            anyhow::bail!("SERVER_HOST cannot be empty");
        }

        if port == 0 {
            anyhow::bail!("SERVER_PORT must be between 1 and 65535");
        }

        Ok(Self { host, port })
    }
}


use anyhow::Result;
use sqlx::postgres::PgPoolOptions;
use tokio::net::TcpListener;
use tracing::info;
use tracing_subscriber::EnvFilter;

use pitops::{api::create_router, config::AppConfig};

use pitops::api::create_router;
use pitops::config::AppConfig;

#[tokio::main]
async fn main() -> Result<()> {
    // Load environment variables
    dotenvy::dotenv().ok();
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
        )
        .init();

    // Load application configuration
    let config = AppConfig::from_env()?;

    let address = format!("{}:{}", config.host, config.port);

    let listener = TcpListener::bind(&address).await?;

    info!("PitOps API listening on http://{}", address);

    let app = create_router();

    axum::serve(listener, app).await?;

    Ok(())
}
