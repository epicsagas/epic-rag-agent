use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::Json,
};
use serde::{Deserialize, Serialize};
use tracing::{error, info};
use uuid::Uuid;

use crate::{
    auth::Claims,
    db::{
        models::{CreateConversation, PaginationParams},
        queries,
    },
    models::AppError,
    AppState,
};

// ============================================================================
// REQUEST/RESPONSE TYPES
// ============================================================================

#[derive(Debug, Deserialize)]
pub struct CreateConversationRequest {
    pub title: String,
    pub context: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
pub struct ListConversationsQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct GetMessagesQuery {
    pub limit: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct ConversationResponse {
    pub conversation_id: Uuid,
    pub title: String,
    pub created_at: String,
}

// ============================================================================
// HANDLERS
// ============================================================================

/// POST /api/v1/conversations - Create conversation
pub async fn create_conversation(
    State(state): State<AppState>,
    claims: Claims,
    Json(req): Json<CreateConversationRequest>,
) -> Result<(StatusCode, Json<ConversationResponse>), AppError> {
    info!("Creating conversation for user: {}", claims.sub);

    let data = CreateConversation {
        title: req.title,
        context: req.context,
    };

    let conversation = queries::create_conversation(&state.db_pool, &claims.sub, data)
        .await
        .map_err(|e| {
            error!("Database error: {}", e);
            AppError::InternalError(e.to_string())
        })?;

    Ok((
        StatusCode::CREATED,
        Json(ConversationResponse {
            conversation_id: conversation.id,
            title: conversation.title,
            created_at: conversation.created_at.to_rfc3339(),
        }),
    ))
}

/// GET /api/v1/conversations - List conversations
pub async fn list_conversations(
    State(state): State<AppState>,
    claims: Claims,
    Query(query): Query<ListConversationsQuery>,
) -> Result<Json<serde_json::Value>, AppError> {
    let pagination = PaginationParams {
        page: query.page.unwrap_or(1),
        limit: query.limit.unwrap_or(20).min(100),
    };

    let result = queries::list_conversations(&state.db_pool, &claims.sub, &pagination)
        .await
        .map_err(|e| {
            error!("Database error: {}", e);
            AppError::InternalError(e.to_string())
        })?;

    Ok(Json(serde_json::json!({
        "conversations": result.data,
        "pagination": result.pagination,
    })))
}

/// GET /api/v1/conversations/:id - Get conversation details
pub async fn get_conversation(
    State(state): State<AppState>,
    claims: Claims,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    let conversation = queries::get_conversation(&state.db_pool, id)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => AppError::NotFound("Conversation not found".to_string()),
            _ => {
                error!("Database error: {}", e);
                AppError::InternalError(e.to_string())
            }
        })?;

    // Check ownership
    if conversation.user_id != claims.sub {
        return Err(AppError::Forbidden);
    }

    Ok(Json(serde_json::json!(conversation)))
}

/// GET /api/v1/conversations/:id/messages - Get conversation messages
pub async fn get_conversation_messages(
    State(state): State<AppState>,
    claims: Claims,
    Path(id): Path<Uuid>,
    Query(query): Query<GetMessagesQuery>,
) -> Result<Json<serde_json::Value>, AppError> {
    // Verify conversation ownership
    let conversation = queries::get_conversation(&state.db_pool, id)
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

    // Get messages
    let limit = query.limit.unwrap_or(50).min(200);
    let messages = queries::get_conversation_messages(&state.db_pool, id, limit)
        .await
        .map_err(|e| {
            error!("Database error: {}", e);
            AppError::InternalError(e.to_string())
        })?;

    Ok(Json(serde_json::json!({
        "conversation_id": id,
        "messages": messages,
    })))
}

/// DELETE /api/v1/conversations/:id - Delete conversation
pub async fn delete_conversation(
    State(state): State<AppState>,
    claims: Claims,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    // Verify ownership
    let conversation = queries::get_conversation(&state.db_pool, id)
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

    // Delete (cascade will delete messages)
    queries::delete_conversation(&state.db_pool, id)
        .await
        .map_err(|e| {
            error!("Database error: {}", e);
            AppError::InternalError(e.to_string())
        })?;

    info!("Conversation deleted: id={}", id);

    Ok(StatusCode::NO_CONTENT)
}
