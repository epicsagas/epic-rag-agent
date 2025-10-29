use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};

use crate::models::AppError;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: String,  // Subject (user ID)
    pub exp: i64,     // Expiration time
    pub iat: i64,     // Issued at
    pub role: String, // User role
}

impl Claims {
    pub fn new(user_id: String, role: String, expiration_hours: i64) -> Self {
        let now = Utc::now();
        let exp = now + Duration::hours(expiration_hours);

        Self {
            sub: user_id,
            exp: exp.timestamp(),
            iat: now.timestamp(),
            role,
        }
    }
}

/// Create a JWT token
pub fn create_token(claims: &Claims, secret: &str) -> Result<String, AppError> {
    encode(
        &Header::default(),
        claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|e| AppError::AuthError(format!("Failed to create token: {}", e)))
}

/// Validate and decode a JWT token
pub fn validate_token(token: &str, secret: &str) -> Result<Claims, AppError> {
    let validation = Validation::default();

    decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &validation,
    )
    .map(|data| data.claims)
    .map_err(|e| AppError::AuthError(format!("Invalid token: {}", e)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_and_validate_token() {
        let secret = "test-secret";
        let claims = Claims::new("user123".to_string(), "user".to_string(), 24);

        let token = create_token(&claims, secret).unwrap();
        let validated = validate_token(&token, secret).unwrap();

        assert_eq!(validated.sub, "user123");
        assert_eq!(validated.role, "user");
    }

    #[test]
    fn test_invalid_token() {
        let secret = "test-secret";
        let result = validate_token("invalid-token", secret);
        assert!(result.is_err());
    }

    #[test]
    fn test_wrong_secret() {
        let secret = "test-secret";
        let claims = Claims::new("user123".to_string(), "user".to_string(), 24);
        let token = create_token(&claims, secret).unwrap();

        let result = validate_token(&token, "wrong-secret");
        assert!(result.is_err());
    }
}
