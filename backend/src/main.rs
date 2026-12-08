use anyhow::Result;
use sqlx::postgres::PgPoolOptions;
use tokio::net::TcpListener;
use tracing::info;
use tracing_subscriber::EnvFilter;

use pitops::{api::create_router, config::AppConfig};

#[tokio::main]
async fn main() -> Result<()> {
    // Load environment variables
    dotenvy::dotenv().ok();

    // Initialize logging
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));

    tracing_subscriber::fmt().with_env_filter(filter).init();

    // Load application configuration
    let config = AppConfig::from_env()?;

    // Connect to PostgreSQL
    info!("Connecting to PostgreSQL...");

    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&config.database_url)
        .await?;

    info!("Connected to PostgreSQL.");

    // Run database migrations
    info!("Running database migrations...");

    sqlx::migrate!("./migrations").run(&pool).await?;

    info!("Database migrations completed.");

    // Build application router
    let app = create_router(pool);

    // Start HTTP server
    let address = format!("{}:{}", config.host, config.port);

    let listener = TcpListener::bind(&address).await?;

    info!("PitOps API listening on http://{}", address);

    axum::serve(listener, app).await?;

    Ok(())
}
