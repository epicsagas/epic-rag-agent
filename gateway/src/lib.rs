// Library exports for testing
pub mod auth;
pub mod cache;
pub mod client;
pub mod db;
pub mod grpc;
pub mod middleware;
pub mod models;
pub mod routes;
pub mod services;
pub mod telemetry;
pub mod websocket;

use sqlx::PgPool;
use std::sync::Arc;
pub use cache::RedisClient;
pub use client::AgentClient;
pub use models::{AppConfig, AppError, AskRequest, AskResponse};

// Re-export AppState for use in routes and middleware
#[derive(Clone)]
pub struct AppState {
    pub config: Arc<AppConfig>,
    pub agent_client: AgentClient,
    pub db_pool: PgPool,
    pub redis_client: Option<RedisClient>,
}

impl AppState {
    /// Alias for db_pool to support both naming conventions
    pub fn db(&self) -> &PgPool {
        &self.db_pool
    }
}
