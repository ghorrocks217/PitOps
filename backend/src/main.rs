use anyhow::Result;
use tokio::net::TcpListener;
use tracing::info;

mod api;
mod config;

use config::AppConfig;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logging
    tracing_subscriber::fmt::init();

    // Load configuration
    let config = AppConfig::from_env()?;

    let address = format!("{}:{}", config.host, config.port);

    // Build application router
    let app = api::create_router();

    // Start server
    let listener = TcpListener::bind(&address).await?;

    info!("PitOps API listening on http://{}", address);

    axum::serve(listener, app).await?;

    Ok(())
}
