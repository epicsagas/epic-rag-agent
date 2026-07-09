use crate::models::{Document, ProcessorError, Result, TextChunk};
use crate::storage::Storage;
use async_trait::async_trait;
use elasticsearch::{
    http::transport::Transport, BulkOperation, BulkParts, Elasticsearch, SearchParts,
};
use serde_json::{json, Value};

/// Elasticsearch storage for BM25 text search
pub struct ElasticsearchStorage {
    client: Elasticsearch,
    index_name: String,
    bulk_size: usize,
}

impl ElasticsearchStorage {
    /// Create new Elasticsearch storage
    pub async fn new(url: String, index_name: String, bulk_size: Option<usize>) -> Result<Self> {
        let transport = Transport::single_node(&url).map_err(|e| {
            ProcessorError::StorageError(format!("Failed to create ES transport: {}", e))
        })?;

        let client = Elasticsearch::new(transport);

        let storage = Self {
            client,
            index_name,
            bulk_size: bulk_size.unwrap_or(100),
        };

        // Ensure index exists
        storage.ensure_index().await?;

        Ok(storage)
    }

    /// Ensure index exists with proper mappings
    async fn ensure_index(&self) -> Result<()> {
        let exists = self
            .client
            .indices()
            .exists(elasticsearch::indices::IndicesExistsParts::Index(&[
                &self.index_name
            ]))
            .send()
            .await
            .map_err(|e| ProcessorError::StorageError(format!("Failed to check index: {}", e)))?
            .status_code()
            .is_success();

        if !exists {
            tracing::info!("Creating Elasticsearch index: {}", self.index_name);

            let mappings = json!({
                "mappings": {
                    "properties": {
                        "chunk_id": { "type": "keyword" },
                        "document_id": { "type": "keyword" },
                        "content": { "type": "text", "analyzer": "standard" },
                        "chunk_index": { "type": "integer" },
                        "token_count": { "type": "integer" },
                        "filename": { "type": "keyword" },
                        "file_type": { "type": "keyword" },
                        "created_at": { "type": "date" },
                        "metadata": { "type": "object", "enabled": true }
                    }
                }
            });

            self.client
                .indices()
                .create(elasticsearch::indices::IndicesCreateParts::Index(
                    &self.index_name,
                ))
                .body(mappings)
                .send()
                .await
                .map_err(|e| {
                    ProcessorError::StorageError(format!("Failed to create index: {}", e))
                })?;

            tracing::info!("Elasticsearch index created successfully");
        }

        Ok(())
    }

    /// Build document for indexing
    fn build_chunk_document(&self, chunk: &TextChunk, document: &Document) -> Value {
        json!({
            "chunk_id": chunk.id,
            "document_id": chunk.document_id,
            "content": chunk.content,
            "chunk_index": chunk.chunk_index,
            "token_count": chunk.token_count,
            "filename": document.filename,
            "file_type": format!("{:?}", document.file_type),
            "created_at": chrono::Utc::now().to_rfc3339(),
            "start_char": chunk.metadata.start_char,
            "end_char": chunk.metadata.end_char,
            "page_number": chunk.metadata.page_number,
            "metadata": {
                "title": document.metadata.title,
                "author": document.metadata.author,
                "created_at": document.metadata.created_at.map(|dt| dt.to_rfc3339())
            }
        })
    }
}

#[async_trait]
impl Storage for ElasticsearchStorage {
    async fn store_chunks(&self, chunks: Vec<TextChunk>, document: &Document) -> Result<()> {
        if chunks.is_empty() {
            return Ok(());
        }

        // Process in batches
        for batch in chunks.chunks(self.bulk_size) {
            let mut body: Vec<BulkOperation<Value>> = Vec::new();

            for chunk in batch {
                // Bulk API requires action/metadata line followed by document
                let doc = self.build_chunk_document(chunk, document);
                body.push(BulkOperation::index(doc).id(chunk.id.clone()).into());
            }

            let response = self
                .client
                .bulk(BulkParts::Index(&self.index_name))
                .body(body)
                .send()
                .await
                .map_err(|e| ProcessorError::StorageError(format!("Bulk index failed: {}", e)))?;

            let response_body = response.json::<Value>().await.map_err(|e| {
                ProcessorError::StorageError(format!("Failed to parse response: {}", e))
            })?;

            if let Some(errors) = response_body.get("errors") {
                if errors.as_bool() == Some(true) {
                    return Err(ProcessorError::StorageError(format!(
                        "Bulk indexing had errors: {:?}",
                        response_body.get("items")
                    )));
                }
            }
        }

        tracing::info!("Indexed {} chunks to Elasticsearch", chunks.len());
        Ok(())
    }

    async fn delete_document(&self, document_id: &str) -> Result<()> {
        let query = json!({
            "query": {
                "term": {
                    "document_id": document_id
                }
            }
        });

        let response = self
            .client
            .delete_by_query(elasticsearch::DeleteByQueryParts::Index(
                &[&self.index_name],
            ))
            .body(query)
            .send()
            .await
            .map_err(|e| ProcessorError::StorageError(format!("Delete failed: {}", e)))?;

        let response_body = response.json::<Value>().await.map_err(|e| {
            ProcessorError::StorageError(format!("Failed to parse response: {}", e))
        })?;

        let deleted = response_body
            .get("deleted")
            .and_then(|v| v.as_u64())
            .unwrap_or(0);

        tracing::info!("Deleted {} chunks for document {}", deleted, document_id);
        Ok(())
    }

    async fn search(&self, query: &str, limit: usize) -> Result<Vec<TextChunk>> {
        let search_body = json!({
            "query": {
                "match": {
                    "content": {
                        "query": query,
                        "operator": "or"
                    }
                }
            },
            "size": limit,
            "_source": ["chunk_id", "document_id", "content", "chunk_index", "token_count", "metadata"]
        });

        let response = self
            .client
            .search(SearchParts::Index(&[&self.index_name]))
            .body(search_body)
            .send()
            .await
            .map_err(|e| ProcessorError::StorageError(format!("Search failed: {}", e)))?;

        let response_body = response.json::<Value>().await.map_err(|e| {
            ProcessorError::StorageError(format!("Failed to parse response: {}", e))
        })?;

        let hits = response_body
            .get("hits")
            .and_then(|h| h.get("hits"))
            .and_then(|h| h.as_array())
            .ok_or_else(|| ProcessorError::StorageError("Invalid search response".to_string()))?;

        let mut chunks = Vec::new();
        for hit in hits {
            if let Some(source) = hit.get("_source") {
                // Reconstruct TextChunk from search result
                // Note: This is a simplified version; in production you'd want proper deserialization
                if let (Some(_id), Some(doc_id), Some(content), Some(index), Some(tokens)) = (
                    source.get("chunk_id").and_then(|v| v.as_str()),
                    source.get("document_id").and_then(|v| v.as_str()),
                    source.get("content").and_then(|v| v.as_str()),
                    source.get("chunk_index").and_then(|v| v.as_u64()),
                    source.get("token_count").and_then(|v| v.as_u64()),
                ) {
                    chunks.push(TextChunk::new(
                        doc_id.to_string(),
                        content.to_string(),
                        index as usize,
                        tokens as usize,
                    ));
                }
            }
        }

        Ok(chunks)
    }

    async fn health_check(&self) -> Result<bool> {
        match self.client.ping().send().await {
            Ok(response) => Ok(response.status_code().is_success()),
            Err(e) => {
                tracing::error!("Elasticsearch health check failed: {}", e);
                Ok(false)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_chunk_document() {
        // This test validates the document structure without requiring ES connection
        let chunk = TextChunk::new("doc_1".to_string(), "Test content".to_string(), 0, 10);
        let document = Document::new(
            "test.txt".to_string(),
            "Test content".to_string(),
            crate::models::FileType::Text,
        );

        let storage = ElasticsearchStorage {
            client: elasticsearch::Elasticsearch::new(
                elasticsearch::http::transport::Transport::single_node("http://localhost:9200")
                    .unwrap(),
            ),
            index_name: "test_index".to_string(),
            bulk_size: 100,
        };

        let doc = storage.build_chunk_document(&chunk, &document);

        assert!(doc.get("chunk_id").is_some());
        assert!(doc.get("document_id").is_some());
        assert_eq!(
            doc.get("content").and_then(|v| v.as_str()),
            Some("Test content")
        );
        assert_eq!(doc.get("chunk_index").and_then(|v| v.as_u64()), Some(0));
        assert_eq!(doc.get("token_count").and_then(|v| v.as_u64()), Some(10));
    }

    // Note: Integration tests with actual Elasticsearch should be in a separate
    // integration test suite with proper ES instance setup
}
