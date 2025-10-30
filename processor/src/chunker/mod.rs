// Text chunking module

pub mod fixed_size;
pub mod semantic;
pub mod sliding_window;
pub mod tokenizer;

use crate::models::{ChunkConfig, ChunkingStrategy, Result, TextChunk};

pub use fixed_size::FixedSizeChunker;
pub use semantic::SemanticChunker;
pub use sliding_window::SlidingWindowChunker;
pub use tokenizer::Tokenizer;

pub trait Chunker: Send + Sync {
    fn chunk(&self, text: &str, document_id: &str, config: &ChunkConfig) -> Result<Vec<TextChunk>>;
}

/// Factory for creating chunkers
pub struct ChunkerFactory;

impl ChunkerFactory {
    /// Create a chunker based on strategy
    pub fn create(strategy: ChunkingStrategy) -> Result<Box<dyn Chunker>> {
        match strategy {
            ChunkingStrategy::Semantic => Ok(Box::new(SemanticChunker::new()?)),
            ChunkingStrategy::FixedSize => Ok(Box::new(FixedSizeChunker::new()?)),
            ChunkingStrategy::SlidingWindow => Ok(Box::new(SlidingWindowChunker::new()?)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_semantic_chunker() {
        let result = ChunkerFactory::create(ChunkingStrategy::Semantic);
        assert!(result.is_ok());
    }

    #[test]
    fn test_create_fixed_size_chunker() {
        let result = ChunkerFactory::create(ChunkingStrategy::FixedSize);
        assert!(result.is_ok());
    }

    #[test]
    fn test_create_sliding_window_chunker() {
        let result = ChunkerFactory::create(ChunkingStrategy::SlidingWindow);
        assert!(result.is_ok());
    }

    #[test]
    fn test_all_chunkers_work() {
        let text = "This is a test document.";
        let config = ChunkConfig::default();

        for strategy in [
            ChunkingStrategy::Semantic,
            ChunkingStrategy::FixedSize,
            ChunkingStrategy::SlidingWindow,
        ] {
            let chunker = ChunkerFactory::create(strategy).unwrap();
            let result = chunker.chunk(text, "doc_1", &config);
            assert!(result.is_ok());
            assert!(!result.unwrap().is_empty());
        }
    }
}
