use axum::{extract::State, Extension, Json};
use tracing::{info, warn};

use crate::{
    auth::Claims,
    models::{AppError, AskRequest, AskResponse},
    AppState,
};

/// Handler for POST /ask endpoint
/// Requires JWT authentication
pub async fn ask_handler(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Json(request): Json<AskRequest>,
) -> Result<Json<AskResponse>, AppError> {
    info!(
        "Received ask request from user: {} (role: {})",
        claims.sub, claims.role
    );

    // Validate request
    if let Err(e) = request.validate() {
        warn!("Invalid request: {}", e);
        return Err(AppError::ValidationError(e));
    }

    // Forward to Python agent
    let response = state.agent_client.ask(&request).await?;

    info!("Successfully processed ask request");

    Ok(Json(response))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_request_validation() {
        let valid = AskRequest {
            query: "What is RAG?".to_string(),
            use_hybrid_search: true,
            top_k: Some(10),
            temperature: Some(0.7),
        };
        assert!(valid.validate().is_ok());

        let invalid = AskRequest {
            query: "".to_string(),
            use_hybrid_search: true,
            top_k: None,
            temperature: None,
        };
        assert!(invalid.validate().is_err());
    }
}
