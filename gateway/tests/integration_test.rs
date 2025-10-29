use epic_rag_gateway::{
    auth::{create_token, Claims},
    models::{AskRequest, AuthRequest},
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_jwt_token_creation() {
        let claims = Claims::new("test_user".to_string(), "user".to_string(), 24);
        let secret = "test-secret";

        let token = create_token(&claims, secret);
        assert!(token.is_ok());
    }

    #[test]
    fn test_ask_request_validation() {
        let valid = AskRequest {
            query: "What is RAG?".to_string(),
            use_hybrid_search: true,
            top_k: Some(10),
            temperature: Some(0.7),
        };
        assert!(valid.validate().is_ok());

        let empty_query = AskRequest {
            query: "".to_string(),
            use_hybrid_search: true,
            top_k: None,
            temperature: None,
        };
        assert!(empty_query.validate().is_err());

        let invalid_top_k = AskRequest {
            query: "test".to_string(),
            use_hybrid_search: true,
            top_k: Some(0),
            temperature: None,
        };
        assert!(invalid_top_k.validate().is_err());

        let invalid_temp = AskRequest {
            query: "test".to_string(),
            use_hybrid_search: true,
            top_k: None,
            temperature: Some(3.0),
        };
        assert!(invalid_temp.validate().is_err());
    }

    #[test]
    fn test_auth_request() {
        let request = AuthRequest {
            username: "testuser".to_string(),
            password: "testpass".to_string(),
        };

        assert!(!request.username.is_empty());
        assert!(!request.password.is_empty());
    }
}
