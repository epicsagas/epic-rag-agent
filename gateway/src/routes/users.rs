use axum::{
    extract::{Path, Query, State},
    response::IntoResponse,
    Json,
};
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use crate::{
    auth::Claims,
    db::{
        user_queries::*,
        user_models::*,
    },
    models::AppError, AppState,
};

// ============================================================================
// USER PROFILE MANAGEMENT
// ============================================================================

/// Get user profile
/// GET /api/v1/users/:user_id/profile
pub async fn get_profile(
    State(state): State<AppState>,
    Path(user_id): Path<Uuid>,
    claims: Claims,
) -> Result<impl IntoResponse, AppError> {
    let requesting_user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::AuthError("Invalid user ID in token".to_string()))?;

    // Check permission: user can view own profile or admin can view any
    if requesting_user_id != user_id {
        let has_permission = check_permission(&state.db_pool, requesting_user_id, "users", "read").await?;
        if !has_permission {
            return Err(AppError::Forbidden)
        }
    }

    let profile = get_user_profile(&state.db_pool, user_id).await?;

    Ok(Json(profile))
}

/// Update user profile
/// PUT /api/v1/users/:user_id/profile
pub async fn update_profile(
    State(state): State<AppState>,
    Path(user_id): Path<Uuid>,
    claims: Claims,
    Json(payload): Json<UpdateProfileRequest>,
) -> Result<impl IntoResponse, AppError> {
    let requesting_user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::AuthError("Invalid user ID in token".to_string()))?;

    // Users can only update their own profile
    if requesting_user_id != user_id {
        return Err(AppError::Forbidden)
    }

    let profile = upsert_user_profile(
        &state.db_pool,
        user_id,
        payload.avatar_url.as_deref(),
        payload.bio.as_deref(),
        payload.timezone.as_deref(),
        payload.language.as_deref(),
        payload.preferences,
    )
    .await?;

    // Audit log
    create_audit_log(
        &state.db_pool,
        Some(user_id),
        "user.update_profile",
        Some("user_profiles"),
        Some(user_id),
        None,
        None,
        None,
    )
    .await?;

    Ok(Json(profile))
}

/// Get current user's profile
/// GET /api/v1/users/me/profile
pub async fn get_my_profile(
    State(state): State<AppState>,
    claims: Claims,
) -> Result<impl IntoResponse, AppError> {
    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::AuthError("Invalid user ID in token".to_string()))?;

    let profile = get_user_profile(&state.db_pool, user_id).await?;

    Ok(Json(profile))
}

/// Update current user's profile
/// PUT /api/v1/users/me/profile
pub async fn update_my_profile(
    State(state): State<AppState>,
    claims: Claims,
    Json(payload): Json<UpdateProfileRequest>,
) -> Result<impl IntoResponse, AppError> {
    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::AuthError("Invalid user ID in token".to_string()))?;

    let profile = upsert_user_profile(
        &state.db_pool,
        user_id,
        payload.avatar_url.as_deref(),
        payload.bio.as_deref(),
        payload.timezone.as_deref(),
        payload.language.as_deref(),
        payload.preferences,
    )
    .await?;

    // Audit log
    create_audit_log(
        &state.db_pool,
        Some(user_id),
        "user.update_profile",
        Some("user_profiles"),
        Some(user_id),
        None,
        None,
        None,
    )
    .await?;

    Ok(Json(profile))
}

// ============================================================================
// USER MANAGEMENT (ADMIN)
// ============================================================================

#[derive(Debug, Deserialize)]
pub struct ListUsersQuery {
    #[serde(default = "default_limit")]
    pub limit: i64,
    #[serde(default)]
    pub offset: i64,
    pub is_active: Option<bool>,
    pub is_verified: Option<bool>,
}

fn default_limit() -> i64 {
    20
}

/// List users (admin only)
/// GET /api/v1/users
pub async fn list_users(
    State(state): State<AppState>,
    claims: Claims,
    Query(query): Query<ListUsersQuery>,
) -> Result<impl IntoResponse, AppError> {
    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::AuthError("Invalid user ID in token".to_string()))?;

    // Check admin permission
    let has_permission = check_permission(&state.db_pool, user_id, "users", "read").await?;
    if !has_permission {
        return Err(AppError::Forbidden)
    }

    // Build query
    let mut sql = String::from("SELECT * FROM users WHERE 1=1");
    
    if let Some(is_active) = query.is_active {
        sql.push_str(&format!(" AND is_active = {}", is_active));
    }
    
    if let Some(is_verified) = query.is_verified {
        sql.push_str(&format!(" AND is_verified = {}", is_verified));
    }
    
    sql.push_str(" ORDER BY created_at DESC LIMIT $1 OFFSET $2");

    let users = sqlx::query_as::<_, User>(&sql)
        .bind(query.limit)
        .bind(query.offset)
        .fetch_all(&state.db_pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    let public_users: Vec<UserPublic> = users.into_iter().map(UserPublic::from).collect();

    Ok(Json(json!({
        "users": public_users,
        "limit": query.limit,
        "offset": query.offset,
    })))
}

/// Get user by ID (admin only)
/// GET /api/v1/users/:user_id
pub async fn get_user(
    State(state): State<AppState>,
    Path(target_user_id): Path<Uuid>,
    claims: Claims,
) -> Result<impl IntoResponse, AppError> {
    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::AuthError("Invalid user ID in token".to_string()))?;

    // Check permission: user can view self or admin can view any
    if user_id != target_user_id {
        let has_permission = check_permission(&state.db_pool, user_id, "users", "read").await?;
        if !has_permission {
            return Err(AppError::Forbidden)
        }
    }

    let user = get_user_by_id(&state.db_pool, target_user_id).await?;
    let roles = get_user_roles(&state.db_pool, target_user_id).await?;
    let role_names: Vec<String> = roles.iter().map(|r| r.name.clone()).collect();

    Ok(Json(UserWithRoles {
        user: UserPublic::from(user),
        roles: role_names,
    }))
}

/// Update user (admin only)
/// PUT /api/v1/users/:user_id
pub async fn update_user(
    State(state): State<AppState>,
    Path(target_user_id): Path<Uuid>,
    claims: Claims,
    Json(payload): Json<UpdateUserRequest>,
) -> Result<impl IntoResponse, AppError> {
    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::AuthError("Invalid user ID in token".to_string()))?;

    // Check admin permission
    let has_permission = check_permission(&state.db_pool, user_id, "users", "write").await?;
    if !has_permission {
        return Err(AppError::Forbidden)
    }

    // Update user fields
    if let Some(email) = &payload.email {
        update_user_email(&state.db_pool, target_user_id, email).await?;
    }

    // Update full name if provided
    if let Some(full_name) = &payload.full_name {
        sqlx::query("UPDATE users SET full_name = $1, updated_at = NOW() WHERE id = $2")
            .bind(full_name)
            .bind(target_user_id)
            .execute(&state.db_pool)
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;
    }

    let user = get_user_by_id(&state.db_pool, target_user_id).await?;

    // Audit log
    create_audit_log(
        &state.db_pool,
        Some(user_id),
        "user.update",
        Some("users"),
        Some(target_user_id),
        None,
        None,
        Some(json!(payload)),
    )
    .await?;

    Ok(Json(UserPublic::from(user)))
}

/// Deactivate user (admin only)
/// DELETE /api/v1/users/:user_id
pub async fn deactivate_user_admin(
    State(state): State<AppState>,
    Path(target_user_id): Path<Uuid>,
    claims: Claims,
) -> Result<impl IntoResponse, AppError> {
    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::AuthError("Invalid user ID in token".to_string()))?;

    // Check admin permission
    let has_permission = check_permission(&state.db_pool, user_id, "users", "delete").await?;
    if !has_permission {
        return Err(AppError::Forbidden)
    }

    // Cannot deactivate self
    if user_id == target_user_id {
        return Err(AppError::ValidationError("Cannot deactivate your own account".to_string()));
    }

    deactivate_user(&state.db_pool, target_user_id).await?;

    // Revoke all tokens
    revoke_all_user_tokens(&state.db_pool, target_user_id).await?;

    // Audit log
    create_audit_log(
        &state.db_pool,
        Some(user_id),
        "user.deactivate",
        Some("users"),
        Some(target_user_id),
        None,
        None,
        None,
    )
    .await?;

    Ok(Json(json!({
        "message": "User deactivated successfully"
    })))
}

// ============================================================================
// ROLE MANAGEMENT (ADMIN)
// ============================================================================

/// List all roles
/// GET /api/v1/roles
pub async fn list_roles(
    State(state): State<AppState>,
    claims: Claims,
) -> Result<impl IntoResponse, AppError> {
    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::AuthError("Invalid user ID in token".to_string()))?;

    // Check permission
    let has_permission = check_permission(&state.db_pool, user_id, "users", "read").await?;
    if !has_permission {
        return Err(AppError::Forbidden)
    }

    let roles = sqlx::query_as::<_, Role>("SELECT * FROM roles ORDER BY name")
        .fetch_all(&state.db_pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    Ok(Json(roles))
}

/// Get user roles
/// GET /api/v1/users/:user_id/roles
pub async fn get_user_roles_endpoint(
    State(state): State<AppState>,
    Path(target_user_id): Path<Uuid>,
    claims: Claims,
) -> Result<impl IntoResponse, AppError> {
    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::AuthError("Invalid user ID in token".to_string()))?;

    // Check permission: user can view own roles or admin can view any
    if user_id != target_user_id {
        let has_permission = check_permission(&state.db_pool, user_id, "users", "read").await?;
        if !has_permission {
            return Err(AppError::Forbidden)
        }
    }

    let roles = get_user_roles(&state.db_pool, target_user_id).await?;

    Ok(Json(roles))
}

#[derive(Debug, Deserialize)]
pub struct AssignRoleRequest {
    pub role_name: String,
}

/// Assign role to user (admin only)
/// POST /api/v1/users/:user_id/roles
pub async fn assign_role_endpoint(
    State(state): State<AppState>,
    Path(target_user_id): Path<Uuid>,
    claims: Claims,
    Json(payload): Json<AssignRoleRequest>,
) -> Result<impl IntoResponse, AppError> {
    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::AuthError("Invalid user ID in token".to_string()))?;

    // Check admin permission
    let has_permission = check_permission(&state.db_pool, user_id, "users", "admin").await?;
    if !has_permission {
        return Err(AppError::Forbidden)
    }

    assign_role_by_name(&state.db_pool, target_user_id, &payload.role_name).await?;

    // Audit log
    create_audit_log(
        &state.db_pool,
        Some(user_id),
        "user.assign_role",
        Some("user_roles"),
        Some(target_user_id),
        None,
        None,
        Some(json!({ "role": payload.role_name })),
    )
    .await?;

    Ok(Json(json!({
        "message": format!("Role '{}' assigned successfully", payload.role_name)
    })))
}

/// Remove role from user (admin only)
/// DELETE /api/v1/users/:user_id/roles/:role_name
pub async fn remove_role_endpoint(
    State(state): State<AppState>,
    Path((target_user_id, role_name)): Path<(Uuid, String)>,
    claims: Claims,
) -> Result<impl IntoResponse, AppError> {
    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::AuthError("Invalid user ID in token".to_string()))?;

    // Check admin permission
    let has_permission = check_permission(&state.db_pool, user_id, "users", "admin").await?;
    if !has_permission {
        return Err(AppError::Forbidden)
    }

    // Get role ID
    let role_id = sqlx::query_scalar::<_, Uuid>("SELECT id FROM roles WHERE name = $1")
        .bind(&role_name)
        .fetch_one(&state.db_pool)
        .await
        .map_err(|_| AppError::NotFound("Role not found".to_string()))?;

    remove_role(&state.db_pool, target_user_id, role_id).await?;

    // Audit log
    create_audit_log(
        &state.db_pool,
        Some(user_id),
        "user.remove_role",
        Some("user_roles"),
        Some(target_user_id),
        None,
        None,
        Some(json!({ "role": role_name })),
    )
    .await?;

    Ok(Json(json!({
        "message": format!("Role '{}' removed successfully", role_name)
    })))
}

// ============================================================================
// PERMISSION CHECKING
// ============================================================================

#[derive(Debug, Deserialize)]
pub struct CheckPermissionRequest {
    pub resource: String,
    pub action: String,
}

/// Check if user has permission
/// POST /api/v1/users/:user_id/permissions/check
pub async fn check_user_permission(
    State(state): State<AppState>,
    Path(target_user_id): Path<Uuid>,
    claims: Claims,
    Json(payload): Json<CheckPermissionRequest>,
) -> Result<impl IntoResponse, AppError> {
    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::AuthError("Invalid user ID in token".to_string()))?;

    // Users can check their own permissions, admins can check anyone's
    if user_id != target_user_id {
        let has_permission = check_permission(&state.db_pool, user_id, "users", "read").await?;
        if !has_permission {
            return Err(AppError::Forbidden)
        }
    }

    let has_permission = check_permission(
        &state.db_pool,
        target_user_id,
        &payload.resource,
        &payload.action,
    )
    .await?;

    Ok(Json(PermissionCheck {
        user_id: target_user_id,
        resource: payload.resource,
        action: payload.action,
        has_permission,
    }))
}

/// Get user permissions
/// GET /api/v1/users/:user_id/permissions
pub async fn get_user_permissions_endpoint(
    State(state): State<AppState>,
    Path(target_user_id): Path<Uuid>,
    claims: Claims,
) -> Result<impl IntoResponse, AppError> {
    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::AuthError("Invalid user ID in token".to_string()))?;

    // Users can view their own permissions, admins can view anyone's
    if user_id != target_user_id {
        let has_permission = check_permission(&state.db_pool, user_id, "users", "read").await?;
        if !has_permission {
            return Err(AppError::Forbidden)
        }
    }

    let permissions = get_user_permissions(&state.db_pool, target_user_id).await?;

    Ok(Json(permissions))
}

// ============================================================================
// AUDIT LOGS (ADMIN)
// ============================================================================

#[derive(Debug, Deserialize)]
pub struct AuditLogsQuery {
    #[serde(default = "default_limit")]
    pub limit: i64,
    #[serde(default)]
    pub offset: i64,
    pub user_id: Option<Uuid>,
    pub action: Option<String>,
}

/// Get audit logs (admin only)
/// GET /api/v1/audit-logs
pub async fn get_audit_logs(
    State(state): State<AppState>,
    claims: Claims,
    Query(query): Query<AuditLogsQuery>,
) -> Result<impl IntoResponse, AppError> {
    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::AuthError("Invalid user ID in token".to_string()))?;

    // Check admin permission
    let has_permission = check_permission(&state.db_pool, user_id, "system", "audit").await?;
    if !has_permission {
        return Err(AppError::Forbidden)
    }

    // Build query
    let mut sql = String::from("SELECT * FROM audit_logs WHERE 1=1");
    
    if query.user_id.is_some() {
        sql.push_str(" AND user_id = $3");
    }
    
    if query.action.is_some() {
        sql.push_str(" AND action = $4");
    }
    
    sql.push_str(" ORDER BY created_at DESC LIMIT $1 OFFSET $2");

    let mut query_builder = sqlx::query_as::<_, AuditLog>(&sql)
        .bind(query.limit)
        .bind(query.offset);
    
    if let Some(user_id) = query.user_id {
        query_builder = query_builder.bind(user_id);
    }
    
    if let Some(action) = &query.action {
        query_builder = query_builder.bind(action);
    }

    let logs = query_builder
        .fetch_all(&state.db_pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    Ok(Json(json!({
        "logs": logs,
        "limit": query.limit,
        "offset": query.offset,
    })))
}
