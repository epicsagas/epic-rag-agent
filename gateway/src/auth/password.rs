use crate::models::AppError;
use bcrypt::{hash, verify, DEFAULT_COST};

/// Hash a password using bcrypt
///
/// # Arguments
/// * `password` - Plain text password to hash
///
/// # Returns
/// * `Result<String, AppError>` - Hashed password or error
///
/// # Example
/// ```
/// let hashed = hash_password("my_secure_password")?;
/// ```
pub fn hash_password(password: &str) -> Result<String, AppError> {
    // Validate password strength before hashing
    validate_password_strength(password)?;

    hash(password, DEFAULT_COST)
        .map_err(|e| AppError::AuthError(format!("Failed to hash password: {}", e)))
}

/// Verify a password against a hash
///
/// # Arguments
/// * `password` - Plain text password to verify
/// * `hash` - BCrypt hash to verify against
///
/// # Returns
/// * `Result<bool, AppError>` - True if password matches, false otherwise
///
/// # Example
/// ```
/// let is_valid = verify_password("my_secure_password", &stored_hash)?;
/// ```
pub fn verify_password(password: &str, hash: &str) -> Result<bool, AppError> {
    verify(password, hash)
        .map_err(|e| AppError::AuthError(format!("Failed to verify password: {}", e)))
}

/// Validate password strength
///
/// Requirements:
/// - Minimum 8 characters
/// - Maximum 128 characters
/// - At least one uppercase letter
/// - At least one lowercase letter
/// - At least one digit
/// - At least one special character
///
/// # Arguments
/// * `password` - Password to validate
///
/// # Returns
/// * `Result<(), AppError>` - Ok if valid, error with description if invalid
pub fn validate_password_strength(password: &str) -> Result<(), AppError> {
    if password.len() < 8 {
        return Err(AppError::ValidationError(
            "Password must be at least 8 characters long".to_string(),
        ));
    }

    if password.len() > 128 {
        return Err(AppError::ValidationError(
            "Password must not exceed 128 characters".to_string(),
        ));
    }

    let has_uppercase = password.chars().any(|c| c.is_uppercase());
    let has_lowercase = password.chars().any(|c| c.is_lowercase());
    let has_digit = password.chars().any(|c| c.is_numeric());
    let has_special = password.chars().any(|c| !c.is_alphanumeric());

    if !has_uppercase {
        return Err(AppError::ValidationError(
            "Password must contain at least one uppercase letter".to_string(),
        ));
    }

    if !has_lowercase {
        return Err(AppError::ValidationError(
            "Password must contain at least one lowercase letter".to_string(),
        ));
    }

    if !has_digit {
        return Err(AppError::ValidationError(
            "Password must contain at least one digit".to_string(),
        ));
    }

    if !has_special {
        return Err(AppError::ValidationError(
            "Password must contain at least one special character".to_string(),
        ));
    }

    Ok(())
}

/// Check if a password has been pwned (appears in data breaches)
/// This is a placeholder for future integration with haveibeenpwned API
///
/// # Arguments
/// * `_password` - Password to check
///
/// # Returns
/// * `Result<bool, AppError>` - True if password is pwned, false otherwise
#[allow(dead_code)]
pub async fn is_password_pwned(_password: &str) -> Result<bool, AppError> {
    // TODO: Implement haveibeenpwned API integration
    // For now, always return false (not pwned)
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hash_and_verify_password() {
        let password = "SecurePass123!";
        let hashed = hash_password(password).unwrap();

        // Verify correct password
        assert!(verify_password(password, &hashed).unwrap());

        // Verify incorrect password
        assert!(!verify_password("WrongPass123!", &hashed).unwrap());
    }

    #[test]
    fn test_hash_produces_different_results() {
        let password = "SecurePass123!";
        let hash1 = hash_password(password).unwrap();
        let hash2 = hash_password(password).unwrap();

        // Same password should produce different hashes (salt)
        assert_ne!(hash1, hash2);

        // But both should verify correctly
        assert!(verify_password(password, &hash1).unwrap());
        assert!(verify_password(password, &hash2).unwrap());
    }

    #[test]
    fn test_password_validation_min_length() {
        let result = validate_password_strength("Short1!");
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("at least 8 characters"));
    }

    #[test]
    fn test_password_validation_max_length() {
        let long_password = "A".repeat(129) + "a1!";
        let result = validate_password_strength(&long_password);
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("must not exceed 128 characters"));
    }

    #[test]
    fn test_password_validation_missing_uppercase() {
        let result = validate_password_strength("lowercase123!");
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("uppercase letter"));
    }

    #[test]
    fn test_password_validation_missing_lowercase() {
        let result = validate_password_strength("UPPERCASE123!");
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("lowercase letter"));
    }

    #[test]
    fn test_password_validation_missing_digit() {
        let result = validate_password_strength("NoDigitsHere!");
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("digit"));
    }

    #[test]
    fn test_password_validation_missing_special() {
        let result = validate_password_strength("NoSpecial123");
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("special character"));
    }

    #[test]
    fn test_password_validation_valid() {
        let result = validate_password_strength("ValidPass123!");
        assert!(result.is_ok());
    }

    #[test]
    fn test_password_validation_complex() {
        let valid_passwords = vec![
            "Abcdef12!",
            "P@ssw0rd",
            "MySecure#Pass123",
            "C0mplex&Secure!",
        ];

        for password in valid_passwords {
            assert!(
                validate_password_strength(password).is_ok(),
                "Password '{}' should be valid",
                password
            );
        }
    }

    #[tokio::test]
    async fn test_is_password_pwned_placeholder() {
        // This test will need to be updated when API integration is implemented
        let result = is_password_pwned("password123").await;
        assert!(result.is_ok());
        assert!(!result.unwrap());
    }
}
