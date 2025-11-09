use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Cached query result from RAG workflow
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CachedQueryResult {
    pub query: String,
    pub response: String,
    pub sources: Vec<Source>,
    pub metadata: QueryMetadata,
    pub created_at: DateTime<Utc>,
}

/// Source document for RAG response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Source {
    pub document_id: String,
    pub content: String,
    pub score: f32,
    pub metadata: Option<serde_json::Value>,
}

/// Query execution metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryMetadata {
    pub top_k: usize,
    pub temperature: f32,
    pub use_hybrid_search: bool,
    pub search_latency_ms: u64,
    pub generation_latency_ms: u64,
    pub total_latency_ms: u64,
}

/// Cached embedding vector
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CachedEmbedding {
    pub text: String,
    pub embedding: Vec<f32>,
    pub model: String,
    pub dimensions: usize,
    pub created_at: DateTime<Utc>,
}

impl CachedEmbedding {
    pub fn new(text: String, embedding: Vec<f32>, model: String) -> Self {
        let dimensions = embedding.len();
        Self {
            text,
            embedding,
            model,
            dimensions,
            created_at: Utc::now(),
        }
    }
}

/// Cached search results (from Elasticsearch or Qdrant)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CachedSearchResult {
    pub query: String,
    pub results: Vec<SearchHit>,
    pub search_type: SearchType,
    pub top_k: usize,
    pub total_hits: usize,
    pub created_at: DateTime<Utc>,
}

/// Individual search hit
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchHit {
    pub id: String,
    pub score: f32,
    pub content: String,
    pub metadata: Option<serde_json::Value>,
}

/// Search type enum
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum SearchType {
    #[serde(rename = "hybrid")]
    Hybrid,
    #[serde(rename = "bm25")]
    BM25,
    #[serde(rename = "vector")]
    Vector,
}

impl std::fmt::Display for SearchType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SearchType::Hybrid => write!(f, "hybrid"),
            SearchType::BM25 => write!(f, "bm25"),
            SearchType::Vector => write!(f, "vector"),
        }
    }
}

/// Cached session data (refresh tokens, user preferences)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CachedSession {
    pub user_id: Uuid,
    pub refresh_token: String,
    pub device_info: Option<String>,
    pub ip_address: Option<String>,
    pub last_used: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

impl CachedSession {
    pub fn new(user_id: Uuid, refresh_token: String) -> Self {
        let now = Utc::now();
        Self {
            user_id,
            refresh_token,
            device_info: None,
            ip_address: None,
            last_used: now,
            created_at: now,
        }
    }

    pub fn with_device_info(mut self, device_info: String) -> Self {
        self.device_info = Some(device_info);
        self
    }

    pub fn with_ip_address(mut self, ip_address: String) -> Self {
        self.ip_address = Some(ip_address);
        self
    }

    pub fn update_last_used(&mut self) {
        self.last_used = Utc::now();
    }
}

/// Cache statistics for monitoring
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheStats {
    pub hits: u64,
    pub misses: u64,
    pub errors: u64,
    pub hit_rate: f64,
}

impl CacheStats {
    pub fn new() -> Self {
        Self {
            hits: 0,
            misses: 0,
            errors: 0,
            hit_rate: 0.0,
        }
    }

    pub fn record_hit(&mut self) {
        self.hits += 1;
        self.update_hit_rate();
    }

    pub fn record_miss(&mut self) {
        self.misses += 1;
        self.update_hit_rate();
    }

    pub fn record_error(&mut self) {
        self.errors += 1;
    }

    fn update_hit_rate(&mut self) {
        let total = self.hits + self.misses;
        if total > 0 {
            self.hit_rate = (self.hits as f64) / (total as f64) * 100.0;
        }
    }
}

impl Default for CacheStats {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cached_embedding_creation() {
        let text = "Hello world".to_string();
        let embedding = vec![0.1, 0.2, 0.3];
        let model = "text-embedding-3-small".to_string();

        let cached = CachedEmbedding::new(text.clone(), embedding.clone(), model.clone());

        assert_eq!(cached.text, text);
        assert_eq!(cached.embedding, embedding);
        assert_eq!(cached.model, model);
        assert_eq!(cached.dimensions, 3);
    }

    #[test]
    fn test_cached_session_builder() {
        let user_id = Uuid::new_v4();
        let token = "refresh_token".to_string();

        let session = CachedSession::new(user_id, token.clone())
            .with_device_info("Mozilla/5.0".to_string())
            .with_ip_address("127.0.0.1".to_string());

        assert_eq!(session.user_id, user_id);
        assert_eq!(session.refresh_token, token);
        assert_eq!(session.device_info, Some("Mozilla/5.0".to_string()));
        assert_eq!(session.ip_address, Some("127.0.0.1".to_string()));
    }

    #[test]
    fn test_cached_session_update_last_used() {
        let user_id = Uuid::new_v4();
        let token = "refresh_token".to_string();

        let mut session = CachedSession::new(user_id, token);
        let initial_time = session.last_used;

        // Wait a tiny bit to ensure time difference
        std::thread::sleep(std::time::Duration::from_millis(10));

        session.update_last_used();

        assert!(session.last_used > initial_time);
    }

    #[test]
    fn test_search_type_display() {
        assert_eq!(SearchType::Hybrid.to_string(), "hybrid");
        assert_eq!(SearchType::BM25.to_string(), "bm25");
        assert_eq!(SearchType::Vector.to_string(), "vector");
    }

    #[test]
    fn test_cache_stats_hit_rate() {
        let mut stats = CacheStats::new();

        assert_eq!(stats.hit_rate, 0.0);

        stats.record_hit();
        stats.record_hit();
        stats.record_miss();

        assert_eq!(stats.hits, 2);
        assert_eq!(stats.misses, 1);
        assert!((stats.hit_rate - 66.66666666666666).abs() < 0.01);
    }

    #[test]
    fn test_cache_stats_errors() {
        let mut stats = CacheStats::new();

        stats.record_error();
        stats.record_error();

        assert_eq!(stats.errors, 2);
        assert_eq!(stats.hit_rate, 0.0);
    }

    #[test]
    fn test_cached_query_result_serialization() {
        let result = CachedQueryResult {
            query: "What is RAG?".to_string(),
            response: "RAG is Retrieval-Augmented Generation".to_string(),
            sources: vec![Source {
                document_id: "doc1".to_string(),
                content: "RAG combines retrieval with generation".to_string(),
                score: 0.95,
                metadata: None,
            }],
            metadata: QueryMetadata {
                top_k: 10,
                temperature: 0.7,
                use_hybrid_search: true,
                search_latency_ms: 100,
                generation_latency_ms: 500,
                total_latency_ms: 600,
            },
            created_at: Utc::now(),
        };

        let json = serde_json::to_string(&result).unwrap();
        let deserialized: CachedQueryResult = serde_json::from_str(&json).unwrap();

        assert_eq!(deserialized.query, result.query);
        assert_eq!(deserialized.response, result.response);
        assert_eq!(deserialized.sources.len(), 1);
    }
}
