use axum::{extract::State, Json};

use crate::{
    models::{AppError, HealthResponse, ServiceHealth},
    AppState,
};

const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Handler for GET /health endpoint
pub async fn health_handler(
    State(state): State<AppState>,
) -> Result<Json<HealthResponse>, AppError> {
    // Check Python agent health
    let agent_status = state
        .agent_client
        .health_check()
        .await
        .unwrap_or_else(|_| "unhealthy".to_string());

    let response = HealthResponse {
        status: if agent_status == "healthy" {
            "healthy".to_string()
        } else {
            "degraded".to_string()
        },
        version: VERSION.to_string(),
        services: ServiceHealth {
            gateway: "healthy".to_string(),
            python_agent: agent_status,
        },
    };

    Ok(Json(response))
}
