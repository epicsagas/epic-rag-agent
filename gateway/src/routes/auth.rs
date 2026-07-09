use axum::{extract::State, http::StatusCode, response::IntoResponse, Json};
use chrono::{Duration, Utc};
use serde_json::json;
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::{
    auth::{create_token, hash_password, verify_password, Claims},
    db::{user_models::*, user_queries::*},
    models::AppError,
    AppState,
};

// ============================================================================
// REGISTRATION
// ============================================================================

/// Register a new user
/// POST /api/v1/auth/register
pub async fn register(
    State(state): State<AppState>,
    Json(payload): Json<CreateUserRequest>,
) -> Result<impl IntoResponse, AppError> {
    // Validate input
    if payload.username.len() < 3 {
        return Err(AppError::ValidationError(
            "Username must be at least 3 characters".to_string(),
        ));
    }

    if !payload.email.contains('@') {
        return Err(AppError::ValidationError(
            "Invalid email address".to_string(),
        ));
    }

    // Hash password
    let password_hash = hash_password(&payload.password)?;

    // Create user
    let user = create_user(
        &state.db_pool,
        &payload.username,
        &payload.email,
        &password_hash,
        payload.full_name.as_deref(),
    )
    .await?;

    // Create email verification token
    let token = generate_secure_token();
    let token_hash = hash_token(&token);
    let expires_at = Utc::now() + Duration::hours(24);

    create_email_verification_token(&state.db_pool, user.id, &token_hash, expires_at).await?;

    // TODO: Send verification email
    // For now, we'll return the token in the response (remove in production)
    tracing::info!("Verification token for {}: {}", user.username, token);

    // Create initial profile
    upsert_user_profile(
        &state.db_pool,
        user.id,
        None,
        None,
        Some("UTC"),
        Some("en"),
        None,
    )
    .await?;

    // Audit log
    create_audit_log(
        &state.db_pool,
        Some(user.id),
        "user.register",
        Some("users"),
        Some(user.id),
        None,
        None,
        Some(json!({
            "username": user.username,
            "email": user.email,
        })),
    )
    .await?;

    Ok((
        StatusCode::CREATED,
        Json(json!({
            "message": "User registered successfully. Please check your email to verify your account.",
            "user": UserPublic::from(user),
            "verification_token": token, // TODO: Remove in production
        })),
    ))
}

// ============================================================================
// LOGIN
// ============================================================================

/// Login user
/// POST /api/v1/auth/login
pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> Result<impl IntoResponse, AppError> {
    // Get user by username
    let user = get_user_by_username(&state.db_pool, &payload.username).await?;

    // Check if account is locked
    if is_account_locked(&state.db_pool, user.id).await? {
        return Err(AppError::AuthError(
            "Account is temporarily locked due to multiple failed login attempts".to_string(),
        ));
    }

    // Check if account is active
    if !user.is_active {
        return Err(AppError::AuthError("Account is deactivated".to_string()));
    }

    // Verify password
    let is_valid = verify_password(&payload.password, &user.password_hash)?;

    if !is_valid {
        // Increment failed login attempts
        let attempts = increment_failed_login(&state.db_pool, user.id).await?;

        return Err(AppError::AuthError(format!(
            "Invalid credentials. {} attempts remaining before account lock.",
            5 - attempts.min(5)
        )));
    }

    // Update last login
    update_last_login(&state.db_pool, user.id).await?;

    // Get user roles
    let roles = get_user_roles(&state.db_pool, user.id).await?;
    let role_names: Vec<String> = roles.iter().map(|r| r.name.clone()).collect();

    // Create access token (1 hour)
    let access_claims = Claims::new(
        user.id.to_string(),
        role_names.join(","),
        1, // 1 hour
    );
    let access_token = create_token(&access_claims, &state.config.jwt_secret)?;

    // Create refresh token (7 days)
    let refresh_token_str = generate_secure_token();
    let refresh_token_hash = hash_token(&refresh_token_str);
    let expires_at = Utc::now() + Duration::days(7);

    create_refresh_token(
        &state.db_pool,
        user.id,
        &refresh_token_hash,
        expires_at,
        None,                          // TODO: Extract device info from request
        Some("127.0.0.1".to_string()), // TODO: Extract actual IP from request
    )
    .await?;

    // Audit log
    create_audit_log(
        &state.db_pool,
        Some(user.id),
        "user.login",
        Some("users"),
        Some(user.id),
        None,
        None,
        None,
    )
    .await?;

    Ok(Json(LoginResponse {
        access_token,
        refresh_token: refresh_token_str,
        token_type: "Bearer".to_string(),
        expires_in: 3600, // 1 hour in seconds
        user: UserPublic::from(user),
    }))
}

// ============================================================================
// LOGOUT
// ============================================================================

/// Logout user (revoke refresh token)
/// POST /api/v1/auth/logout
pub async fn logout(
    State(state): State<AppState>,
    claims: Claims,
    Json(payload): Json<RefreshTokenRequest>,
) -> Result<impl IntoResponse, AppError> {
    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::AuthError("Invalid user ID in token".to_string()))?;

    let token_hash = hash_token(&payload.refresh_token);
    revoke_refresh_token(&state.db_pool, &token_hash, None).await?;

    // Audit log
    create_audit_log(
        &state.db_pool,
        Some(user_id),
        "user.logout",
        Some("users"),
        Some(user_id),
        None,
        None,
        None,
    )
    .await?;

    Ok(Json(json!({
        "message": "Logged out successfully"
    })))
}

/// Logout from all devices
/// POST /api/v1/auth/logout-all
pub async fn logout_all(
    State(state): State<AppState>,
    claims: Claims,
) -> Result<impl IntoResponse, AppError> {
    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::AuthError("Invalid user ID in token".to_string()))?;

    revoke_all_user_tokens(&state.db_pool, user_id).await?;

    // Audit log
    create_audit_log(
        &state.db_pool,
        Some(user_id),
        "user.logout_all",
        Some("users"),
        Some(user_id),
        None,
        None,
        None,
    )
    .await?;

    Ok(Json(json!({
        "message": "Logged out from all devices successfully"
    })))
}

// ============================================================================
// TOKEN REFRESH
// ============================================================================

/// Refresh access token using refresh token
/// POST /api/v1/auth/refresh
pub async fn refresh_token(
    State(state): State<AppState>,
    Json(payload): Json<RefreshTokenRequest>,
) -> Result<impl IntoResponse, AppError> {
    let token_hash = hash_token(&payload.refresh_token);

    // Get and validate refresh token
    let old_token = get_refresh_token(&state.db_pool, &token_hash).await?;

    // Get user
    let user = get_user_by_id(&state.db_pool, old_token.user_id).await?;

    if !user.is_active {
        return Err(AppError::AuthError("Account is deactivated".to_string()));
    }

    // Get user roles
    let roles = get_user_roles(&state.db_pool, user.id).await?;
    let role_names: Vec<String> = roles.iter().map(|r| r.name.clone()).collect();

    // Create new access token (1 hour)
    let access_claims = Claims::new(user.id.to_string(), role_names.join(","), 1);
    let access_token = create_token(&access_claims, &state.config.jwt_secret)?;

    // Create new refresh token (7 days) - token rotation
    let new_refresh_token_str = generate_secure_token();
    let new_refresh_token_hash = hash_token(&new_refresh_token_str);
    let expires_at = Utc::now() + Duration::days(7);

    let new_token = create_refresh_token(
        &state.db_pool,
        user.id,
        &new_refresh_token_hash,
        expires_at,
        old_token.device_info.as_deref(),
        old_token.ip_address,
    )
    .await?;

    // Revoke old token
    revoke_refresh_token(&state.db_pool, &token_hash, Some(new_token.id)).await?;

    Ok(Json(RefreshTokenResponse {
        access_token,
        refresh_token: new_refresh_token_str,
        token_type: "Bearer".to_string(),
        expires_in: 3600,
    }))
}

// ============================================================================
// EMAIL VERIFICATION
// ============================================================================

/// Verify email with token
/// POST /api/v1/auth/verify-email
pub async fn verify_email(
    State(state): State<AppState>,
    Json(payload): Json<VerifyEmailRequest>,
) -> Result<impl IntoResponse, AppError> {
    let token_hash = hash_token(&payload.token);

    let user_id = use_email_verification_token(&state.db_pool, &token_hash).await?;

    // Audit log
    create_audit_log(
        &state.db_pool,
        Some(user_id),
        "user.verify_email",
        Some("users"),
        Some(user_id),
        None,
        None,
        None,
    )
    .await?;

    Ok(Json(json!({
        "message": "Email verified successfully"
    })))
}

/// Resend verification email
/// POST /api/v1/auth/resend-verification
pub async fn resend_verification(
    State(state): State<AppState>,
    claims: Claims,
) -> Result<impl IntoResponse, AppError> {
    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::AuthError("Invalid user ID in token".to_string()))?;

    let user = get_user_by_id(&state.db_pool, user_id).await?;

    if user.is_verified {
        return Err(AppError::ValidationError(
            "Email already verified".to_string(),
        ));
    }

    // Generate new verification token
    let token = generate_secure_token();
    let token_hash = hash_token(&token);
    let expires_at = Utc::now() + Duration::hours(24);

    create_email_verification_token(&state.db_pool, user.id, &token_hash, expires_at).await?;

    // TODO: Send verification email
    tracing::info!("New verification token for {}: {}", user.username, token);

    Ok(Json(json!({
        "message": "Verification email sent",
        "verification_token": token, // TODO: Remove in production
    })))
}

// ============================================================================
// PASSWORD RESET
// ============================================================================

/// Request password reset
/// POST /api/v1/auth/request-password-reset
pub async fn request_password_reset(
    State(state): State<AppState>,
    Json(payload): Json<RequestPasswordResetRequest>,
) -> Result<impl IntoResponse, AppError> {
    // Get user by email (but don't reveal if user exists for security)
    match get_user_by_email(&state.db_pool, &payload.email).await {
        Ok(user) => {
            // Generate reset token
            let token = generate_secure_token();
            let token_hash = hash_token(&token);
            let expires_at = Utc::now() + Duration::hours(1);

            create_password_reset_token(
                &state.db_pool,
                user.id,
                &token_hash,
                expires_at,
                None, // TODO: Extract IP from request
            )
            .await?;

            // TODO: Send password reset email
            tracing::info!("Password reset token for {}: {}", user.username, token);

            // Audit log
            create_audit_log(
                &state.db_pool,
                Some(user.id),
                "user.request_password_reset",
                Some("users"),
                Some(user.id),
                None,
                None,
                None,
            )
            .await?;
        }
        Err(_) => {
            // Don't reveal that user doesn't exist
            tracing::info!(
                "Password reset requested for non-existent email: {}",
                payload.email
            );
        }
    }

    // Always return success to prevent email enumeration
    Ok(Json(json!({
        "message": "If the email exists, a password reset link has been sent"
    })))
}

/// Reset password with token
/// POST /api/v1/auth/reset-password
pub async fn reset_password(
    State(state): State<AppState>,
    Json(payload): Json<ResetPasswordRequest>,
) -> Result<impl IntoResponse, AppError> {
    let token_hash = hash_token(&payload.token);

    // Hash new password
    let password_hash = hash_password(&payload.new_password)?;

    // Use token and update password
    let user_id = use_password_reset_token(&state.db_pool, &token_hash, &password_hash).await?;

    // Audit log
    create_audit_log(
        &state.db_pool,
        Some(user_id),
        "user.reset_password",
        Some("users"),
        Some(user_id),
        None,
        None,
        None,
    )
    .await?;

    Ok(Json(json!({
        "message": "Password reset successfully. Please login with your new password."
    })))
}

// ============================================================================
// CHANGE PASSWORD
// ============================================================================

/// Change password (authenticated user)
/// POST /api/v1/auth/change-password
pub async fn change_password(
    State(state): State<AppState>,
    claims: Claims,
    Json(payload): Json<ChangePasswordRequest>,
) -> Result<impl IntoResponse, AppError> {
    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::AuthError("Invalid user ID in token".to_string()))?;

    let user = get_user_by_id(&state.db_pool, user_id).await?;

    // Verify current password
    let is_valid = verify_password(&payload.current_password, &user.password_hash)?;
    if !is_valid {
        return Err(AppError::AuthError(
            "Current password is incorrect".to_string(),
        ));
    }

    // Hash new password
    let new_password_hash = hash_password(&payload.new_password)?;

    // Update password
    update_user_password(&state.db_pool, user_id, &new_password_hash).await?;

    // Revoke all existing refresh tokens for security
    revoke_all_user_tokens(&state.db_pool, user_id).await?;

    // Audit log
    create_audit_log(
        &state.db_pool,
        Some(user_id),
        "user.change_password",
        Some("users"),
        Some(user_id),
        None,
        None,
        None,
    )
    .await?;

    Ok(Json(json!({
        "message": "Password changed successfully. Please login again."
    })))
}

// ============================================================================
// UTILITY FUNCTIONS
// ============================================================================

/// Generate a secure random token
fn generate_secure_token() -> String {
    use rand::Rng;
    const CHARSET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    const TOKEN_LEN: usize = 32;

    let mut rng = rand::thread_rng();

    (0..TOKEN_LEN)
        .map(|_| {
            let idx = rng.gen_range(0..CHARSET.len());
            CHARSET[idx] as char
        })
        .collect()
}

/// Hash a token using SHA-256
fn hash_token(token: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(token.as_bytes());
    format!("{:x}", hasher.finalize())
}

// ============================================================================
// USER INFO
// ============================================================================

/// Get current user info
/// GET /api/v1/auth/me
pub async fn get_current_user(
    State(state): State<AppState>,
    claims: Claims,
) -> Result<impl IntoResponse, AppError> {
    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::AuthError("Invalid user ID in token".to_string()))?;

    let user = get_user_by_id(&state.db_pool, user_id).await?;
    let roles = get_user_roles(&state.db_pool, user_id).await?;
    let role_names: Vec<String> = roles.iter().map(|r| r.name.clone()).collect();

    Ok(Json(UserWithRoles {
        user: UserPublic::from(user),
        roles: role_names,
    }))
}

/// Delete account (self)
/// DELETE /api/v1/auth/me
pub async fn delete_account(
    State(state): State<AppState>,
    claims: Claims,
    Json(payload): Json<LoginRequest>, // Require password confirmation
) -> Result<impl IntoResponse, AppError> {
    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::AuthError("Invalid user ID in token".to_string()))?;

    let user = get_user_by_id(&state.db_pool, user_id).await?;

    // Verify password
    let is_valid = verify_password(&payload.password, &user.password_hash)?;
    if !is_valid {
        return Err(AppError::AuthError("Password is incorrect".to_string()));
    }

    // Deactivate account (soft delete)
    deactivate_user(&state.db_pool, user_id).await?;

    // Revoke all tokens
    revoke_all_user_tokens(&state.db_pool, user_id).await?;

    // Audit log
    create_audit_log(
        &state.db_pool,
        Some(user_id),
        "user.delete_account",
        Some("users"),
        Some(user_id),
        None,
        None,
        None,
    )
    .await?;

    Ok(Json(json!({
        "message": "Account deleted successfully"
    })))
}
