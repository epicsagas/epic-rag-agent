use super::user_models::*;
use crate::models::AppError;
use chrono::{DateTime, Duration, Utc};
use sqlx::{PgPool, Postgres};
use uuid::Uuid;

// ============================================================================
// USER QUERIES
// ============================================================================

/// Create a new user
pub async fn create_user(
    pool: &PgPool,
    username: &str,
    email: &str,
    password_hash: &str,
    full_name: Option<&str>,
) -> Result<User, AppError> {
    let user = sqlx::query_as::<_, User>(
        r#"
        INSERT INTO users (username, email, password_hash, full_name, is_active, is_verified)
        VALUES ($1, $2, $3, $4, true, false)
        RETURNING *
        "#,
    )
    .bind(username)
    .bind(email)
    .bind(password_hash)
    .bind(full_name)
    .fetch_one(pool)
    .await
    .map_err(|e| {
        if e.to_string().contains("duplicate key") {
            AppError::Conflict("Username or email already exists".to_string())
        } else {
            AppError::DatabaseError(e.to_string())
        }
    })?;

    // Assign default 'user' role
    assign_role_by_name(pool, user.id, "user").await?;

    Ok(user)
}

/// Get user by ID
pub async fn get_user_by_id(pool: &PgPool, user_id: Uuid) -> Result<User, AppError> {
    sqlx::query_as::<_, User>("SELECT * FROM users WHERE id = $1")
        .bind(user_id)
        .fetch_optional(pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?
        .ok_or_else(|| AppError::NotFound("User not found".to_string()))
}

/// Get user by username
pub async fn get_user_by_username(pool: &PgPool, username: &str) -> Result<User, AppError> {
    sqlx::query_as::<_, User>("SELECT * FROM users WHERE username = $1")
        .bind(username)
        .fetch_optional(pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?
        .ok_or_else(|| AppError::NotFound("User not found".to_string()))
}

/// Get user by email
pub async fn get_user_by_email(pool: &PgPool, email: &str) -> Result<User, AppError> {
    sqlx::query_as::<_, User>("SELECT * FROM users WHERE email = $1")
        .bind(email)
        .fetch_optional(pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?
        .ok_or_else(|| AppError::NotFound("User not found".to_string()))
}

/// Update user last login
pub async fn update_last_login(pool: &PgPool, user_id: Uuid) -> Result<(), AppError> {
    sqlx::query("UPDATE users SET last_login_at = NOW(), failed_login_attempts = 0 WHERE id = $1")
        .bind(user_id)
        .execute(pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    Ok(())
}

/// Increment failed login attempts
pub async fn increment_failed_login(pool: &PgPool, user_id: Uuid) -> Result<i32, AppError> {
    let result = sqlx::query_scalar::<_, i32>(
        "UPDATE users SET failed_login_attempts = failed_login_attempts + 1 WHERE id = $1 RETURNING failed_login_attempts"
    )
    .bind(user_id)
    .fetch_one(pool)
    .await
    .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    // Lock account after 5 failed attempts for 15 minutes
    if result >= 5 {
        lock_user_account(pool, user_id, 15).await?;
    }

    Ok(result)
}

/// Lock user account for specified minutes
pub async fn lock_user_account(pool: &PgPool, user_id: Uuid, minutes: i64) -> Result<(), AppError> {
    let locked_until = Utc::now() + Duration::minutes(minutes);

    sqlx::query("UPDATE users SET locked_until = $1 WHERE id = $2")
        .bind(locked_until)
        .bind(user_id)
        .execute(pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    Ok(())
}

/// Check if user account is locked
pub async fn is_account_locked(pool: &PgPool, user_id: Uuid) -> Result<bool, AppError> {
    let locked_until = sqlx::query_scalar::<_, Option<DateTime<Utc>>>(
        "SELECT locked_until FROM users WHERE id = $1",
    )
    .bind(user_id)
    .fetch_one(pool)
    .await
    .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    Ok(locked_until.map(|t| t > Utc::now()).unwrap_or(false))
}

/// Update user email
pub async fn update_user_email(pool: &PgPool, user_id: Uuid, email: &str) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE users SET email = $1, is_verified = false, email_verified_at = NULL WHERE id = $2",
    )
    .bind(email)
    .bind(user_id)
    .execute(pool)
    .await
    .map_err(|e| {
        if e.to_string().contains("duplicate key") {
            AppError::Conflict("Email already exists".to_string())
        } else {
            AppError::DatabaseError(e.to_string())
        }
    })?;

    Ok(())
}

/// Update user password
pub async fn update_user_password<'a, E>(
    executor: E,
    user_id: Uuid,
    password_hash: &str,
) -> Result<(), AppError>
where
    E: sqlx::Executor<'a, Database = Postgres>,
{
    sqlx::query("UPDATE users SET password_hash = $1, updated_at = NOW() WHERE id = $2")
        .bind(password_hash)
        .bind(user_id)
        .execute(executor)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    Ok(())
}

/// Verify user email
pub async fn verify_user_email<'a, E>(executor: E, user_id: Uuid) -> Result<(), AppError>
where
    E: sqlx::Executor<'a, Database = Postgres>,
{
    sqlx::query("UPDATE users SET is_verified = true, email_verified_at = NOW() WHERE id = $1")
        .bind(user_id)
        .execute(executor)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    Ok(())
}

/// Delete user (soft delete by deactivating)
pub async fn deactivate_user(pool: &PgPool, user_id: Uuid) -> Result<(), AppError> {
    sqlx::query("UPDATE users SET is_active = false, updated_at = NOW() WHERE id = $1")
        .bind(user_id)
        .execute(pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    Ok(())
}

// ============================================================================
// ROLE & PERMISSION QUERIES
// ============================================================================

/// Get user roles
pub async fn get_user_roles(pool: &PgPool, user_id: Uuid) -> Result<Vec<Role>, AppError> {
    sqlx::query_as::<_, Role>(
        r#"
        SELECT r.* FROM roles r
        INNER JOIN user_roles ur ON r.id = ur.role_id
        WHERE ur.user_id = $1
        "#,
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
    .map_err(|e| AppError::DatabaseError(e.to_string()))
}

/// Get user permissions
pub async fn get_user_permissions(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Vec<Permission>, AppError> {
    sqlx::query_as::<_, Permission>(
        r#"
        SELECT DISTINCT p.* FROM permissions p
        INNER JOIN role_permissions rp ON p.id = rp.permission_id
        INNER JOIN user_roles ur ON rp.role_id = ur.role_id
        WHERE ur.user_id = $1
        "#,
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
    .map_err(|e| AppError::DatabaseError(e.to_string()))
}

/// Check if user has permission
pub async fn check_permission(
    pool: &PgPool,
    user_id: Uuid,
    resource: &str,
    action: &str,
) -> Result<bool, AppError> {
    let has_permission = sqlx::query_scalar::<_, bool>("SELECT user_has_permission($1, $2, $3)")
        .bind(user_id)
        .bind(resource)
        .bind(action)
        .fetch_one(pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    Ok(has_permission)
}

/// Assign role to user
pub async fn assign_role(
    pool: &PgPool,
    user_id: Uuid,
    role_id: Uuid,
    assigned_by: Option<Uuid>,
) -> Result<(), AppError> {
    sqlx::query(
        "INSERT INTO user_roles (user_id, role_id, assigned_by) VALUES ($1, $2, $3) ON CONFLICT DO NOTHING"
    )
    .bind(user_id)
    .bind(role_id)
    .bind(assigned_by)
    .execute(pool)
    .await
    .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    Ok(())
}

/// Assign role by name
pub async fn assign_role_by_name(
    pool: &PgPool,
    user_id: Uuid,
    role_name: &str,
) -> Result<(), AppError> {
    let role_id = sqlx::query_scalar::<_, Uuid>("SELECT id FROM roles WHERE name = $1")
        .bind(role_name)
        .fetch_one(pool)
        .await
        .map_err(|e| AppError::DatabaseError(format!("Role not found: {}", e)))?;

    assign_role(pool, user_id, role_id, None).await
}

/// Remove role from user
pub async fn remove_role(pool: &PgPool, user_id: Uuid, role_id: Uuid) -> Result<(), AppError> {
    sqlx::query("DELETE FROM user_roles WHERE user_id = $1 AND role_id = $2")
        .bind(user_id)
        .bind(role_id)
        .execute(pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    Ok(())
}

// ============================================================================
// REFRESH TOKEN QUERIES
// ============================================================================

/// Create refresh token
pub async fn create_refresh_token(
    pool: &PgPool,
    user_id: Uuid,
    token_hash: &str,
    expires_at: DateTime<Utc>,
    device_info: Option<&str>,
    ip_address: Option<String>,
) -> Result<RefreshToken, AppError> {
    sqlx::query_as::<_, RefreshToken>(
        r#"
        INSERT INTO refresh_tokens (user_id, token_hash, expires_at, device_info, ip_address)
        VALUES ($1, $2, $3, $4, $5::inet)
        RETURNING id, user_id, token_hash, expires_at, created_at, revoked_at, replaced_by, device_info, ip_address::text as ip_address
        "#,
    )
    .bind(user_id)
    .bind(token_hash)
    .bind(expires_at)
    .bind(device_info)
    .bind(ip_address)
    .fetch_one(pool)
    .await
    .map_err(|e| AppError::DatabaseError(e.to_string()))
}

/// Get refresh token by hash
pub async fn get_refresh_token(pool: &PgPool, token_hash: &str) -> Result<RefreshToken, AppError> {
    sqlx::query_as::<_, RefreshToken>(
        "SELECT id, user_id, token_hash, expires_at, created_at, revoked_at, replaced_by, device_info, ip_address::text as ip_address FROM refresh_tokens WHERE token_hash = $1 AND revoked_at IS NULL AND expires_at > NOW()"
    )
    .bind(token_hash)
    .fetch_optional(pool)
    .await
    .map_err(|e| AppError::DatabaseError(e.to_string()))?
    .ok_or_else(|| AppError::AuthError("Invalid or expired refresh token".to_string()))
}

/// Revoke refresh token
pub async fn revoke_refresh_token(
    pool: &PgPool,
    token_hash: &str,
    replaced_by: Option<Uuid>,
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE refresh_tokens SET revoked_at = NOW(), replaced_by = $1 WHERE token_hash = $2",
    )
    .bind(replaced_by)
    .bind(token_hash)
    .execute(pool)
    .await
    .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    Ok(())
}

/// Revoke all user tokens (logout from all devices)
pub async fn revoke_all_user_tokens<'a, E>(executor: E, user_id: Uuid) -> Result<(), AppError>
where
    E: sqlx::Executor<'a, Database = Postgres>,
{
    sqlx::query(
        "UPDATE refresh_tokens SET revoked_at = NOW() WHERE user_id = $1 AND revoked_at IS NULL",
    )
    .bind(user_id)
    .execute(executor)
    .await
    .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    Ok(())
}

// ============================================================================
// EMAIL VERIFICATION TOKEN QUERIES
// ============================================================================

/// Create email verification token
pub async fn create_email_verification_token(
    pool: &PgPool,
    user_id: Uuid,
    token_hash: &str,
    expires_at: DateTime<Utc>,
) -> Result<EmailVerificationToken, AppError> {
    sqlx::query_as::<_, EmailVerificationToken>(
        r#"
        INSERT INTO email_verification_tokens (user_id, token_hash, expires_at)
        VALUES ($1, $2, $3)
        RETURNING *
        "#,
    )
    .bind(user_id)
    .bind(token_hash)
    .bind(expires_at)
    .fetch_one(pool)
    .await
    .map_err(|e| AppError::DatabaseError(e.to_string()))
}

/// Get and use email verification token
pub async fn use_email_verification_token(
    pool: &PgPool,
    token_hash: &str,
) -> Result<Uuid, AppError> {
    let mut tx = pool
        .begin()
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    let token = sqlx::query_as::<_, EmailVerificationToken>(
        "SELECT * FROM email_verification_tokens WHERE token_hash = $1 AND used_at IS NULL AND expires_at > NOW()"
    )
    .bind(token_hash)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| AppError::DatabaseError(e.to_string()))?
    .ok_or_else(|| AppError::AuthError("Invalid or expired verification token".to_string()))?;

    // Mark token as used
    sqlx::query("UPDATE email_verification_tokens SET used_at = NOW() WHERE token_hash = $1")
        .bind(token_hash)
        .execute(&mut *tx)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    // Verify user email
    verify_user_email(&mut *tx, token.user_id).await?;

    tx.commit()
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    Ok(token.user_id)
}

// ============================================================================
// PASSWORD RESET TOKEN QUERIES
// ============================================================================

/// Create password reset token
pub async fn create_password_reset_token(
    pool: &PgPool,
    user_id: Uuid,
    token_hash: &str,
    expires_at: DateTime<Utc>,
    ip_address: Option<String>,
) -> Result<PasswordResetToken, AppError> {
    sqlx::query_as::<_, PasswordResetToken>(
        r#"
        INSERT INTO password_reset_tokens (user_id, token_hash, expires_at, ip_address)
        VALUES ($1, $2, $3, $4)
        RETURNING *
        "#,
    )
    .bind(user_id)
    .bind(token_hash)
    .bind(expires_at)
    .bind(ip_address)
    .fetch_one(pool)
    .await
    .map_err(|e| AppError::DatabaseError(e.to_string()))
}

/// Use password reset token
pub async fn use_password_reset_token(
    pool: &PgPool,
    token_hash: &str,
    new_password_hash: &str,
) -> Result<Uuid, AppError> {
    let mut tx = pool
        .begin()
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    let token = sqlx::query_as::<_, PasswordResetToken>(
        "SELECT * FROM password_reset_tokens WHERE token_hash = $1 AND used_at IS NULL AND expires_at > NOW()"
    )
    .bind(token_hash)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| AppError::DatabaseError(e.to_string()))?
    .ok_or_else(|| AppError::AuthError("Invalid or expired reset token".to_string()))?;

    // Mark token as used
    sqlx::query("UPDATE password_reset_tokens SET used_at = NOW() WHERE token_hash = $1")
        .bind(token_hash)
        .execute(&mut *tx)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    // Update password
    update_user_password(&mut *tx, token.user_id, new_password_hash).await?;

    // Revoke all existing refresh tokens for security
    revoke_all_user_tokens(&mut *tx, token.user_id).await?;

    tx.commit()
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    Ok(token.user_id)
}

// ============================================================================
// USER PROFILE QUERIES
// ============================================================================

/// Get user profile
pub async fn get_user_profile(pool: &PgPool, user_id: Uuid) -> Result<UserProfile, AppError> {
    sqlx::query_as::<_, UserProfile>("SELECT * FROM user_profiles WHERE user_id = $1")
        .bind(user_id)
        .fetch_optional(pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?
        .ok_or_else(|| AppError::NotFound("Profile not found".to_string()))
}

/// Create or update user profile
pub async fn upsert_user_profile(
    pool: &PgPool,
    user_id: Uuid,
    avatar_url: Option<&str>,
    bio: Option<&str>,
    timezone: Option<&str>,
    language: Option<&str>,
    preferences: Option<serde_json::Value>,
) -> Result<UserProfile, AppError> {
    sqlx::query_as::<_, UserProfile>(
        r#"
        INSERT INTO user_profiles (user_id, avatar_url, bio, timezone, language, preferences)
        VALUES ($1, $2, $3, COALESCE($4, 'UTC'), COALESCE($5, 'en'), COALESCE($6, '{}'::jsonb))
        ON CONFLICT (user_id) DO UPDATE SET
            avatar_url = COALESCE($2, user_profiles.avatar_url),
            bio = COALESCE($3, user_profiles.bio),
            timezone = COALESCE($4, user_profiles.timezone),
            language = COALESCE($5, user_profiles.language),
            preferences = COALESCE($6, user_profiles.preferences),
            updated_at = NOW()
        RETURNING *
        "#,
    )
    .bind(user_id)
    .bind(avatar_url)
    .bind(bio)
    .bind(timezone)
    .bind(language)
    .bind(preferences)
    .fetch_one(pool)
    .await
    .map_err(|e| AppError::DatabaseError(e.to_string()))
}

// ============================================================================
// AUDIT LOG QUERIES
// ============================================================================

/// Create audit log
///
/// Audit rows carry many independent fields; grouping them into a struct
/// would not improve clarity at the call sites, so we allow the argument
/// count here.
#[allow(clippy::too_many_arguments)]
pub async fn create_audit_log(
    pool: &PgPool,
    user_id: Option<Uuid>,
    action: &str,
    resource_type: Option<&str>,
    resource_id: Option<Uuid>,
    ip_address: Option<String>,
    user_agent: Option<&str>,
    metadata: Option<serde_json::Value>,
) -> Result<(), AppError> {
    sqlx::query(
        r#"
        INSERT INTO audit_logs (user_id, action, resource_type, resource_id, ip_address, user_agent, metadata)
        VALUES ($1, $2, $3, $4, $5::inet, $6, COALESCE($7, '{}'::jsonb))
        "#,
    )
    .bind(user_id)
    .bind(action)
    .bind(resource_type)
    .bind(resource_id)
    .bind(ip_address)
    .bind(user_agent)
    .bind(metadata.unwrap_or(serde_json::json!({})))
    .execute(pool)
    .await
    .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    Ok(())
}
