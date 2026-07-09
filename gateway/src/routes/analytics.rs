use axum::{
    extract::{Path, Query, State},
    response::Json,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use tracing::error;
use uuid::Uuid;

use crate::{auth::Claims, db::queries, models::AppError, AppState};

// ============================================================================
// REQUEST/RESPONSE TYPES
// ============================================================================

#[derive(Debug, Deserialize)]
pub struct UsageQuery {
    pub start_date: Option<String>,
    pub end_date: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct UsageMetrics {
    pub period: UsagePeriod,
    pub metrics: UsageStats,
    pub top_queries: Vec<TopQuery>,
}

#[derive(Debug, Serialize)]
pub struct UsagePeriod {
    pub start: String,
    pub end: String,
}

#[derive(Debug, Serialize)]
pub struct UsageStats {
    pub total_queries: u64,
    pub unique_users: u64,
    pub avg_response_time_ms: u32,
    pub documents_indexed: u64,
    pub total_chunks: u64,
    pub error_rate: f32,
}

#[derive(Debug, Serialize)]
pub struct TopQuery {
    pub query: String,
    pub count: u32,
}

#[derive(Debug, Serialize)]
pub struct QualityMetrics {
    pub conversation_id: Uuid,
    pub quality_metrics: QualityStats,
    pub retrieval_stats: RetrievalStats,
}

#[derive(Debug, Serialize)]
pub struct QualityStats {
    pub avg_relevance_score: f32,
    pub source_diversity: f32,
    pub answer_completeness: f32,
    pub retrieval_precision: f32,
}

#[derive(Debug, Serialize)]
pub struct RetrievalStats {
    pub avg_chunks_retrieved: f32,
    pub avg_retrieval_time_ms: f32,
    pub bm25_contribution: f32,
    pub vector_contribution: f32,
}

// ============================================================================
// HANDLERS
// ============================================================================

/// GET /api/v1/analytics/usage - Get usage statistics
pub async fn get_usage_analytics(
    State(_state): State<AppState>,
    _claims: Claims,
    Query(query): Query<UsageQuery>,
) -> Result<Json<UsageMetrics>, AppError> {
    // Parse dates or use defaults (last 24 hours)
    let end_date: DateTime<Utc> = query
        .end_date
        .and_then(|s| s.parse().ok())
        .unwrap_or_else(Utc::now);

    let start_date: DateTime<Utc> = query
        .start_date
        .and_then(|s| s.parse().ok())
        .unwrap_or_else(|| end_date - chrono::Duration::days(1));

    // TODO: Query actual usage statistics from database
    // For now, return mock data

    let metrics = UsageMetrics {
        period: UsagePeriod {
            start: start_date.to_rfc3339(),
            end: end_date.to_rfc3339(),
        },
        metrics: UsageStats {
            total_queries: 1250,
            unique_users: 42,
            avg_response_time_ms: 1800,
            documents_indexed: 15,
            total_chunks: 630,
            error_rate: 0.02,
        },
        top_queries: vec![
            TopQuery {
                query: "What is RAG?".to_string(),
                count: 35,
            },
            TopQuery {
                query: "How to implement vector search?".to_string(),
                count: 28,
            },
            TopQuery {
                query: "Best practices for chunking".to_string(),
                count: 22,
            },
        ],
    };

    Ok(Json(metrics))
}

/// GET /api/v1/analytics/quality - Get quality metrics for conversation
pub async fn get_quality_metrics(
    State(state): State<AppState>,
    claims: Claims,
    Path(conversation_id): Path<Uuid>,
) -> Result<Json<QualityMetrics>, AppError> {
    // Verify conversation ownership
    let conversation = queries::get_conversation(&state.db_pool, conversation_id)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => AppError::NotFound("Conversation not found".to_string()),
            _ => {
                error!("Database error: {}", e);
                AppError::InternalError(e.to_string())
            }
        })?;

    if conversation.user_id != claims.sub {
        return Err(AppError::Forbidden);
    }

    // Get quality metrics from database
    let metrics_data = queries::get_conversation_quality_metrics(&state.db_pool, conversation_id)
        .await
        .map_err(|e| {
            error!("Database error: {}", e);
            AppError::InternalError(e.to_string())
        })?;

    // Calculate aggregated statistics
    let (avg_relevance, avg_chunks, avg_retrieval_time) = if metrics_data.is_empty() {
        (0.0, 0.0, 0.0)
    } else {
        let total = metrics_data.len() as f32;
        let avg_relevance = metrics_data
            .iter()
            .filter_map(|m| m.relevance_score)
            .sum::<f32>()
            / total;
        let avg_chunks = metrics_data
            .iter()
            .filter_map(|m| m.chunks_retrieved)
            .sum::<i32>() as f32
            / total;
        let avg_retrieval_time = metrics_data
            .iter()
            .filter_map(|m| m.retrieval_time_ms)
            .sum::<i32>() as f32
            / total;

        (avg_relevance, avg_chunks, avg_retrieval_time)
    };

    let result = QualityMetrics {
        conversation_id,
        quality_metrics: QualityStats {
            avg_relevance_score: avg_relevance,
            source_diversity: 0.65,
            answer_completeness: 0.78,
            retrieval_precision: 0.85,
        },
        retrieval_stats: RetrievalStats {
            avg_chunks_retrieved: avg_chunks,
            avg_retrieval_time_ms: avg_retrieval_time,
            bm25_contribution: 0.42,
            vector_contribution: 0.58,
        },
    };

    Ok(Json(result))
}
