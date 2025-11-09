// ============================================================================
// Phase 7.6: Document Version API Routes
// ============================================================================
// Module: RESTful API for Document Versioning
// Description: Endpoints for version CRUD, diff generation, and rollback

use crate::auth::Claims;
use crate::models::{
    AppError, CreateVersionRequest, DiffType, Result, VersionDiffRequest, VersionRollbackRequest,
};
use crate::services::VersionService;
use crate::AppState;
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{delete, get, post},
    Json, Router,
};
use serde::Deserialize;
use std::sync::Arc;
use uuid::Uuid;

// ============================================================================
// Router Configuration
// ============================================================================

pub fn version_routes() -> Router<AppState> {
    Router::new()
        // Version CRUD
        .route("/documents/:id/versions", get(list_versions))
        .route("/documents/:id/versions", post(create_version))
        .route(
            "/documents/:id/versions/:version",
            get(get_version)
        )
        .route(
            "/documents/:id/versions/:version",
            delete(delete_version)
        )
        // Diff operations
        .route(
            "/documents/:id/versions/diff",
            post(generate_diff)
        )
        .route(
            "/documents/:id/versions/:version/diff-latest",
            get(diff_with_latest)
        )
        // Rollback
        .route(
            "/documents/:id/versions/rollback",
            post(rollback_version)
        )
}

// ============================================================================
// Query Parameters
// ============================================================================

#[derive(Debug, Deserialize)]
struct DiffQuery {
    #[serde(default = "default_diff_type")]
    diff_type: String,
}

fn default_diff_type() -> String {
    "unified".to_string()
}

impl DiffQuery {
    fn parse_diff_type(&self) -> Result<DiffType> {
        match self.diff_type.to_lowercase().as_str() {
            "unified" => Ok(DiffType::Unified),
            "split" => Ok(DiffType::Split),
            "inline" => Ok(DiffType::Inline),
            _ => Err(AppError::ValidationError(format!(
                "Invalid diff_type '{}'. Valid options: unified, split, inline",
                self.diff_type
            ))),
        }
    }
}

// ============================================================================
// Version CRUD Handlers
// ============================================================================

/// POST /api/documents/:id/versions
/// Create a new version for a document
#[axum::debug_handler]
async fn create_version(
    State(state): State<AppState>,
    claims: Claims,
    Path(document_id): Path<Uuid>,
    Json(request): Json<CreateVersionRequest>,
) -> Result<impl IntoResponse> {
    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::AuthError("Invalid user ID in token".to_string()))?;

    let service = VersionService::new(state.db_pool.clone());
    let response = service
        .create_version(document_id, Some(user_id), request)
        .await?;

    Ok((StatusCode::CREATED, Json(response)))
}

/// GET /api/documents/:id/versions
/// List all versions for a document
#[axum::debug_handler]
async fn list_versions(
    State(state): State<AppState>,
    _claims: Claims,
    Path(document_id): Path<Uuid>,
) -> Result<impl IntoResponse> {
    let service = VersionService::new(state.db_pool.clone());
    let response = service.list_versions(document_id).await?;

    Ok(Json(response))
}

/// GET /api/documents/:id/versions/:version
/// Get a specific version
#[axum::debug_handler]
async fn get_version(
    State(state): State<AppState>,
    _claims: Claims,
    Path((document_id, version_number)): Path<(Uuid, i32)>,
) -> Result<impl IntoResponse> {
    let service = VersionService::new(state.db_pool.clone());
    let response = service.get_version(document_id, version_number).await?;

    Ok(Json(response))
}

/// DELETE /api/documents/:id/versions/:version
/// Delete a specific version (admin only, affects history)
#[axum::debug_handler]
async fn delete_version(
    State(state): State<AppState>,
    claims: Claims,
    Path((document_id, version_number)): Path<(Uuid, i32)>,
) -> Result<impl IntoResponse> {
    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::AuthError("Invalid user ID in token".to_string()))?;

    // Check if user is admin (requires permission check)
    let has_permission = crate::db::user_queries::check_permission(&state.db_pool, user_id, "documents", "delete").await?;
    if !has_permission {
        return Err(AppError::Forbidden);
    }

    let service = VersionService::new(state.db_pool.clone());
    service.delete_version(document_id, version_number).await?;

    Ok((
        StatusCode::OK,
        Json(serde_json::json!({
            "message": format!("Version {} deleted successfully", version_number)
        })),
    ))
}

// ============================================================================
// Diff Handlers
// ============================================================================

/// POST /api/documents/:id/versions/diff
/// Generate diff between two versions
#[axum::debug_handler]
async fn generate_diff(
    State(state): State<AppState>,
    _claims: Claims,
    Path(document_id): Path<Uuid>,
    Query(query): Query<DiffQuery>,
    Json(request): Json<VersionDiffRequest>,
) -> Result<impl IntoResponse> {
    let diff_type = query.parse_diff_type()?;
    let service = VersionService::new(state.db_pool.clone());
    let diff = service.generate_diff(document_id, request, diff_type).await?;

    Ok(Json(diff))
}

/// GET /api/documents/:id/versions/:version/diff-latest
/// Compare a specific version with the latest version
#[axum::debug_handler]
async fn diff_with_latest(
    State(state): State<AppState>,
    _claims: Claims,
    Path((document_id, version_number)): Path<(Uuid, i32)>,
    Query(query): Query<DiffQuery>,
) -> Result<impl IntoResponse> {
    let diff_type = query.parse_diff_type()?;
    let service = VersionService::new(state.db_pool.clone());
    let diff = service
        .diff_with_latest(document_id, version_number, diff_type)
        .await?;

    Ok(Json(diff))
}

// ============================================================================
// Rollback Handler
// ============================================================================

/// POST /api/documents/:id/versions/rollback
/// Rollback to a previous version (creates new version with old content)
#[axum::debug_handler]
async fn rollback_version(
    State(state): State<AppState>,
    claims: Claims,
    Path(document_id): Path<Uuid>,
    Json(request): Json<VersionRollbackRequest>,
) -> Result<impl IntoResponse> {
    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::AuthError("Invalid user ID in token".to_string()))?;

    let service = VersionService::new(state.db_pool.clone());
    let response = service
        .rollback_to_version(document_id, Some(user_id), request)
        .await?;

    Ok((StatusCode::CREATED, Json(response)))
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_diff_query_parsing() {
        let query = DiffQuery {
            diff_type: "unified".to_string(),
        };
        assert!(matches!(query.parse_diff_type().unwrap(), DiffType::Unified));

        let query = DiffQuery {
            diff_type: "split".to_string(),
        };
        assert!(matches!(query.parse_diff_type().unwrap(), DiffType::Split));

        let query = DiffQuery {
            diff_type: "inline".to_string(),
        };
        assert!(matches!(query.parse_diff_type().unwrap(), DiffType::Inline));

        let query = DiffQuery {
            diff_type: "invalid".to_string(),
        };
        assert!(query.parse_diff_type().is_err());
    }
}
