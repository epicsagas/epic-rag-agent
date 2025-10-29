use axum::{extract::State, Json};

use crate::{models::MetricsResponse, AppState};

/// Handler for GET /metrics endpoint
/// Returns simple metrics (in production, use Prometheus)
pub async fn metrics_handler(State(_state): State<AppState>) -> Json<MetricsResponse> {
    // In production, collect real metrics using Prometheus
    // This is a simplified example
    Json(MetricsResponse {
        requests_total: 0,
        requests_success: 0,
        requests_failed: 0,
        avg_latency_ms: 0.0,
    })
}
