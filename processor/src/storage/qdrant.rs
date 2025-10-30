use crate::models::{Document, ProcessorError, Result, TextChunk};
use crate::storage::Storage;
use async_trait::async_trait;
use qdrant_client::prelude::*;
use qdrant_client::qdrant::vectors_config::Config;
use qdrant_client::qdrant::{
    CreateCollection, Distance, PointStruct, VectorParams, VectorsConfig,
    SearchPointsBuilder, WithPayloadSelector,
};
use std::collections::HashMap;

/// Qdrant storage for vector similarity search
pub struct QdrantStorage {
    client: QdrantClient,
    collection_name: String,
    embedding_dimension: usize,
    batch_size: usize,
}

impl QdrantStorage {
    /// Create new Qdrant storage
    pub async fn new(
        url: String,
        collection_name: String,
        embedding_dimension: usize,
        batch_size: Option<usize>,
    ) -> Result<Self> {
        let client = QdrantClient::from_url(&url)
            .build()
            .map_err(|e| ProcessorError::StorageError(format!("Failed to create Qdrant client: {}", e)))?;

        let storage = Self {
            client,
            collection_name,
            embedding_dimension,
            batch_size: batch_size.unwrap_or(100),
        };

        // Ensure collection exists
        storage.ensure_collection().await?;

        Ok(storage)
    }

    /// Ensure collection exists with proper configuration
    async fn ensure_collection(&self) -> Result<()> {
        let collections = self
            .client
            .list_collections()
            .await
            .map_err(|e| ProcessorError::StorageError(format!("Failed to list collections: {}", e)))?;

        let exists = collections
            .collections
            .iter()
            .any(|c| c.name == self.collection_name);

        if !exists {
            tracing::info!("Creating Qdrant collection: {}", self.collection_name);

            self.client
                .create_collection(&CreateCollection {
                    collection_name: self.collection_name.clone(),
                    vectors_config: Some(VectorsConfig {
                        config: Some(Config::Params(VectorParams {
                            size: self.embedding_dimension as u64,
                            distance: Distance::Cosine.into(),
                            ..Default::default()
                        })),
                    }),
                    ..Default::default()
                })
                .await
                .map_err(|e| ProcessorError::StorageError(format!("Failed to create collection: {}", e)))?;

            tracing::info!("Qdrant collection created successfully");
        }

        Ok(())
    }

    /// Build point for vector storage
    fn build_point(
        &self,
        chunk: &TextChunk,
        embedding: Vec<f32>,
        document: &Document,
    ) -> PointStruct {
        let mut payload = HashMap::new();
        payload.insert("chunk_id".to_string(), chunk.id.clone().into());
        payload.insert("document_id".to_string(), chunk.document_id.clone().into());
        payload.insert("content".to_string(), chunk.content.clone().into());
        payload.insert("chunk_index".to_string(), (chunk.chunk_index as i64).into());
        payload.insert("token_count".to_string(), (chunk.token_count as i64).into());
        payload.insert("filename".to_string(), document.filename.clone().into());
        payload.insert(
            "file_type".to_string(),
            format!("{:?}", document.file_type).into(),
        );
        payload.insert(
            "created_at".to_string(),
            chrono::Utc::now().to_rfc3339().into(),
        );
        payload.insert("start_char".to_string(), (chunk.metadata.start_char as i64).into());
        payload.insert("end_char".to_string(), (chunk.metadata.end_char as i64).into());
        if let Some(page) = chunk.metadata.page_number {
            payload.insert("page_number".to_string(), (page as i64).into());
        }

        // Add metadata
        if let Some(title) = &document.metadata.title {
            payload.insert("title".to_string(), title.clone().into());
        }
        if let Some(author) = &document.metadata.author {
            payload.insert("author".to_string(), author.clone().into());
        }

        PointStruct::new(
            chunk.id.clone(),
            embedding,
            payload,
        )
    }
}

#[async_trait]
impl Storage for QdrantStorage {
    async fn store_chunks(&self, chunks: Vec<TextChunk>, document: &Document) -> Result<()> {
        if chunks.is_empty() {
            return Ok(());
        }

        // Note: This assumes embeddings are already attached to chunks
        // In practice, you'd need to pass embeddings separately or have them in chunks
        // For now, this is a placeholder structure
        tracing::warn!(
            "Qdrant storage requires embeddings; store_chunks needs refactoring to accept embeddings"
        );

        Ok(())
    }

    async fn store_chunks_with_embeddings(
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

        // Process in batches
        for (chunk_batch, embedding_batch) in chunks
            .chunks(self.batch_size)
            .zip(embeddings.chunks(self.batch_size))
        {
            let points: Vec<PointStruct> = chunk_batch
                .iter()
                .zip(embedding_batch.iter())
                .map(|(chunk, embedding)| {
                    self.build_point(chunk, embedding.clone(), document)
                })
                .collect();

            self.client
                .upsert_points(&self.collection_name, None, points, None)
                .await
                .map_err(|e| {
                    ProcessorError::StorageError(format!("Failed to upsert points: {}", e))
                })?;
        }

        tracing::info!("Stored {} chunks to Qdrant", chunks.len());
        Ok(())
    }

    async fn delete_document(&self, document_id: &str) -> Result<()> {
        use qdrant_client::qdrant::{Condition, Filter};

        let filter = Filter::must([Condition::matches(
            "document_id",
            document_id.to_string(),
        )]);

        self.client
            .delete_points(&self.collection_name, None, &filter.into(), None)
            .await
            .map_err(|e| ProcessorError::StorageError(format!("Delete failed: {}", e)))?;

        tracing::info!("Deleted chunks for document {} from Qdrant", document_id);
        Ok(())
    }

    async fn search(&self, query: &str, limit: usize) -> Result<Vec<TextChunk>> {
        // Note: Vector search requires a query embedding, not raw text
        // This is a placeholder; actual implementation needs query embedding
        tracing::warn!("Qdrant search requires query embedding; method needs refactoring");
        Ok(Vec::new())
    }

    async fn vector_search(&self, query_embedding: Vec<f32>, limit: usize) -> Result<Vec<TextChunk>> {
        let search_result = self
            .client
            .search_points(
                &SearchPointsBuilder::new(&self.collection_name, query_embedding, limit as u64)
                    .with_payload::<bool>(true)
                    .build()
            )
            .await
            .map_err(|e| ProcessorError::StorageError(format!("Vector search failed: {}", e)))?;

        let mut chunks = Vec::new();
        for scored_point in search_result.result {
            let payload = scored_point.payload;

            // Extract chunk data from payload
            let chunk_id = payload
                .get("chunk_id")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
                .unwrap_or_default();
            let document_id = payload
                .get("document_id")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
                .unwrap_or_default();
            let content = payload
                .get("content")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
                .unwrap_or_default();
            let chunk_index = payload
                .get("chunk_index")
                .and_then(|v| v.as_integer())
                .unwrap_or(0) as usize;
            let token_count = payload
                .get("token_count")
                .and_then(|v| v.as_integer())
                .unwrap_or(0) as usize;

            let mut chunk = TextChunk::new(document_id, content, chunk_index, token_count);
            chunk.id = chunk_id;
            chunks.push(chunk);
        }

        Ok(chunks)
    }

    async fn health_check(&self) -> Result<bool> {
        match self.client.health_check().await {
            Ok(_) => Ok(true),
            Err(e) => {
                tracing::error!("Qdrant health check failed: {}", e);
                Ok(false)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_point() {
        let chunk = TextChunk::new("doc_1".to_string(), "Test content".to_string(), 0, 10);
        let document = Document::new(
            "test.txt".to_string(),
            "Test content".to_string(),
            crate::models::FileType::Text,
        );
        let embedding = vec![0.1, 0.2, 0.3];

        let storage = QdrantStorage {
            client: unsafe { std::mem::zeroed() }, // Placeholder for test
            collection_name: "test_collection".to_string(),
            embedding_dimension: 1536,
            batch_size: 100,
        };

        let point = storage.build_point(&chunk, embedding.clone(), &document);

        assert_eq!(point.id.unwrap().uuid.unwrap(), chunk.id);
        assert_eq!(point.vectors.unwrap().vectors_options.unwrap(), embedding);
        assert!(point.payload.contains_key("chunk_id"));
        assert!(point.payload.contains_key("document_id"));
        assert!(point.payload.contains_key("content"));
    }

    // Note: Integration tests with actual Qdrant should be in a separate
    // integration test suite with proper Qdrant instance setup
}
