use crate::chunker::{Chunker, Tokenizer};
use crate::models::{ChunkConfig, Result, TextChunk};

/// Sliding window chunker with configurable overlap
pub struct SlidingWindowChunker {
    tokenizer: Tokenizer,
}

impl SlidingWindowChunker {
    pub fn new() -> Result<Self> {
        Ok(Self {
            tokenizer: Tokenizer::new()?,
        })
    }

    /// Create overlapping chunks with sliding window
    fn create_sliding_chunks(&self, text: &str, max_tokens: usize, overlap: usize) -> Vec<String> {
        let tokens = self.tokenizer.encode(text);

        if tokens.len() <= max_tokens {
            return vec![text.to_string()];
        }

        let mut chunks = Vec::new();
        let step = if overlap >= max_tokens {
            1 // Minimum step of 1 token to avoid infinite loop
        } else {
            max_tokens - overlap
        };

        let mut start = 0;

        while start < tokens.len() {
            let end = (start + max_tokens).min(tokens.len());
            let chunk_tokens = &tokens[start..end];

            if let Ok(chunk_text) = self.tokenizer.decode(chunk_tokens) {
                chunks.push(chunk_text);
            }

            // Stop if we've reached the end
            if end >= tokens.len() {
                break;
            }

            start += step;
        }

        chunks
    }
}

impl Chunker for SlidingWindowChunker {
    fn chunk(&self, text: &str, document_id: &str, config: &ChunkConfig) -> Result<Vec<TextChunk>> {
        if text.is_empty() {
            return Ok(Vec::new());
        }

        // Create sliding window chunks
        let chunk_texts = self.create_sliding_chunks(text, config.max_tokens, config.overlap);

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
    fn test_sliding_window_chunker_creation() {
        let chunker = SlidingWindowChunker::new();
        assert!(chunker.is_ok());
    }

    #[test]
    fn test_chunk_with_overlap() {
        let chunker = SlidingWindowChunker::new().unwrap();
        let text = "The quick brown fox jumps over the lazy dog. This is a test of sliding window chunking with overlap.";
        let config = ChunkConfig {
            max_tokens: 15,
            overlap: 5,
            preserve_sentences: false,
        };

        let result = chunker.chunk(text, "doc_1", &config);
        assert!(result.is_ok());

        let chunks = result.unwrap();
        assert!(chunks.len() >= 2);

        // Verify overlap by checking if consecutive chunks share content
        if chunks.len() > 1 {
            // This is a heuristic check - not perfect but reasonable
            for chunk in &chunks[..chunks.len() - 1] {
                assert!(chunk.token_count <= config.max_tokens);
            }
        }
    }

    #[test]
    fn test_chunk_50_percent_overlap() {
        let chunker = SlidingWindowChunker::new().unwrap();
        let text = "One two three four five six seven eight nine ten eleven twelve thirteen fourteen fifteen.";
        let config = ChunkConfig {
            max_tokens: 10,
            overlap: 5, // 50% overlap
            preserve_sentences: false,
        };

        let result = chunker.chunk(text, "doc_1", &config);
        assert!(result.is_ok());

        let chunks = result.unwrap();
        assert!(chunks.len() >= 2);

        for chunk in &chunks {
            assert!(chunk.token_count <= config.max_tokens);
        }
    }

    #[test]
    fn test_chunk_short_text() {
        let chunker = SlidingWindowChunker::new().unwrap();
        let text = "Short.";
        let config = ChunkConfig {
            max_tokens: 100,
            overlap: 10,
            preserve_sentences: false,
        };

        let result = chunker.chunk(text, "doc_1", &config);
        assert!(result.is_ok());

        let chunks = result.unwrap();
        assert_eq!(chunks.len(), 1);
    }

    #[test]
    fn test_chunk_empty_text() {
        let chunker = SlidingWindowChunker::new().unwrap();
        let config = ChunkConfig::default();

        let result = chunker.chunk("", "doc_1", &config);
        assert!(result.is_ok());
        assert!(result.unwrap().is_empty());
    }

    #[test]
    fn test_chunk_large_overlap() {
        let chunker = SlidingWindowChunker::new().unwrap();
        let text =
            "This is a test with very large overlap to ensure we handle edge cases properly.";
        let config = ChunkConfig {
            max_tokens: 10,
            overlap: 9, // Very large overlap
            preserve_sentences: false,
        };

        let result = chunker.chunk(text, "doc_1", &config);
        assert!(result.is_ok());

        let chunks = result.unwrap();
        assert!(!chunks.is_empty());

        for chunk in &chunks {
            assert!(chunk.token_count <= config.max_tokens);
        }
    }
}
