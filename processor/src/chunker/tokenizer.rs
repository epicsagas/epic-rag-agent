use crate::models::{ProcessorError, Result};
use tiktoken_rs::cl100k_base;

pub struct Tokenizer {
    bpe: tiktoken_rs::CoreBPE,
}

impl Tokenizer {
    pub fn new() -> Result<Self> {
        let bpe = cl100k_base().map_err(|e| {
            ProcessorError::ChunkingError(format!("Failed to initialize tokenizer: {}", e))
        })?;

        Ok(Self { bpe })
    }

    /// Count tokens in text
    pub fn count_tokens(&self, text: &str) -> usize {
        self.bpe.encode_with_special_tokens(text).len()
    }

    /// Encode text to tokens
    pub fn encode(&self, text: &str) -> Vec<usize> {
        self.bpe.encode_with_special_tokens(text)
    }

    /// Decode tokens to text
    pub fn decode(&self, tokens: &[usize]) -> Result<String> {
        self.bpe
            .decode(tokens.to_vec())
            .map_err(|e| ProcessorError::ChunkingError(format!("Failed to decode tokens: {}", e)))
    }

    /// Split text to fit within token limit
    pub fn split_by_tokens(&self, text: &str, max_tokens: usize) -> Vec<String> {
        let tokens = self.encode(text);

        if tokens.len() <= max_tokens {
            return vec![text.to_string()];
        }

        let mut chunks = Vec::new();
        let mut start = 0;

        while start < tokens.len() {
            let end = (start + max_tokens).min(tokens.len());
            let chunk_tokens = &tokens[start..end];

            if let Ok(chunk_text) = self.decode(chunk_tokens) {
                chunks.push(chunk_text);
            }

            start = end;
        }

        chunks
    }
}

impl Default for Tokenizer {
    fn default() -> Self {
        Self::new().expect("Failed to create default tokenizer")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tokenizer_creation() {
        let tokenizer = Tokenizer::new();
        assert!(tokenizer.is_ok());
    }

    #[test]
    fn test_count_tokens() {
        let tokenizer = Tokenizer::new().unwrap();
        let text = "Hello, world!";
        let count = tokenizer.count_tokens(text);
        assert!(count > 0);
        assert!(count < 10); // Should be ~3-4 tokens
    }

    #[test]
    fn test_encode_decode() {
        let tokenizer = Tokenizer::new().unwrap();
        let text = "Hello, world!";
        let tokens = tokenizer.encode(text);
        assert!(!tokens.is_empty());

        let decoded = tokenizer.decode(&tokens);
        assert!(decoded.is_ok());
        assert_eq!(decoded.unwrap(), text);
    }

    #[test]
    fn test_split_by_tokens() {
        let tokenizer = Tokenizer::new().unwrap();
        let text =
            "This is a long text that needs to be split into smaller chunks based on token count.";

        let chunks = tokenizer.split_by_tokens(text, 10);
        assert!(chunks.len() > 1);

        // Verify each chunk is within limit
        for chunk in &chunks {
            assert!(tokenizer.count_tokens(chunk) <= 10);
        }
    }
}
