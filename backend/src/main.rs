use pitops::config::AppConfig;
use pitops::api::create_router;

use anyhow::Result;
use tokio::net::TcpListener;
use tracing::info;

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
        ).init();

    let config = AppConfig::from_env()?;

    let app = create_router();

    let address = format!(
        "{}:{}",
        config.host,
        config.port
    );

    let listener = TcpListener::bind(&address).await?;

    info!("PitOps API running at http://{}", address);

    axum::serve(listener, app).await?;

    Ok(());
}
