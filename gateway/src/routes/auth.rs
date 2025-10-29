use axum::{extract::State, Json};

use crate::{
    auth::{create_token, Claims},
    models::{AppError, AuthRequest, TokenResponse},
    AppState,
};

/// Handler for POST /auth/login endpoint
/// Simple authentication (in production, verify against database)
pub async fn login_handler(
    State(state): State<AppState>,
    Json(request): Json<AuthRequest>,
) -> Result<Json<TokenResponse>, AppError> {
    // In production, verify credentials against database
    // This is a simplified example
    if request.username.is_empty() || request.password.is_empty() {
        return Err(AppError::AuthError(
            "Invalid credentials".to_string(),
        ));
    }

    // Create JWT claims
    let claims = Claims::new(
        request.username,
        "user".to_string(),
        state.config.jwt_expiration_hours,
    );

    // Generate token
    let token = create_token(&claims, &state.config.jwt_secret)?;

    Ok(Json(TokenResponse {
        token,
        expires_in: state.config.jwt_expiration_hours * 3600,
    }))
}
