use axum::{
    extract::{Request, State},
    middleware::Next,
    response::Response,
};

use crate::models::AppError;
use crate::AppState;

use super::jwt::validate_token;

/// Middleware to validate JWT tokens
pub async fn auth_middleware(
    State(state): State<AppState>,
    mut req: Request,
    next: Next,
) -> Result<Response, AppError> {
    // Extract Authorization header
    let auth_header = req
        .headers()
        .get("Authorization")
        .and_then(|h| h.to_str().ok())
        .ok_or_else(|| AppError::AuthError("Missing Authorization header".to_string()))?;

    // Extract Bearer token
    let token = auth_header
        .strip_prefix("Bearer ")
        .ok_or_else(|| AppError::AuthError("Invalid Authorization header format".to_string()))?;

    // Validate token
    let claims = validate_token(token, &state.config.jwt_secret)?;

    // Store claims in request extensions for use in handlers
    req.extensions_mut().insert(claims);

    Ok(next.run(req).await)
}
