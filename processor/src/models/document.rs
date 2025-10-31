use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

/// Core document structure after parsing
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Document {
    pub id: String,
    pub filename: String,
    pub content: String,
    pub metadata: DocumentMetadata,
    pub file_type: FileType,
}

impl Document {
    pub fn new(filename: String, content: String, file_type: FileType) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            filename,
            content,
            metadata: DocumentMetadata::default(),
            file_type,
        }
    }
}

/// Document metadata
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DocumentMetadata {
    pub title: Option<String>,
    pub author: Option<String>,
    pub created_at: Option<DateTime<Utc>>,
    pub tags: Vec<String>,
    pub custom: HashMap<String, String>,
}

/// Supported file types
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum FileType {
    Pdf,
    Docx,
    Text,
    Markdown,
}

impl FileType {
    pub fn from_extension(ext: &str) -> Option<Self> {
        match ext.to_lowercase().as_str() {
            "pdf" => Some(Self::Pdf),
            "docx" => Some(Self::Docx),
            "txt" => Some(Self::Text),
            "md" | "markdown" => Some(Self::Markdown),
            _ => None,
        }
    }

    pub fn from_filename(filename: &str) -> Option<Self> {
        let ext = filename.rsplit('.').next()?;
        Self::from_extension(ext)
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pdf => "pdf",
            Self::Docx => "docx",
            Self::Text => "text",
            Self::Markdown => "markdown",
        }
    }
}

/// Text chunk with metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextChunk {
    pub id: String,
    pub document_id: String,
    pub content: String,
    pub chunk_index: usize,
    pub token_count: usize,
    pub metadata: ChunkMetadata,
}

impl TextChunk {
    pub fn new(
        document_id: String,
        content: String,
        chunk_index: usize,
        token_count: usize,
    ) -> Self {
        Self {
            id: format!("{}_{}", document_id, chunk_index),
            document_id,
            content,
            chunk_index,
            token_count,
            metadata: ChunkMetadata::default(),
        }
    }
}

/// Chunk metadata
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ChunkMetadata {
    pub start_char: usize,
    pub end_char: usize,
    pub page_number: Option<usize>,
}

/// Processed document ready for storage
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessedDocument {
    pub document_id: String,
    pub chunks: Vec<ProcessedChunk>,
    pub metadata: DocumentMetadata,
}

/// Processed chunk with embedding
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessedChunk {
    pub chunk_id: String,
    pub text: String,
    pub embedding: Vec<f32>,
    pub metadata: ChunkMetadata,
    pub token_count: usize,
}

/// Processing job status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessingJob {
    pub job_id: String,
    pub document_id: String,
    pub status: JobStatus,
    pub progress: ProcessingProgress,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub error_message: Option<String>,
}

impl ProcessingJob {
    pub fn new(document_id: String) -> Self {
        let now = Utc::now();
        Self {
            job_id: Uuid::new_v4().to_string(),
            document_id,
            status: JobStatus::Queued,
            progress: ProcessingProgress::default(),
            created_at: now,
            updated_at: now,
            error_message: None,
        }
    }

    pub fn update_status(&mut self, status: JobStatus) {
        self.status = status;
        self.updated_at = Utc::now();
    }

    pub fn set_error(&mut self, error: String) {
        self.status = JobStatus::Failed;
        self.error_message = Some(error);
        self.updated_at = Utc::now();
    }
}

/// Job status
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum JobStatus {
    Queued,
    Processing,
    Completed,
    Failed,
}

/// Processing progress
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProcessingProgress {
    pub chunks_created: usize,
    pub chunks_embedded: usize,
    pub chunks_indexed: usize,
    pub total_chunks: usize,
}

impl ProcessingProgress {
    pub fn percentage(&self) -> f32 {
        if self.total_chunks == 0 {
            return 0.0;
        }
        (self.chunks_indexed as f32 / self.total_chunks as f32) * 100.0
    }
}

/// Chunking strategy
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ChunkingStrategy {
    Semantic,
    FixedSize,
    SlidingWindow,
}

/// Chunking configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChunkConfig {
    pub max_tokens: usize,
    pub overlap: usize,
    pub preserve_sentences: bool,
}

impl Default for ChunkConfig {
    fn default() -> Self {
        Self {
            max_tokens: 512,
            overlap: 50,
            preserve_sentences: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_file_type_from_extension() {
        assert_eq!(FileType::from_extension("pdf"), Some(FileType::Pdf));
        assert_eq!(FileType::from_extension("PDF"), Some(FileType::Pdf));
        assert_eq!(FileType::from_extension("docx"), Some(FileType::Docx));
        assert_eq!(FileType::from_extension("txt"), Some(FileType::Text));
        assert_eq!(FileType::from_extension("md"), Some(FileType::Markdown));
        assert_eq!(FileType::from_extension("unknown"), None);
    }

    #[test]
    fn test_file_type_from_filename() {
        assert_eq!(
            FileType::from_filename("document.pdf"),
            Some(FileType::Pdf)
        );
        assert_eq!(
            FileType::from_filename("report.DOCX"),
            Some(FileType::Docx)
        );
        assert_eq!(FileType::from_filename("notes.txt"), Some(FileType::Text));
        assert_eq!(
            FileType::from_filename("readme.md"),
            Some(FileType::Markdown)
        );
    }

    #[test]
    fn test_document_creation() {
        let doc = Document::new(
            "test.pdf".to_string(),
            "content".to_string(),
            FileType::Pdf,
        );
        assert_eq!(doc.filename, "test.pdf");
        assert_eq!(doc.content, "content");
        assert_eq!(doc.file_type, FileType::Pdf);
        assert!(!doc.id.is_empty());
    }

    #[test]
    fn test_text_chunk_creation() {
        let chunk = TextChunk::new(
            "doc_123".to_string(),
            "chunk content".to_string(),
            0,
            100,
        );
        assert_eq!(chunk.document_id, "doc_123");
        assert_eq!(chunk.content, "chunk content");
        assert_eq!(chunk.chunk_index, 0);
        assert_eq!(chunk.token_count, 100);
        assert_eq!(chunk.id, "doc_123_0");
    }

    #[test]
    fn test_processing_job_lifecycle() {
        let mut job = ProcessingJob::new("doc_123".to_string());
        assert_eq!(job.status, JobStatus::Queued);
        assert_eq!(job.document_id, "doc_123");

        job.update_status(JobStatus::Processing);
        assert_eq!(job.status, JobStatus::Processing);

        job.set_error("Test error".to_string());
        assert_eq!(job.status, JobStatus::Failed);
        assert_eq!(job.error_message, Some("Test error".to_string()));
    }

    #[test]
    fn test_processing_progress_percentage() {
        let mut progress = ProcessingProgress::default();
        assert_eq!(progress.percentage(), 0.0);

        progress.total_chunks = 10;
        progress.chunks_indexed = 5;
        assert_eq!(progress.percentage(), 50.0);

        progress.chunks_indexed = 10;
        assert_eq!(progress.percentage(), 100.0);
    }
}
