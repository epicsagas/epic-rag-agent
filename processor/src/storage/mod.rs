// Storage module for Elasticsearch and Qdrant

pub mod elasticsearch;
pub mod manager;
pub mod qdrant;

use crate::models::{Document, Result, TextChunk};
use async_trait::async_trait;

pub use elasticsearch::ElasticsearchStorage;
pub use manager::StorageManager;
pub use qdrant::QdrantStorage;

/// Trait for storage backends
#[async_trait]
pub trait Storage: Send + Sync {
    /// Store text chunks for a document
    async fn store_chunks(&self, chunks: Vec<TextChunk>, document: &Document) -> Result<()>;

    /// Store text chunks with embeddings (for vector stores)
    async fn store_chunks_with_embeddings(
        &self,
        chunks: Vec<TextChunk>,
        _embeddings: Vec<Vec<f32>>,
        document: &Document,
    ) -> Result<()> {
        // Default implementation just calls store_chunks
        self.store_chunks(chunks, document).await
    }

    /// Delete all chunks for a document
    async fn delete_document(&self, document_id: &str) -> Result<()>;

    /// Search for chunks by text query
    async fn search(&self, _query: &str, _limit: usize) -> Result<Vec<TextChunk>>;

    /// Search for chunks by vector (for vector stores)
    async fn vector_search(
        &self,
        _query_embedding: Vec<f32>,
        _limit: usize,
    ) -> Result<Vec<TextChunk>> {
        // Default implementation returns empty
        Ok(Vec::new())
    }

    /// Health check for storage backend
    async fn health_check(&self) -> Result<bool>;
}
