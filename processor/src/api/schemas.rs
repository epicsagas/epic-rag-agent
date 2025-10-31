use crate::models::{ChunkingStrategy, JobStatus};
use serde::{Deserialize, Serialize};

/// Request to ingest a new document
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct IngestRequest {
    /// Base64-encoded file content or file path
    pub file_content: Option<String>,
    pub file_path: Option<String>,
    pub filename: String,

    /// Chunking configuration
    #[serde(default = "default_chunking_strategy")]
    pub chunking_strategy: ChunkingStrategy,
    #[serde(default = "default_max_tokens")]
    pub max_tokens: usize,
    #[serde(default)]
    pub overlap: usize,

    /// Optional metadata
    pub metadata: Option<DocumentMetadata>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DocumentMetadata {
    pub title: Option<String>,
    pub author: Option<String>,
    pub tags: Option<Vec<String>>,
}

fn default_chunking_strategy() -> ChunkingStrategy {
    ChunkingStrategy::Semantic
}

fn default_max_tokens() -> usize {
    512
}

/// Response after document ingestion
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IngestResponse {
    pub job_id: String,
    pub document_id: String,
    pub status: JobStatus,
    pub message: String,
}

/// Response for job status query
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobStatusResponse {
    pub job_id: String,
    pub document_id: String,
    pub status: JobStatus,
    pub progress: ProcessingProgressResponse,
    pub created_at: String,
    pub updated_at: String,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessingProgressResponse {
    pub total_steps: usize,
    pub completed_steps: usize,
    pub current_step: String,
    pub chunk_count: Option<usize>,
}

/// Response for document deletion
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteResponse {
    pub document_id: String,
    pub message: String,
}

/// Health check response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthResponse {
    pub status: String,
    pub elasticsearch_healthy: bool,
    pub qdrant_healthy: bool,
    pub version: String,
}

/// Error response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorResponse {
    pub error: String,
    pub details: Option<String>,
}

impl ErrorResponse {
    pub fn new(error: impl Into<String>) -> Self {
        Self {
            error: error.into(),
            details: None,
        }
    }

    pub fn with_details(error: impl Into<String>, details: impl Into<String>) -> Self {
        Self {
            error: error.into(),
            details: Some(details.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ingest_request_defaults() {
        let json = r#"{
            "filename": "test.txt",
            "file_content": "VGVzdCBjb250ZW50"
        }"#;

        let request: IngestRequest = serde_json::from_str(json).unwrap();
        assert_eq!(request.filename, "test.txt");
        assert_eq!(request.chunking_strategy, ChunkingStrategy::Semantic);
        assert_eq!(request.max_tokens, 512);
        assert_eq!(request.overlap, 0);
    }

    #[test]
    fn test_ingest_request_custom() {
        let json = r#"{
            "filename": "test.txt",
            "file_content": "VGVzdCBjb250ZW50",
            "chunking_strategy": "fixed_size",
            "max_tokens": 256,
            "overlap": 50
        }"#;

        let request: IngestRequest = serde_json::from_str(json).unwrap();
        assert_eq!(request.chunking_strategy, ChunkingStrategy::FixedSize);
        assert_eq!(request.max_tokens, 256);
        assert_eq!(request.overlap, 50);
    }

    #[test]
    fn test_error_response() {
        let error = ErrorResponse::new("Test error");
        assert_eq!(error.error, "Test error");
        assert!(error.details.is_none());

        let error = ErrorResponse::with_details("Test error", "More details");
        assert_eq!(error.error, "Test error");
        assert_eq!(error.details, Some("More details".to_string()));
    }

    #[test]
    fn test_health_response_serialization() {
        let health = HealthResponse {
            status: "healthy".to_string(),
            elasticsearch_healthy: true,
            qdrant_healthy: true,
            version: "0.1.0".to_string(),
        };

        let json = serde_json::to_string(&health).unwrap();
        assert!(json.contains("healthy"));
        assert!(json.contains("0.1.0"));
    }
}
