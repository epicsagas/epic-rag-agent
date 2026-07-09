use uuid::Uuid;

/// Cache key generator with versioning and hashing support
pub struct CacheKey;

impl CacheKey {
    /// Generate cache key for query results
    /// Format: query:v1:<hash(query+params)>
    pub fn query(query: &str, top_k: usize, temperature: f32, use_hybrid: bool) -> String {
        let data = format!(
            "{}:{}:{}:{}",
            query.to_lowercase(),
            top_k,
            temperature,
            use_hybrid
        );
        let hash = Self::hash(&data);
        format!("query:v1:{}", hash)
    }

    /// Generate cache key for embeddings
    /// Format: embedding:v1:<hash(text)>
    pub fn embedding(text: &str, model: &str) -> String {
        let data = format!("{}:{}", text, model);
        let hash = Self::hash(&data);
        format!("embedding:v1:{}", hash)
    }

    /// Generate cache key for search results
    /// Format: search:v1:<hash(query+top_k+search_type)>
    pub fn search(query: &str, top_k: usize, search_type: &str) -> String {
        let data = format!("{}:{}:{}", query.to_lowercase(), top_k, search_type);
        let hash = Self::hash(&data);
        format!("search:v1:{}", hash)
    }

    /// Generate cache key for sessions
    /// Format: session:v1:<user_id>:<token_id>
    pub fn session(user_id: &Uuid, token_id: &Uuid) -> String {
        format!("session:v1:{}:{}", user_id, token_id)
    }

    /// Generate cache key for user-specific query results
    /// Format: query:v1:user:<user_id>:<hash(query+params)>
    pub fn user_query(user_id: &Uuid, query: &str, top_k: usize, temperature: f32) -> String {
        let data = format!("{}:{}:{}", query.to_lowercase(), top_k, temperature);
        let hash = Self::hash(&data);
        format!("query:v1:user:{}:{}", user_id, hash)
    }

    /// Hash data using BLAKE3 (faster than SHA256)
    fn hash(data: &str) -> String {
        let hash = blake3::hash(data.as_bytes());
        hash.to_hex().to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_query_key_generation() {
        let key1 = CacheKey::query("What is RAG?", 10, 0.7, true);
        let key2 = CacheKey::query("What is RAG?", 10, 0.7, true);
        let key3 = CacheKey::query("What is rag?", 10, 0.7, true); // Case insensitive
        let key4 = CacheKey::query("What is RAG?", 20, 0.7, true); // Different top_k

        assert_eq!(key1, key2, "Same query should generate same key");
        assert_eq!(key1, key3, "Case insensitive queries should match");
        assert_ne!(
            key1, key4,
            "Different parameters should generate different keys"
        );
        assert!(
            key1.starts_with("query:v1:"),
            "Key should have correct prefix"
        );
    }

    #[test]
    fn test_embedding_key_generation() {
        let key1 = CacheKey::embedding("Hello world", "text-embedding-3-small");
        let key2 = CacheKey::embedding("Hello world", "text-embedding-3-small");
        let key3 = CacheKey::embedding("Hello world", "text-embedding-3-large");

        assert_eq!(key1, key2, "Same text should generate same key");
        assert_ne!(
            key1, key3,
            "Different models should generate different keys"
        );
        assert!(
            key1.starts_with("embedding:v1:"),
            "Key should have correct prefix"
        );
    }

    #[test]
    fn test_search_key_generation() {
        let key1 = CacheKey::search("machine learning", 10, "hybrid");
        let key2 = CacheKey::search("machine learning", 10, "hybrid");
        let key3 = CacheKey::search("machine learning", 10, "vector");

        assert_eq!(key1, key2, "Same search should generate same key");
        assert_ne!(
            key1, key3,
            "Different search types should generate different keys"
        );
        assert!(
            key1.starts_with("search:v1:"),
            "Key should have correct prefix"
        );
    }

    #[test]
    fn test_session_key_generation() {
        let user_id = Uuid::new_v4();
        let token_id = Uuid::new_v4();

        let key1 = CacheKey::session(&user_id, &token_id);
        let key2 = CacheKey::session(&user_id, &token_id);

        assert_eq!(key1, key2, "Same IDs should generate same key");
        assert!(
            key1.starts_with("session:v1:"),
            "Key should have correct prefix"
        );
        assert!(
            key1.contains(&user_id.to_string()),
            "Key should contain user_id"
        );
        assert!(
            key1.contains(&token_id.to_string()),
            "Key should contain token_id"
        );
    }

    #[test]
    fn test_user_query_key_generation() {
        let user_id = Uuid::new_v4();

        let key1 = CacheKey::user_query(&user_id, "What is AI?", 10, 0.7);
        let key2 = CacheKey::user_query(&user_id, "What is AI?", 10, 0.7);

        assert_eq!(key1, key2, "Same user query should generate same key");
        assert!(
            key1.starts_with("query:v1:user:"),
            "Key should have correct prefix"
        );
        assert!(
            key1.contains(&user_id.to_string()),
            "Key should contain user_id"
        );
    }

    #[test]
    fn test_hash_consistency() {
        let hash1 = CacheKey::hash("test data");
        let hash2 = CacheKey::hash("test data");
        let hash3 = CacheKey::hash("different data");

        assert_eq!(hash1, hash2, "Same data should produce same hash");
        assert_ne!(hash1, hash3, "Different data should produce different hash");
        assert_eq!(
            hash1.len(),
            64,
            "BLAKE3 hash should be 64 characters (256 bits in hex)"
        );
    }
}
