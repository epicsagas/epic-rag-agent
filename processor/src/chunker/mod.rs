// Text chunking module
// TODO: Implement semantic, fixed-size, and sliding window chunkers

use crate::models::{ChunkConfig, Result, TextChunk};

pub trait Chunker: Send + Sync {
    fn chunk(&self, text: &str, document_id: &str, config: &ChunkConfig) -> Result<Vec<TextChunk>>;
}
