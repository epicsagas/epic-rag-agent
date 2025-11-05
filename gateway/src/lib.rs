// Library exports for testing
pub mod auth;
pub mod client;
pub mod db;
pub mod middleware;
pub mod models;
pub mod routes;
pub mod websocket;

use sqlx::PgPool;
use std::sync::Arc;
pub use client::AgentClient;
pub use models::{AppConfig, AppError, AskRequest, AskResponse};

// Re-export AppState for use in routes and middleware
#[derive(Clone)]
pub struct AppState {
    pub config: Arc<AppConfig>,
    pub agent_client: AgentClient,
    pub db_pool: PgPool,
}

impl AppState {
    /// Alias for db_pool to support both naming conventions
    pub fn db(&self) -> &PgPool {
        &self.db_pool
    }
}
