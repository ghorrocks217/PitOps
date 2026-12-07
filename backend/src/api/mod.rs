use axum::{
    routing::get,
    Router,
    Json,
};
use serde_json::json;

pub fn create_router() -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/", get(root))
}

async fn root() -> Json<serde_json::Value> {
    Json(json!({
        "name": "PitOps",
        "version": "0.1.0",
        "description": "Robotics Team Operations Platform"
    }))
}

async fn health() -> Json<serde_json::Value> {
    Json(json!({
        "status": "healthy"
    }))
}
