// Embedding generation module

pub mod openai;

use crate::models::Result;
use async_trait::async_trait;

pub use openai::OpenAIEmbedder;

/// Trait for text embedding generation
#[async_trait]
pub trait Embedder: Send + Sync {
    /// Generate embeddings for multiple texts
    async fn embed(&self, texts: Vec<String>) -> Result<Vec<Vec<f32>>>;

    /// Generate embedding for a single text
    async fn embed_single(&self, text: String) -> Result<Vec<f32>>;

    /// Get the dimension of embeddings produced
    fn embedding_dimension(&self) -> usize;
}
