use serde::{Deserialize, Serialize};
use uuid::Uuid;

// ============================================================================
// CLIENT → SERVER MESSAGES
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ClientMessage {
    #[serde(rename = "ping")]
    Ping,

    #[serde(rename = "query")]
    Query {
        conversation_id: Uuid,
        message: String,
        context: Option<QueryContext>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryContext {
    pub document_filter: Option<Vec<Uuid>>,
    pub tags: Option<Vec<String>>,
    pub max_results: Option<usize>,
}

// ============================================================================
// SERVER → CLIENT MESSAGES
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ServerMessage {
    #[serde(rename = "pong")]
    Pong {
        timestamp: String,
    },

    #[serde(rename = "response_start")]
    ResponseStart {
        message_id: Uuid,
        conversation_id: Uuid,
    },

    #[serde(rename = "content_delta")]
    ContentDelta {
        message_id: Uuid,
        delta: String,
        metadata: Option<serde_json::Value>,
    },

    #[serde(rename = "response_end")]
    ResponseEnd {
        message_id: Uuid,
        metadata: ResponseMetadata,
    },

    #[serde(rename = "error")]
    Error {
        error_code: String,
        message: String,
        retry_after: Option<u64>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResponseMetadata {
    pub sources: Vec<Source>,
    pub total_tokens: Option<u32>,
    pub retrieval_time_ms: Option<u32>,
    pub generation_time_ms: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Source {
    pub document_id: String,
    pub chunk_id: String,
    pub relevance_score: f32,
    pub snippet: String,
}
