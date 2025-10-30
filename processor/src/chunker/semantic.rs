use crate::chunker::{Chunker, Tokenizer};
use crate::models::{ChunkConfig, ProcessorError, Result, TextChunk};
use unicode_segmentation::UnicodeSegmentation;

/// Semantic chunker that preserves sentence and paragraph boundaries
pub struct SemanticChunker {
    tokenizer: Tokenizer,
}

impl SemanticChunker {
    pub fn new() -> Result<Self> {
        Ok(Self {
            tokenizer: Tokenizer::new()?,
        })
    }

    /// Split text into sentences
    fn split_sentences(&self, text: &str) -> Vec<String> {
        text.unicode_sentences()
            .map(|s| s.to_string())
            .collect()
    }

    /// Group sentences into chunks respecting max_tokens
    fn group_sentences(&self, sentences: Vec<String>, config: &ChunkConfig) -> Vec<String> {
        let mut chunks = Vec::new();
        let mut current_chunk = String::new();
        let mut current_tokens = 0;

        for sentence in sentences {
            let sentence_tokens = self.tokenizer.count_tokens(&sentence);

            // If single sentence exceeds max, split it
            if sentence_tokens > config.max_tokens {
                if !current_chunk.is_empty() {
                    chunks.push(current_chunk.trim().to_string());
                    current_chunk.clear();
                    current_tokens = 0;
                }

                // Split long sentence by tokens
                let parts = self.tokenizer.split_by_tokens(&sentence, config.max_tokens);
                chunks.extend(parts);
                continue;
            }

            // Check if adding this sentence would exceed limit
            if current_tokens + sentence_tokens > config.max_tokens && !current_chunk.is_empty() {
                chunks.push(current_chunk.trim().to_string());
                current_chunk = sentence.clone();
                current_tokens = sentence_tokens;
            } else {
                if !current_chunk.is_empty() {
                    current_chunk.push(' ');
                }
                current_chunk.push_str(&sentence);
                current_tokens += sentence_tokens;
            }
        }

        // Add final chunk
        if !current_chunk.is_empty() {
            chunks.push(current_chunk.trim().to_string());
        }

        chunks
    }

    /// Add overlap between chunks
    fn add_overlap(&self, chunks: Vec<String>, config: &ChunkConfig) -> Vec<String> {
        if config.overlap == 0 || chunks.len() <= 1 {
            return chunks;
        }

        let mut overlapped_chunks = Vec::new();
        let overlap_tokens = config.overlap;

        for (i, chunk) in chunks.iter().enumerate() {
            let mut new_chunk = chunk.clone();

            // Add prefix from previous chunk
            if i > 0 {
                let prev_chunk = &chunks[i - 1];
                let prev_tokens = self.tokenizer.encode(prev_chunk);

                if prev_tokens.len() > overlap_tokens {
                    let start = prev_tokens.len() - overlap_tokens;
                    if let Ok(overlap_text) = self.tokenizer.decode(&prev_tokens[start..]) {
                        new_chunk = format!("{} {}", overlap_text, new_chunk);
                    }
                }
            }

            overlapped_chunks.push(new_chunk);
        }

        overlapped_chunks
    }
}

impl Chunker for SemanticChunker {
    fn chunk(&self, text: &str, document_id: &str, config: &ChunkConfig) -> Result<Vec<TextChunk>> {
        if text.is_empty() {
            return Ok(Vec::new());
        }

        // Split into sentences
        let sentences = self.split_sentences(text);

        // Group sentences into chunks
        let mut chunk_texts = self.group_sentences(sentences, config);

        // Add overlap if configured
        if config.overlap > 0 {
            chunk_texts = self.add_overlap(chunk_texts, config);
        }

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
    fn test_semantic_chunker_creation() {
        let chunker = SemanticChunker::new();
        assert!(chunker.is_ok());
    }

    #[test]
    fn test_split_sentences() {
        let chunker = SemanticChunker::new().unwrap();
        let text = "Hello world. This is a test. How are you?";
        let sentences = chunker.split_sentences(text);
        assert_eq!(sentences.len(), 3);
    }

    #[test]
    fn test_chunk_simple_text() {
        let chunker = SemanticChunker::new().unwrap();
        let text = "This is sentence one. This is sentence two. This is sentence three.";
        let config = ChunkConfig {
            max_tokens: 20,
            overlap: 0,
            preserve_sentences: true,
        };

        let result = chunker.chunk(text, "doc_1", &config);
        assert!(result.is_ok());

        let chunks = result.unwrap();
        assert!(!chunks.is_empty());

        // Verify all chunks are within token limit
        for chunk in &chunks {
            assert!(chunk.token_count <= config.max_tokens);
        }
    }

    #[test]
    fn test_chunk_with_overlap() {
        let chunker = SemanticChunker::new().unwrap();
        let text = "First sentence. Second sentence. Third sentence. Fourth sentence.";
        let config = ChunkConfig {
            max_tokens: 10,
            overlap: 3,
            preserve_sentences: true,
        };

        let result = chunker.chunk(text, "doc_1", &config);
        assert!(result.is_ok());

        let chunks = result.unwrap();
        assert!(chunks.len() > 1);
    }

    #[test]
    fn test_chunk_empty_text() {
        let chunker = SemanticChunker::new().unwrap();
        let config = ChunkConfig::default();

        let result = chunker.chunk("", "doc_1", &config);
        assert!(result.is_ok());
        assert!(result.unwrap().is_empty());
    }

    #[test]
    fn test_chunk_long_sentence() {
        let chunker = SemanticChunker::new().unwrap();
        let text = "This is a very long sentence that exceeds the maximum token count and should be split into multiple chunks to respect the configured limit.";
        let config = ChunkConfig {
            max_tokens: 10,
            overlap: 0,
            preserve_sentences: true,
        };

        let result = chunker.chunk(text, "doc_1", &config);
        assert!(result.is_ok());

        let chunks = result.unwrap();
        assert!(chunks.len() > 1);
    }
}
