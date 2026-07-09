use axum::{
    extract::{Multipart, Path, Query, State},
    http::StatusCode,
    response::Json,
};
use serde::{Deserialize, Serialize};
use tracing::{error, info};
use uuid::Uuid;

use crate::{
    auth::Claims,
    db::{
        models::{CreateDocument, DocumentStatus, PaginationParams},
        queries,
    },
    models::AppError,
    AppState,
};

// ============================================================================
// REQUEST/RESPONSE TYPES
// ============================================================================

#[derive(Debug, Deserialize)]
pub struct ListDocumentsQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub tags: Option<String>, // Comma-separated tags
}

#[derive(Debug, Serialize)]
pub struct DocumentUploadResponse {
    pub job_id: Uuid,
    pub status: String,
    pub message: String,
}

#[derive(Debug, Serialize)]
pub struct DeleteDocumentResponse {
    pub message: String,
    pub deleted_chunks: i32,
}

// ============================================================================
// HANDLERS
// ============================================================================

/// POST /api/v1/documents - Upload document
pub async fn upload_document(
    State(state): State<AppState>,
    claims: Claims,
    mut multipart: Multipart,
) -> Result<(StatusCode, Json<DocumentUploadResponse>), AppError> {
    info!("Document upload request from user: {}", claims.sub);

    let mut file_data: Option<Vec<u8>> = None;
    let mut file_name = String::new();
    let mut title = String::new();
    let mut description: Option<String> = None;
    let mut tags: Option<Vec<String>> = None;
    let mut content_type = "application/octet-stream".to_string();

    // Parse multipart form data
    while let Some(field) = multipart.next_field().await.map_err(|e| {
        error!("Multipart error: {}", e);
        AppError::ValidationError("Invalid multipart data".to_string())
    })? {
        let name = field.name().unwrap_or("").to_string();

        match name.as_str() {
            "file" => {
                file_name = field.file_name().unwrap_or("untitled").to_string();
                content_type = field
                    .content_type()
                    .unwrap_or("application/octet-stream")
                    .to_string();
                file_data = Some(
                    field
                        .bytes()
                        .await
                        .map_err(|e| {
                            error!("Failed to read file: {}", e);
                            AppError::ValidationError("Failed to read file".to_string())
                        })?
                        .to_vec(),
                );
            }
            "title" => {
                title = field
                    .text()
                    .await
                    .map_err(|_| AppError::ValidationError("Invalid title".to_string()))?;
            }
            "description" => {
                description =
                    Some(field.text().await.map_err(|_| {
                        AppError::ValidationError("Invalid description".to_string())
                    })?);
            }
            "tags" => {
                let tags_str = field
                    .text()
                    .await
                    .map_err(|_| AppError::ValidationError("Invalid tags".to_string()))?;
                tags = Some(tags_str.split(',').map(|s| s.trim().to_string()).collect());
            }
            _ => {}
        }
    }

    // Validate required fields
    let file_data =
        file_data.ok_or_else(|| AppError::ValidationError("No file provided".to_string()))?;

    if title.is_empty() {
        title = file_name.clone();
    }

    // Create document record
    let document = CreateDocument {
        title,
        description,
        file_name,
        file_size: file_data.len() as i64,
        content_type,
        tags,
        processing_config: None,
    };

    let doc = queries::create_document(&state.db_pool, &claims.sub, document)
        .await
        .map_err(|e| {
            error!("Database error: {}", e);
            AppError::InternalError(e.to_string())
        })?;

    info!("Document created with ID: {}", doc.id);

    // TODO: Send file to processor service for chunking and embedding
    // For now, just return the job ID

    Ok((
        StatusCode::ACCEPTED,
        Json(DocumentUploadResponse {
            job_id: doc.id,
            status: "processing".to_string(),
            message: "Document upload initiated".to_string(),
        }),
    ))
}

/// GET /api/v1/documents - List documents
pub async fn list_documents(
    State(state): State<AppState>,
    claims: Claims,
    Query(query): Query<ListDocumentsQuery>,
) -> Result<Json<serde_json::Value>, AppError> {
    let pagination = PaginationParams {
        page: query.page.unwrap_or(1),
        limit: query.limit.unwrap_or(20).min(100), // Max 100 per page
    };

    let tags = query
        .tags
        .map(|t| t.split(',').map(|s| s.trim().to_string()).collect());

    let result = queries::list_documents(&state.db_pool, &claims.sub, tags, &pagination)
        .await
        .map_err(|e| {
            error!("Database error: {}", e);
            AppError::InternalError(e.to_string())
        })?;

    Ok(Json(serde_json::json!({
        "documents": result.data,
        "pagination": result.pagination,
    })))
}

/// GET /api/v1/documents/:id - Get document details
pub async fn get_document(
    State(state): State<AppState>,
    claims: Claims,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    let document = queries::get_document(&state.db_pool, id)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => AppError::NotFound("Document not found".to_string()),
            _ => {
                error!("Database error: {}", e);
                AppError::InternalError(e.to_string())
            }
        })?;

    // Check ownership
    if document.user_id != claims.sub {
        return Err(AppError::Forbidden);
    }

    Ok(Json(serde_json::json!(document)))
}

/// GET /api/v1/documents/:id/status - Get processing status
pub async fn get_document_status(
    State(state): State<AppState>,
    claims: Claims,
    Path(id): Path<Uuid>,
) -> Result<Json<DocumentStatus>, AppError> {
    let document = queries::get_document(&state.db_pool, id)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => AppError::NotFound("Document not found".to_string()),
            _ => {
                error!("Database error: {}", e);
                AppError::InternalError(e.to_string())
            }
        })?;

    // Check ownership
    if document.user_id != claims.sub {
        return Err(AppError::Forbidden);
    }

    // Calculate progress (simplified)
    let progress = if document.status == "indexed" {
        Some(100.0)
    } else if document.status == "processing" {
        Some(50.0)
    } else {
        Some(0.0)
    };

    Ok(Json(DocumentStatus {
        document_id: document.id,
        status: document.status,
        progress,
        chunks_processed: document.chunks_count,
        total_chunks: document.chunks_count, // Simplified
        errors: vec![],
    }))
}

/// DELETE /api/v1/documents/:id - Delete document
pub async fn delete_document(
    State(state): State<AppState>,
    claims: Claims,
    Path(id): Path<Uuid>,
) -> Result<Json<DeleteDocumentResponse>, AppError> {
    // Verify ownership
    let document = queries::get_document(&state.db_pool, id)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => AppError::NotFound("Document not found".to_string()),
            _ => {
                error!("Database error: {}", e);
                AppError::InternalError(e.to_string())
            }
        })?;

    if document.user_id != claims.sub {
        return Err(AppError::Forbidden);
    }

    let chunks_count = document.chunks_count;

    // Delete from database
    queries::delete_document(&state.db_pool, id)
        .await
        .map_err(|e| {
            error!("Database error: {}", e);
            AppError::InternalError(e.to_string())
        })?;

    // TODO: Delete from Elasticsearch and Qdrant

    info!("Document deleted: id={}, chunks={}", id, chunks_count);

    Ok(Json(DeleteDocumentResponse {
        message: "Document deleted successfully".to_string(),
        deleted_chunks: chunks_count,
    }))
}
