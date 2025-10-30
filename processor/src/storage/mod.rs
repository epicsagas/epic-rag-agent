// Storage module for Elasticsearch and Qdrant
// TODO: Implement storage clients

use crate::models::{ProcessedDocument, Result};
use async_trait::async_trait;

#[async_trait]
pub trait Storage: Send + Sync {
    async fn store_document(&self, doc: &ProcessedDocument) -> Result<String>;
    async fn batch_store(&self, docs: Vec<ProcessedDocument>) -> Result<Vec<String>>;
    async fn delete_document(&self, document_id: &str) -> Result<()>;
}
