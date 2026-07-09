use crate::embedder::Embedder;
use crate::metrics::{
    MetricsTimer, EMBEDDINGS_GENERATED_TOTAL, EMBEDDING_GENERATION_DURATION_SECONDS,
    OPENAI_API_CALLS_TOTAL, OPENAI_API_DURATION_SECONDS, OPENAI_API_ERRORS_TOTAL,
};
use crate::models::{ProcessorError, Result};
use async_trait::async_trait;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// OpenAI embedder using text-embedding-3-small model
pub struct OpenAIEmbedder {
    client: Client,
    api_key: String,
    model: String,
    batch_size: usize,
    max_retries: u32,
}

#[derive(Debug, Serialize)]
struct EmbeddingRequest {
    input: Vec<String>,
    model: String,
}

#[derive(Debug, Deserialize)]
struct EmbeddingResponse {
    data: Vec<EmbeddingData>,
}

#[derive(Debug, Deserialize)]
struct EmbeddingData {
    embedding: Vec<f32>,
}

impl OpenAIEmbedder {
    /// Create new OpenAI embedder
    pub fn new(api_key: String, model: Option<String>, batch_size: Option<usize>) -> Result<Self> {
        if api_key.is_empty() {
            return Err(ProcessorError::ConfigError(
                "OpenAI API key is required".to_string(),
            ));
        }

        let client = Client::builder()
            .timeout(Duration::from_secs(60))
            .pool_max_idle_per_host(10)
            .build()
            .map_err(|e| {
                ProcessorError::EmbeddingError(format!("Failed to create HTTP client: {}", e))
            })?;

        Ok(Self {
            client,
            api_key,
            model: model.unwrap_or_else(|| "text-embedding-3-small".to_string()),
            batch_size: batch_size.unwrap_or(100),
            max_retries: 3,
        })
    }

    /// Create embeddings via OpenAI API
    async fn create_embeddings(&self, texts: Vec<String>) -> Result<Vec<Vec<f32>>> {
        let timer = MetricsTimer::new();
        let text_count = texts.len();

        let request = EmbeddingRequest {
            input: texts.clone(),
            model: self.model.clone(),
        };

        let mut retries = 0;
        let mut delay = Duration::from_millis(1000);

        loop {
            // Record API call
            OPENAI_API_CALLS_TOTAL
                .with_label_values(&["embeddings", &self.model])
                .inc();

            match self
                .client
                .post("https://api.openai.com/v1/embeddings")
                .header("Authorization", format!("Bearer {}", self.api_key))
                .header("Content-Type", "application/json")
                .json(&request)
                .send()
                .await
            {
                Ok(response) => {
                    if response.status().is_success() {
                        let embedding_response: EmbeddingResponse =
                            response.json().await.map_err(|e| {
                                OPENAI_API_ERRORS_TOTAL
                                    .with_label_values(&["embeddings", "parse_error"])
                                    .inc();
                                ProcessorError::EmbeddingError(format!(
                                    "Failed to parse response: {}",
                                    e
                                ))
                            })?;

                        let embeddings: Vec<Vec<f32>> = embedding_response
                            .data
                            .into_iter()
                            .map(|d| d.embedding)
                            .collect();

                        if embeddings.len() != texts.len() {
                            OPENAI_API_ERRORS_TOTAL
                                .with_label_values(&["embeddings", "count_mismatch"])
                                .inc();
                            return Err(ProcessorError::EmbeddingError(format!(
                                "Expected {} embeddings, got {}",
                                texts.len(),
                                embeddings.len()
                            )));
                        }

                        // Record success metrics
                        OPENAI_API_DURATION_SECONDS
                            .with_label_values(&["embeddings", &self.model])
                            .observe(timer.observe_duration());
                        EMBEDDINGS_GENERATED_TOTAL
                            .with_label_values(&[&self.model])
                            .inc_by(text_count as f64);

                        return Ok(embeddings);
                    } else if response.status().as_u16() == 429 && retries < self.max_retries {
                        // Rate limited, retry with exponential backoff
                        OPENAI_API_ERRORS_TOTAL
                            .with_label_values(&["embeddings", "rate_limit"])
                            .inc();
                        tracing::warn!("Rate limited by OpenAI API, retrying in {:?}", delay);
                        tokio::time::sleep(delay).await;
                        retries += 1;
                        delay *= 2;
                        continue;
                    } else {
                        let status = response.status();
                        let error_text = response
                            .text()
                            .await
                            .unwrap_or_else(|_| "Unknown error".to_string());
                        OPENAI_API_ERRORS_TOTAL
                            .with_label_values(&["embeddings", "api_error"])
                            .inc();
                        return Err(ProcessorError::EmbeddingError(format!(
                            "OpenAI API error ({}): {}",
                            status, error_text
                        )));
                    }
                }
                Err(e) if retries < self.max_retries => {
                    OPENAI_API_ERRORS_TOTAL
                        .with_label_values(&["embeddings", "network_error"])
                        .inc();
                    tracing::warn!(
                        "Network error calling OpenAI API, retrying in {:?}: {}",
                        delay,
                        e
                    );
                    tokio::time::sleep(delay).await;
                    retries += 1;
                    delay *= 2;
                    continue;
                }
                Err(e) => {
                    OPENAI_API_ERRORS_TOTAL
                        .with_label_values(&["embeddings", "network_error"])
                        .inc();
                    return Err(ProcessorError::EmbeddingError(format!(
                        "Failed to call OpenAI API after {} retries: {}",
                        self.max_retries, e
                    )));
                }
            }
        }
    }
}

#[async_trait]
impl Embedder for OpenAIEmbedder {
    async fn embed(&self, texts: Vec<String>) -> Result<Vec<Vec<f32>>> {
        if texts.is_empty() {
            return Ok(Vec::new());
        }

        let timer = MetricsTimer::new();

        // Process in batches to respect API limits
        let mut all_embeddings = Vec::new();

        for chunk in texts.chunks(self.batch_size) {
            let batch_texts = chunk.to_vec();
            let embeddings = self.create_embeddings(batch_texts).await?;
            all_embeddings.extend(embeddings);
        }

        // Record overall embedding generation time
        EMBEDDING_GENERATION_DURATION_SECONDS
            .with_label_values(&[&self.model])
            .observe(timer.observe_duration());

        Ok(all_embeddings)
    }

    async fn embed_single(&self, text: String) -> Result<Vec<f32>> {
        let embeddings = self.create_embeddings(vec![text]).await?;
        embeddings
            .into_iter()
            .next()
            .ok_or_else(|| ProcessorError::EmbeddingError("No embedding returned".to_string()))
    }

    fn embedding_dimension(&self) -> usize {
        // text-embedding-3-small produces 1536-dimensional vectors
        1536
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_embedder_creation() {
        let result = OpenAIEmbedder::new("test_key".to_string(), None, None);
        assert!(result.is_ok());

        let embedder = result.unwrap();
        assert_eq!(embedder.model, "text-embedding-3-small");
        assert_eq!(embedder.batch_size, 100);
    }

    #[test]
    fn test_embedder_empty_api_key() {
        let result = OpenAIEmbedder::new("".to_string(), None, None);
        assert!(result.is_err());
    }

    #[test]
    fn test_embedder_custom_config() {
        let result = OpenAIEmbedder::new(
            "test_key".to_string(),
            Some("text-embedding-3-large".to_string()),
            Some(50),
        );
        assert!(result.is_ok());

        let embedder = result.unwrap();
        assert_eq!(embedder.model, "text-embedding-3-large");
        assert_eq!(embedder.batch_size, 50);
    }

    #[test]
    fn test_embedding_dimension() {
        let embedder = OpenAIEmbedder::new("test_key".to_string(), None, None).unwrap();
        assert_eq!(embedder.embedding_dimension(), 1536);
    }

    #[tokio::test]
    async fn test_embed_empty_texts() {
        let embedder = OpenAIEmbedder::new("test_key".to_string(), None, None).unwrap();
        let result = embedder.embed(Vec::new()).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 0);
    }

    // Note: Integration tests with actual OpenAI API calls should be in a separate
    // integration test suite with proper API key management
}
