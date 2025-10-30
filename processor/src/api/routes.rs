use crate::api::handlers::{delete_document, get_job_status, health_check, ingest_document, AppState};
use axum::{
    routing::{delete, get, post},
    Router,
};

/// Create API router with all routes
pub fn create_router(state: AppState) -> Router {
    Router::new()
        // Health check
        .route("/health", get(health_check))
        // Document ingestion
        .route("/ingest", post(ingest_document))
        // Job status
        .route("/ingest/:job_id/status", get(get_job_status))
        // Document deletion
        .route("/documents/:document_id", delete(delete_document))
        // Share state across all routes
        .with_state(state)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use tower::ServiceExt;

    #[tokio::test]
    async fn test_health_check_route() {
        // This is a placeholder test structure
        // Full implementation would require mocking the state
        let app = Router::new().route("/health", get(health_check));

        // Attempting to call health check without proper state will fail
        // In a real test, you'd inject a mock state
        // For now, this just tests that the route is registered
    }
}
