use serde::{Deserialize, Serialize};

/// Request model for /ask endpoint
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AskRequest {
    /// The user's query
    pub query: String,

    /// Whether to use hybrid search (ES + Qdrant)
    #[serde(default = "default_hybrid_search")]
    pub use_hybrid_search: bool,

    /// Optional configuration overrides
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_k: Option<usize>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f32>,
}

fn default_hybrid_search() -> bool {
    true
}

impl AskRequest {
    pub fn validate(&self) -> Result<(), String> {
        if self.query.trim().is_empty() {
            return Err("Query cannot be empty".to_string());
        }

        if self.query.len() > 10000 {
            return Err("Query exceeds maximum length of 10000 characters".to_string());
        }

        if let Some(top_k) = self.top_k {
            if top_k == 0 || top_k > 100 {
                return Err("top_k must be between 1 and 100".to_string());
            }
        }

        if let Some(temp) = self.temperature {
            if !(0.0..=2.0).contains(&temp) {
                return Err("temperature must be between 0.0 and 2.0".to_string());
            }
        }

        Ok(())
    }
}

/// Request model for authentication
#[derive(Debug, Deserialize)]
pub struct AuthRequest {
    pub username: String,
    pub password: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ask_request_validation() {
        // Valid request
        let valid = AskRequest {
            query: "What is RAG?".to_string(),
            use_hybrid_search: true,
            top_k: Some(10),
            temperature: Some(0.7),
        };
        assert!(valid.validate().is_ok());

        // Empty query
        let empty = AskRequest {
            query: "".to_string(),
            use_hybrid_search: true,
            top_k: None,
            temperature: None,
        };
        assert!(empty.validate().is_err());

        // Invalid top_k
        let invalid_k = AskRequest {
            query: "test".to_string(),
            use_hybrid_search: true,
            top_k: Some(0),
            temperature: None,
        };
        assert!(invalid_k.validate().is_err());

        // Invalid temperature
        let invalid_temp = AskRequest {
            query: "test".to_string(),
            use_hybrid_search: true,
            top_k: None,
            temperature: Some(3.0),
        };
        assert!(invalid_temp.validate().is_err());
    }
}
