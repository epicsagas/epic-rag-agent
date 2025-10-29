// Library exports for testing
pub mod auth;
pub mod client;
pub mod middleware;
pub mod models;
pub mod routes;

use std::sync::Arc;
pub use client::AgentClient;
pub use models::{AppConfig, AppError, AskRequest, AskResponse};

// Re-export AppState for use in routes and middleware
#[derive(Clone)]
pub struct AppState {
    pub config: Arc<AppConfig>,
    pub agent_client: AgentClient,
}
