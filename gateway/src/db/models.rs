use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

// ============================================================================
// CONVERSATION MODELS
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Conversation {
    pub id: Uuid,
    pub user_id: String,
    pub title: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub context: Option<serde_json::Value>,
    pub is_archived: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateConversation {
    pub title: String,
    pub context: Option<serde_json::Value>,
}

// ============================================================================
// MESSAGE MODELS
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Message {
    pub id: Uuid,
    pub conversation_id: Uuid,
    pub role: String,
    pub content: String,
    pub created_at: DateTime<Utc>,
    pub metadata: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateMessage {
    pub conversation_id: Uuid,
    pub role: String,
    pub content: String,
    pub metadata: Option<serde_json::Value>,
}

// ============================================================================
// DOCUMENT MODELS
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Document {
    pub id: Uuid,
    pub user_id: String,
    pub title: String,
    pub description: Option<String>,
    pub file_name: String,
    pub file_size: i64,
    pub content_type: String,
    pub upload_date: DateTime<Utc>,
    pub status: String,
    pub chunks_count: i32,
    pub tags: Option<Vec<String>>,
    pub processing_config: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateDocument {
    pub title: String,
    pub description: Option<String>,
    pub file_name: String,
    pub file_size: i64,
    pub content_type: String,
    pub tags: Option<Vec<String>>,
    pub processing_config: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentStatus {
    pub document_id: Uuid,
    pub status: String,
    pub progress: Option<f32>,
    pub chunks_processed: i32,
    pub total_chunks: i32,
    pub errors: Vec<String>,
}

// ============================================================================
// USAGE STATS MODELS
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct UsageStat {
    pub id: i64,
    pub timestamp: DateTime<Utc>,
    pub user_id: Option<String>,
    pub event_type: String,
    pub conversation_id: Option<Uuid>,
    pub document_id: Option<Uuid>,
    pub metrics: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateUsageStat {
    pub user_id: Option<String>,
    pub event_type: String,
    pub conversation_id: Option<Uuid>,
    pub document_id: Option<Uuid>,
    pub metrics: serde_json::Value,
}

// ============================================================================
// QUALITY METRICS MODELS
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct QualityMetric {
    pub id: i64,
    pub message_id: Uuid,
    pub conversation_id: Uuid,
    pub relevance_score: Option<f32>,
    pub source_diversity: Option<f32>,
    pub retrieval_precision: Option<f32>,
    pub chunks_retrieved: Option<i32>,
    pub retrieval_time_ms: Option<i32>,
    pub generation_time_ms: Option<i32>,
    pub metadata: Option<serde_json::Value>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateQualityMetric {
    pub message_id: Uuid,
    pub conversation_id: Uuid,
    pub relevance_score: Option<f32>,
    pub source_diversity: Option<f32>,
    pub retrieval_precision: Option<f32>,
    pub chunks_retrieved: Option<i32>,
    pub retrieval_time_ms: Option<i32>,
    pub generation_time_ms: Option<i32>,
    pub metadata: Option<serde_json::Value>,
}

// ============================================================================
// PAGINATION MODELS
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaginationParams {
    pub page: i64,
    pub limit: i64,
}

impl Default for PaginationParams {
    fn default() -> Self {
        Self { page: 1, limit: 20 }
    }
}

impl PaginationParams {
    pub fn offset(&self) -> i64 {
        (self.page - 1) * self.limit
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaginatedResponse<T> {
    pub data: Vec<T>,
    pub pagination: PaginationMeta,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaginationMeta {
    pub total: i64,
    pub page: i64,
    pub limit: i64,
    pub total_pages: i64,
}

impl PaginationMeta {
    pub fn new(total: i64, page: i64, limit: i64) -> Self {
        let total_pages = (total as f64 / limit as f64).ceil() as i64;
        Self {
            total,
            page,
            limit,
            total_pages,
        }
    }
}
