use crate::api::schemas::{
    DeleteResponse, HealthResponse, IngestRequest, IngestResponse,
    JobStatusResponse, ProcessingProgressResponse,
};
use crate::chunker::ChunkerFactory;
use crate::embedder::{Embedder, OpenAIEmbedder};
use crate::metrics::{
    MetricsTimer, CHUNKS_GENERATED_TOTAL, CHUNKS_PER_DOCUMENT, DOCUMENTS_FAILED_TOTAL,
    DOCUMENTS_PROCESSED_TOTAL, DOCUMENT_PROCESSING_DURATION_SECONDS,
};
use crate::models::{ChunkConfig, Document, FileType, JobStatus, ProcessorError, Result};
use crate::parser::ParserFactory;
use crate::storage::StorageManager;
use axum::{
    extract::{Path, State},
    Json,
};
use std::sync::Arc;
use tokio::fs;

/// Application state shared across handlers
#[derive(Clone)]
pub struct AppState {
    pub storage: Arc<StorageManager>,
    pub embedder: Arc<OpenAIEmbedder>,
}

/// Health check endpoint
pub async fn health_check(State(state): State<AppState>) -> Result<Json<HealthResponse>> {
    let storage_health = state.storage.health_check().await?;

    let status = if storage_health.is_healthy() {
        "healthy"
    } else {
        "degraded"
    };

    Ok(Json(HealthResponse {
        status: status.to_string(),
        elasticsearch_healthy: storage_health.elasticsearch_healthy,
        qdrant_healthy: storage_health.qdrant_healthy,
        version: env!("CARGO_PKG_VERSION").to_string(),
    }))
}

/// Document ingestion endpoint
pub async fn ingest_document(
    State(state): State<AppState>,
    Json(request): Json<IngestRequest>,
) -> Result<Json<IngestResponse>> {
    // Start metrics timer
    let timer = MetricsTimer::new();

    // Validate request
    if request.file_content.is_none() && request.file_path.is_none() {
        return Err(ProcessorError::InvalidRequest(
            "Either file_content or file_path must be provided".to_string(),
        ));
    }

    // Generate IDs
    let document_id = uuid::Uuid::new_v4().to_string();
    let job_id = uuid::Uuid::new_v4().to_string();

    tracing::info!(
        "Starting document ingestion: job_id={}, document_id={}, filename={}",
        job_id,
        document_id,
        request.filename
    );

    // Parse document
    let document = match parse_document_from_request(&request, &document_id).await {
        Ok(doc) => doc,
        Err(e) => {
            let file_type = FileType::from_filename(&request.filename)
                .map(|ft| ft.as_str())
                .unwrap_or("unknown");
            DOCUMENTS_FAILED_TOTAL
                .with_label_values(&[file_type, "parsing_error"])
                .inc();
            return Err(e);
        }
    };

    let file_type = document.file_type.as_str();

    // Chunk document
    let chunker = ChunkerFactory::create(request.chunking_strategy)?;
    let chunk_config = ChunkConfig {
        max_tokens: request.max_tokens,
        overlap: request.overlap,
        preserve_sentences: matches!(
            request.chunking_strategy,
            crate::models::ChunkingStrategy::Semantic
        ),
    };

    let chunks = match chunker.chunk(&document.content, &document.id, &chunk_config) {
        Ok(c) => c,
        Err(e) => {
            DOCUMENTS_FAILED_TOTAL
                .with_label_values(&[file_type, "chunking_error"])
                .inc();
            return Err(e);
        }
    };

    let chunk_count = chunks.len();
    tracing::info!("Created {} chunks for document {}", chunk_count, document_id);

    // Record chunking metrics
    let strategy = format!("{:?}", request.chunking_strategy).to_lowercase();
    CHUNKS_GENERATED_TOTAL
        .with_label_values(&[&strategy])
        .inc_by(chunk_count as f64);
    CHUNKS_PER_DOCUMENT
        .with_label_values(&[file_type])
        .set(chunk_count as f64);

    // Generate embeddings
    let texts: Vec<String> = chunks.iter().map(|c| c.content.clone()).collect();
    let embeddings = match state.embedder.embed(texts).await {
        Ok(e) => e,
        Err(e) => {
            DOCUMENTS_FAILED_TOTAL
                .with_label_values(&[file_type, "embedding_error"])
                .inc();
            return Err(e);
        }
    };

    tracing::info!(
        "Generated {} embeddings for document {}",
        embeddings.len(),
        document_id
    );

    // Store to Elasticsearch and Qdrant
    match state
        .storage
        .store_all(chunks, embeddings, &document)
        .await
    {
        Ok(_) => {}
        Err(e) => {
            DOCUMENTS_FAILED_TOTAL
                .with_label_values(&[file_type, "storage_error"])
                .inc();
            return Err(e);
        }
    }

    // Record success metrics
    DOCUMENTS_PROCESSED_TOTAL
        .with_label_values(&[file_type])
        .inc();
    DOCUMENT_PROCESSING_DURATION_SECONDS
        .with_label_values(&[file_type])
        .observe(timer.observe_duration());

    tracing::info!("Successfully processed document {}", document_id);

    Ok(Json(IngestResponse {
        job_id,
        document_id,
        status: JobStatus::Completed,
        message: "Document processed successfully".to_string(),
    }))
}

/// Get job status endpoint
pub async fn get_job_status(
    State(_state): State<AppState>,
    Path(job_id): Path<String>,
) -> Result<Json<JobStatusResponse>> {
    // In a full implementation, this would query a job queue/database
    // For now, return a placeholder response
    tracing::warn!("Job status endpoint not fully implemented");

    Ok(Json(JobStatusResponse {
        job_id: job_id.clone(),
        document_id: "unknown".to_string(),
        status: JobStatus::Completed,
        progress: ProcessingProgressResponse {
            total_steps: 4,
            completed_steps: 4,
            current_step: "completed".to_string(),
            chunk_count: None,
        },
        created_at: chrono::Utc::now().to_rfc3339(),
        updated_at: chrono::Utc::now().to_rfc3339(),
        error: None,
    }))
}

/// Delete document endpoint
pub async fn delete_document(
    State(state): State<AppState>,
    Path(document_id): Path<String>,
) -> Result<Json<DeleteResponse>> {
    tracing::info!("Deleting document {}", document_id);

    state.storage.delete_all(&document_id).await?;

    Ok(Json(DeleteResponse {
        document_id,
        message: "Document deleted successfully".to_string(),
    }))
}

/// Helper to parse document from request
async fn parse_document_from_request(
    request: &IngestRequest,
    document_id: &str,
) -> Result<Document> {
    let _file_type = FileType::from_filename(&request.filename)
        .ok_or_else(|| ProcessorError::UnsupportedFileType(
            format!("Unsupported file type: {}", request.filename)
        ))?;

    // Get file content
    let content_bytes = if let Some(ref base64_content) = request.file_content {
        // Decode base64
        use base64::{engine::general_purpose, Engine as _};
        general_purpose::STANDARD
            .decode(base64_content)
            .map_err(|e| ProcessorError::ParsingError(format!("Invalid base64: {}", e)))?
    } else if let Some(ref file_path) = request.file_path {
        // Read from file system
        fs::read(file_path)
            .await
            .map_err(|e| ProcessorError::ParsingError(format!("Failed to read file: {}", e)))?
    } else {
        return Err(ProcessorError::InvalidRequest(
            "No file content provided".to_string(),
        ));
    };

    // Write to temporary file for parsing
    let temp_dir = std::env::temp_dir();
    let temp_file_path = temp_dir.join(format!("{}_{}", document_id, request.filename));

    fs::write(&temp_file_path, &content_bytes)
        .await
        .map_err(|e| ProcessorError::ParsingError(format!("Failed to write temp file: {}", e)))?;

    // Parse document
    let parser = ParserFactory::get_parser(&temp_file_path)?;
    let mut document = parser.parse(&temp_file_path).await?;

    // Apply metadata from request
    if let Some(ref metadata) = request.metadata {
        if let Some(ref title) = metadata.title {
            document.metadata.title = Some(title.clone());
        }
        if let Some(ref author) = metadata.author {
            document.metadata.author = Some(author.clone());
        }
    }

    // Clean up temp file
    let _ = fs::remove_file(&temp_file_path).await;

    Ok(document)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::response::IntoResponse;
    use axum::http::StatusCode;

    #[test]
    fn test_error_into_response() {
        let error = ProcessorError::InvalidRequest("test error".to_string());
        let response = error.into_response();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);

        let error = ProcessorError::StorageError("test error".to_string());
        let response = error.into_response();
        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    }
}
