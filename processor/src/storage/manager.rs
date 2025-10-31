use crate::metrics::{
    MetricsTimer, STORAGE_ERRORS_TOTAL, STORAGE_OPERATIONS_TOTAL,
    STORAGE_OPERATION_DURATION_SECONDS,
};
use crate::models::{Document, ProcessorError, Result, TextChunk};
use crate::storage::{ElasticsearchStorage, QdrantStorage, Storage};
use std::sync::Arc;

/// Storage manager that coordinates Elasticsearch and Qdrant
pub struct StorageManager {
    elasticsearch: Arc<ElasticsearchStorage>,
    qdrant: Arc<QdrantStorage>,
}

impl StorageManager {
    /// Create new storage manager
    pub fn new(
        elasticsearch: Arc<ElasticsearchStorage>,
        qdrant: Arc<QdrantStorage>,
    ) -> Self {
        Self {
            elasticsearch,
            qdrant,
        }
    }

    /// Store chunks with embeddings to both ES and Qdrant
    pub async fn store_all(
        &self,
        chunks: Vec<TextChunk>,
        embeddings: Vec<Vec<f32>>,
        document: &Document,
    ) -> Result<()> {
        if chunks.is_empty() || embeddings.is_empty() {
            return Ok(());
        }

        if chunks.len() != embeddings.len() {
            return Err(ProcessorError::StorageError(format!(
                "Chunk count ({}) doesn't match embedding count ({})",
                chunks.len(),
                embeddings.len()
            )));
        }

        // Store to Elasticsearch (BM25 text search)
        let es_timer = MetricsTimer::new();
        STORAGE_OPERATIONS_TOTAL
            .with_label_values(&["elasticsearch", "store"])
            .inc();

        let es_result = self
            .elasticsearch
            .store_chunks(chunks.clone(), document)
            .await;

        match es_result {
            Ok(_) => {
                STORAGE_OPERATION_DURATION_SECONDS
                    .with_label_values(&["elasticsearch", "store"])
                    .observe(es_timer.observe_duration());
            }
            Err(e) => {
                STORAGE_ERRORS_TOTAL
                    .with_label_values(&["elasticsearch", "store", "storage_error"])
                    .inc();
                tracing::error!("Failed to store to Elasticsearch: {}", e);
                return Err(e);
            }
        }

        // Store to Qdrant (vector similarity search)
        let qdrant_timer = MetricsTimer::new();
        STORAGE_OPERATIONS_TOTAL
            .with_label_values(&["qdrant", "store"])
            .inc();

        let qdrant_result = self
            .qdrant
            .store_chunks_with_embeddings(chunks.clone(), embeddings, document)
            .await;

        match qdrant_result {
            Ok(_) => {
                STORAGE_OPERATION_DURATION_SECONDS
                    .with_label_values(&["qdrant", "store"])
                    .observe(qdrant_timer.observe_duration());
            }
            Err(e) => {
                STORAGE_ERRORS_TOTAL
                    .with_label_values(&["qdrant", "store", "storage_error"])
                    .inc();
                tracing::error!("Failed to store to Qdrant: {}", e);
                // Rollback ES if Qdrant fails
                if let Err(rollback_err) = self.elasticsearch.delete_document(&document.id).await {
                    tracing::error!("Failed to rollback Elasticsearch: {}", rollback_err);
                }
                return Err(e);
            }
        }

        tracing::info!(
            "Successfully stored {} chunks for document {}",
            chunks.len(),
            document.id
        );

        Ok(())
    }

    /// Delete document from both ES and Qdrant
    pub async fn delete_all(&self, document_id: &str) -> Result<()> {
        let mut errors = Vec::new();

        // Delete from Elasticsearch
        let es_timer = MetricsTimer::new();
        STORAGE_OPERATIONS_TOTAL
            .with_label_values(&["elasticsearch", "delete"])
            .inc();

        match self.elasticsearch.delete_document(document_id).await {
            Ok(_) => {
                STORAGE_OPERATION_DURATION_SECONDS
                    .with_label_values(&["elasticsearch", "delete"])
                    .observe(es_timer.observe_duration());
            }
            Err(e) => {
                STORAGE_ERRORS_TOTAL
                    .with_label_values(&["elasticsearch", "delete", "storage_error"])
                    .inc();
                tracing::error!("Failed to delete from Elasticsearch: {}", e);
                errors.push(format!("ES: {}", e));
            }
        }

        // Delete from Qdrant
        let qdrant_timer = MetricsTimer::new();
        STORAGE_OPERATIONS_TOTAL
            .with_label_values(&["qdrant", "delete"])
            .inc();

        match self.qdrant.delete_document(document_id).await {
            Ok(_) => {
                STORAGE_OPERATION_DURATION_SECONDS
                    .with_label_values(&["qdrant", "delete"])
                    .observe(qdrant_timer.observe_duration());
            }
            Err(e) => {
                STORAGE_ERRORS_TOTAL
                    .with_label_values(&["qdrant", "delete", "storage_error"])
                    .inc();
                tracing::error!("Failed to delete from Qdrant: {}", e);
                errors.push(format!("Qdrant: {}", e));
            }
        }

        if !errors.is_empty() {
            return Err(ProcessorError::StorageError(format!(
                "Delete failed: {}",
                errors.join(", ")
            )));
        }

        tracing::info!("Successfully deleted document {}", document_id);
        Ok(())
    }

    /// Hybrid search combining BM25 and vector similarity
    pub async fn hybrid_search(
        &self,
        query: &str,
        query_embedding: Vec<f32>,
        limit: usize,
    ) -> Result<Vec<TextChunk>> {
        // Record search operations
        STORAGE_OPERATIONS_TOTAL
            .with_label_values(&["elasticsearch", "search"])
            .inc();
        STORAGE_OPERATIONS_TOTAL
            .with_label_values(&["qdrant", "search"])
            .inc();

        let timer = MetricsTimer::new();

        // Execute searches in parallel
        let (es_results, qdrant_results) = tokio::join!(
            self.elasticsearch.search(query, limit),
            self.qdrant.vector_search(query_embedding, limit)
        );

        let mut es_chunks = es_results?;
        let mut qdrant_chunks = qdrant_results?;

        // Simple merge strategy: interleave results
        // In production, you'd use Reciprocal Rank Fusion (RRF) or similar
        let mut merged = Vec::new();
        let max_len = es_chunks.len().max(qdrant_chunks.len());

        for i in 0..max_len {
            if i < es_chunks.len() {
                merged.push(es_chunks.remove(0));
            }
            if i < qdrant_chunks.len() {
                merged.push(qdrant_chunks.remove(0));
            }
        }

        // Deduplicate by chunk ID and limit results
        merged.sort_by(|a, b| a.id.cmp(&b.id));
        merged.dedup_by(|a, b| a.id == b.id);
        merged.truncate(limit);

        // Record search duration
        let duration = timer.observe_duration();
        STORAGE_OPERATION_DURATION_SECONDS
            .with_label_values(&["elasticsearch", "search"])
            .observe(duration);
        STORAGE_OPERATION_DURATION_SECONDS
            .with_label_values(&["qdrant", "search"])
            .observe(duration);

        Ok(merged)
    }

    /// Health check for both storage backends
    pub async fn health_check(&self) -> Result<StorageHealth> {
        let (es_health, qdrant_health) = tokio::join!(
            self.elasticsearch.health_check(),
            self.qdrant.health_check()
        );

        Ok(StorageHealth {
            elasticsearch_healthy: es_health.unwrap_or(false),
            qdrant_healthy: qdrant_health.unwrap_or(false),
        })
    }

    /// Get references to individual storage backends
    pub fn elasticsearch(&self) -> &Arc<ElasticsearchStorage> {
        &self.elasticsearch
    }

    pub fn qdrant(&self) -> &Arc<QdrantStorage> {
        &self.qdrant
    }
}

/// Storage health status
#[derive(Debug, Clone)]
pub struct StorageHealth {
    pub elasticsearch_healthy: bool,
    pub qdrant_healthy: bool,
}

impl StorageHealth {
    pub fn is_healthy(&self) -> bool {
        self.elasticsearch_healthy && self.qdrant_healthy
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_storage_health() {
        let health = StorageHealth {
            elasticsearch_healthy: true,
            qdrant_healthy: true,
        };
        assert!(health.is_healthy());

        let health = StorageHealth {
            elasticsearch_healthy: true,
            qdrant_healthy: false,
        };
        assert!(!health.is_healthy());

        let health = StorageHealth {
            elasticsearch_healthy: false,
            qdrant_healthy: true,
        };
        assert!(!health.is_healthy());
    }

    // Note: Integration tests with actual storage backends should be in a separate
    // integration test suite
}
