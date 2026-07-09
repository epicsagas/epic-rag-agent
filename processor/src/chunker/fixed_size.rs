use crate::chunker::{Chunker, Tokenizer};
use crate::models::{ChunkConfig, Result, TextChunk};

/// Fixed-size chunker that creates chunks of exactly max_tokens
pub struct FixedSizeChunker {
    tokenizer: Tokenizer,
}

impl FixedSizeChunker {
    pub fn new() -> Result<Self> {
        Ok(Self {
            tokenizer: Tokenizer::new()?,
        })
    }

    /// Split text into fixed-size token chunks
    fn split_by_tokens(&self, text: &str, max_tokens: usize, overlap: usize) -> Vec<String> {
        let tokens = self.tokenizer.encode(text);

        if tokens.len() <= max_tokens {
            return vec![text.to_string()];
        }

        let mut chunks = Vec::new();
        let mut start = 0;

        while start < tokens.len() {
            let end = (start + max_tokens).min(tokens.len());
            let chunk_tokens = &tokens[start..end];

            if let Ok(chunk_text) = self.tokenizer.decode(chunk_tokens) {
                chunks.push(chunk_text);
            }

            // Move forward by (max_tokens - overlap) to create overlap
            if overlap > 0 && end < tokens.len() {
                start += max_tokens.saturating_sub(overlap);
            } else {
                start = end;
            }
        }

        chunks
    }
}

impl Chunker for FixedSizeChunker {
    fn chunk(&self, text: &str, document_id: &str, config: &ChunkConfig) -> Result<Vec<TextChunk>> {
        if text.is_empty() {
            return Ok(Vec::new());
        }

        // Split text into fixed-size chunks
        let chunk_texts = self.split_by_tokens(text, config.max_tokens, config.overlap);

        // Create TextChunk objects
        let chunks = chunk_texts
            .into_iter()
            .enumerate()
            .map(|(index, content)| {
                let token_count = self.tokenizer.count_tokens(&content);
                TextChunk::new(document_id.to_string(), content, index, token_count)
            })
            .collect();

        Ok(chunks)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fixed_size_chunker_creation() {
        let chunker = FixedSizeChunker::new();
        assert!(chunker.is_ok());
    }

    #[test]
    fn test_chunk_simple_text() {
        let chunker = FixedSizeChunker::new().unwrap();
        let text = "This is a test document that will be split into fixed-size chunks based on token count.";
        let config = ChunkConfig {
            max_tokens: 10,
            overlap: 0,
            preserve_sentences: false,
        };

        let result = chunker.chunk(text, "doc_1", &config);
        assert!(result.is_ok());

        let chunks = result.unwrap();
        assert!(!chunks.is_empty());

        // Verify chunks are at or below max_tokens
        for chunk in &chunks {
            assert!(chunk.token_count <= config.max_tokens);
        }
    }

    #[test]
    fn test_chunk_with_overlap() {
        let chunker = FixedSizeChunker::new().unwrap();
        let text =
            "The quick brown fox jumps over the lazy dog. This is a test of overlapping chunks.";
        let config = ChunkConfig {
            max_tokens: 8,
            overlap: 3,
            preserve_sentences: false,
        };

        let result = chunker.chunk(text, "doc_1", &config);
        assert!(result.is_ok());

        let chunks = result.unwrap();
        assert!(chunks.len() >= 2);

        // Verify each chunk is within limit
        for chunk in &chunks {
            assert!(chunk.token_count <= config.max_tokens);
        }
    }

    #[test]
    fn test_chunk_short_text() {
        let chunker = FixedSizeChunker::new().unwrap();
        let text = "Short text.";
        let config = ChunkConfig {
            max_tokens: 100,
            overlap: 0,
            preserve_sentences: false,
        };

        let result = chunker.chunk(text, "doc_1", &config);
        assert!(result.is_ok());

        let chunks = result.unwrap();
        assert_eq!(chunks.len(), 1);
    }

    #[test]
    fn test_chunk_empty_text() {
        let chunker = FixedSizeChunker::new().unwrap();
        let config = ChunkConfig::default();

        let result = chunker.chunk("", "doc_1", &config);
        assert!(result.is_ok());
        assert!(result.unwrap().is_empty());
    }

    #[test]
    fn test_chunk_exact_size() {
        let chunker = FixedSizeChunker::new().unwrap();
        let text = "One two three four five six seven eight nine ten.";
        let config = ChunkConfig {
            max_tokens: 10,
            overlap: 0,
            preserve_sentences: false,
        };

        let result = chunker.chunk(text, "doc_1", &config);
        assert!(result.is_ok());

        let chunks = result.unwrap();
        for chunk in &chunks {
            assert!(chunk.token_count <= 10);
        }
    }
}
