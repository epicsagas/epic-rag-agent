use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ProcessorError {
    #[error("File parsing error: {0}")]
    ParsingError(String),

    #[error("Unsupported file type: {0}")]
    UnsupportedFileType(String),

    #[error("Chunking error: {0}")]
    ChunkingError(String),

    #[error("Embedding generation error: {0}")]
    EmbeddingError(String),

    #[error("Storage error: {0}")]
    StorageError(String),

    #[error("Configuration error: {0}")]
    ConfigError(String),

    #[error("Invalid request: {0}")]
    InvalidRequest(String),

    #[error("Job not found: {0}")]
    JobNotFound(String),

    #[error("Document not found: {0}")]
    DocumentNotFound(String),

    #[error("Internal server error: {0}")]
    InternalError(String),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("JSON error: {0}")]
    JsonError(#[from] serde_json::Error),

    #[error("HTTP client error: {0}")]
    HttpError(#[from] reqwest::Error),
}

impl IntoResponse for ProcessorError {
    fn into_response(self) -> Response {
        let (status, error_message) = match self {
            ProcessorError::InvalidRequest(_) => (StatusCode::BAD_REQUEST, self.to_string()),
            ProcessorError::UnsupportedFileType(_) => (StatusCode::BAD_REQUEST, self.to_string()),
            ProcessorError::JobNotFound(_) => (StatusCode::NOT_FOUND, self.to_string()),
            ProcessorError::DocumentNotFound(_) => (StatusCode::NOT_FOUND, self.to_string()),
            ProcessorError::ParsingError(_) => (StatusCode::UNPROCESSABLE_ENTITY, self.to_string()),
            ProcessorError::ChunkingError(_) => {
                (StatusCode::UNPROCESSABLE_ENTITY, self.to_string())
            }
            ProcessorError::EmbeddingError(_) => (StatusCode::BAD_GATEWAY, self.to_string()),
            ProcessorError::StorageError(_) => (StatusCode::SERVICE_UNAVAILABLE, self.to_string()),
            _ => (StatusCode::INTERNAL_SERVER_ERROR, self.to_string()),
        };

        let body = Json(json!({
            "error": error_message,
            "status": status.as_u16(),
        }));

        (status, body).into_response()
    }
}

pub type Result<T> = std::result::Result<T, ProcessorError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_display() {
        let err = ProcessorError::ParsingError("test error".to_string());
        assert_eq!(err.to_string(), "File parsing error: test error");
    }

    #[test]
    fn test_error_status_codes() {
        let err = ProcessorError::InvalidRequest("bad request".to_string());
        let response = err.into_response();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);

        let err = ProcessorError::JobNotFound("job_123".to_string());
        let response = err.into_response();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);

        let err = ProcessorError::StorageError("db down".to_string());
        let response = err.into_response();
        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    }
}
