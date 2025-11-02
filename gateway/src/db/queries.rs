use sqlx::PgPool;
use uuid::Uuid;

use super::models::*;

// ============================================================================
// CONVERSATION QUERIES
// ============================================================================

pub async fn create_conversation(
    pool: &PgPool,
    user_id: &str,
    data: CreateConversation,
) -> Result<Conversation, sqlx::Error> {
    sqlx::query_as::<_, Conversation>(
        r#"
        INSERT INTO conversations (user_id, title, context)
        VALUES ($1, $2, $3)
        RETURNING id, user_id, title, created_at, updated_at, context, is_archived
        "#,
    )
    .bind(user_id)
    .bind(&data.title)
    .bind(&data.context)
    .fetch_one(pool)
    .await
}

pub async fn get_conversation(pool: &PgPool, id: Uuid) -> Result<Conversation, sqlx::Error> {
    sqlx::query_as::<_, Conversation>(
        r#"
        SELECT id, user_id, title, created_at, updated_at, context, is_archived
        FROM conversations
        WHERE id = $1
        "#,
    )
    .bind(id)
    .fetch_one(pool)
    .await
}

pub async fn list_conversations(
    pool: &PgPool,
    user_id: &str,
    pagination: &PaginationParams,
) -> Result<PaginatedResponse<Conversation>, sqlx::Error> {
    let total: (i64,) = sqlx::query_as(
        r#"
        SELECT COUNT(*) FROM conversations WHERE user_id = $1 AND is_archived = FALSE
        "#,
    )
    .bind(user_id)
    .fetch_one(pool)
    .await?;

    let conversations = sqlx::query_as::<_, Conversation>(
        r#"
        SELECT id, user_id, title, created_at, updated_at, context, is_archived
        FROM conversations
        WHERE user_id = $1 AND is_archived = FALSE
        ORDER BY updated_at DESC
        LIMIT $2 OFFSET $3
        "#,
    )
    .bind(user_id)
    .bind(pagination.limit)
    .bind(pagination.offset())
    .fetch_all(pool)
    .await?;

    Ok(PaginatedResponse {
        data: conversations,
        pagination: PaginationMeta::new(total.0, pagination.page, pagination.limit),
    })
}

pub async fn delete_conversation(pool: &PgPool, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM conversations WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

// ============================================================================
// MESSAGE QUERIES
// ============================================================================

pub async fn create_message(
    pool: &PgPool,
    data: CreateMessage,
) -> Result<Message, sqlx::Error> {
    sqlx::query_as::<_, Message>(
        r#"
        INSERT INTO messages (conversation_id, role, content, metadata)
        VALUES ($1, $2, $3, $4)
        RETURNING id, conversation_id, role, content, created_at, metadata
        "#,
    )
    .bind(&data.conversation_id)
    .bind(&data.role)
    .bind(&data.content)
    .bind(&data.metadata)
    .fetch_one(pool)
    .await
}

pub async fn get_conversation_messages(
    pool: &PgPool,
    conversation_id: Uuid,
    limit: i64,
) -> Result<Vec<Message>, sqlx::Error> {
    sqlx::query_as::<_, Message>(
        r#"
        SELECT id, conversation_id, role, content, created_at, metadata
        FROM messages
        WHERE conversation_id = $1
        ORDER BY created_at ASC
        LIMIT $2
        "#,
    )
    .bind(conversation_id)
    .bind(limit)
    .fetch_all(pool)
    .await
}

// ============================================================================
// DOCUMENT QUERIES
// ============================================================================

pub async fn create_document(
    pool: &PgPool,
    user_id: &str,
    data: CreateDocument,
) -> Result<Document, sqlx::Error> {
    sqlx::query_as::<_, Document>(
        r#"
        INSERT INTO documents (
            user_id, title, description, file_name, file_size,
            content_type, tags, processing_config
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
        RETURNING id, user_id, title, description, file_name, file_size,
                  content_type, upload_date, status, chunks_count, tags, processing_config
        "#,
    )
    .bind(user_id)
    .bind(&data.title)
    .bind(&data.description)
    .bind(&data.file_name)
    .bind(data.file_size)
    .bind(&data.content_type)
    .bind(&data.tags)
    .bind(&data.processing_config)
    .fetch_one(pool)
    .await
}

pub async fn get_document(pool: &PgPool, id: Uuid) -> Result<Document, sqlx::Error> {
    sqlx::query_as::<_, Document>(
        r#"
        SELECT id, user_id, title, description, file_name, file_size,
               content_type, upload_date, status, chunks_count, tags, processing_config
        FROM documents
        WHERE id = $1
        "#,
    )
    .bind(id)
    .fetch_one(pool)
    .await
}

pub async fn list_documents(
    pool: &PgPool,
    user_id: &str,
    tags: Option<Vec<String>>,
    pagination: &PaginationParams,
) -> Result<PaginatedResponse<Document>, sqlx::Error> {
    let (total_query, list_query) = if let Some(ref tags_filter) = tags {
        (
            sqlx::query_as(
                "SELECT COUNT(*) FROM documents WHERE user_id = $1 AND tags && $2",
            )
            .bind(user_id)
            .bind(tags_filter),
            sqlx::query_as::<_, Document>(
                r#"
                SELECT id, user_id, title, description, file_name, file_size,
                       content_type, upload_date, status, chunks_count, tags, processing_config
                FROM documents
                WHERE user_id = $1 AND tags && $2
                ORDER BY upload_date DESC
                LIMIT $3 OFFSET $4
                "#,
            )
            .bind(user_id)
            .bind(tags_filter)
            .bind(pagination.limit)
            .bind(pagination.offset()),
        )
    } else {
        (
            sqlx::query_as("SELECT COUNT(*) FROM documents WHERE user_id = $1")
                .bind(user_id),
            sqlx::query_as::<_, Document>(
                r#"
                SELECT id, user_id, title, description, file_name, file_size,
                       content_type, upload_date, status, chunks_count, tags, processing_config
                FROM documents
                WHERE user_id = $1
                ORDER BY upload_date DESC
                LIMIT $2 OFFSET $3
                "#,
            )
            .bind(user_id)
            .bind(pagination.limit)
            .bind(pagination.offset()),
        )
    };

    let total: (i64,) = total_query.fetch_one(pool).await?;
    let documents = list_query.fetch_all(pool).await?;

    Ok(PaginatedResponse {
        data: documents,
        pagination: PaginationMeta::new(total.0, pagination.page, pagination.limit),
    })
}

pub async fn update_document_status(
    pool: &PgPool,
    id: Uuid,
    status: &str,
    chunks_count: Option<i32>,
) -> Result<Document, sqlx::Error> {
    sqlx::query_as::<_, Document>(
        r#"
        UPDATE documents
        SET status = $2, chunks_count = COALESCE($3, chunks_count)
        WHERE id = $1
        RETURNING id, user_id, title, description, file_name, file_size,
                  content_type, upload_date, status, chunks_count, tags, processing_config
        "#,
    )
    .bind(id)
    .bind(status)
    .bind(chunks_count)
    .fetch_one(pool)
    .await
}

pub async fn delete_document(pool: &PgPool, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM documents WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

// ============================================================================
// USAGE STATS QUERIES
// ============================================================================

pub async fn create_usage_stat(
    pool: &PgPool,
    data: CreateUsageStat,
) -> Result<UsageStat, sqlx::Error> {
    sqlx::query_as::<_, UsageStat>(
        r#"
        INSERT INTO usage_stats (user_id, event_type, conversation_id, document_id, metrics)
        VALUES ($1, $2, $3, $4, $5)
        RETURNING id, timestamp, user_id, event_type, conversation_id, document_id, metrics
        "#,
    )
    .bind(&data.user_id)
    .bind(&data.event_type)
    .bind(&data.conversation_id)
    .bind(&data.document_id)
    .bind(&data.metrics)
    .fetch_one(pool)
    .await
}

// ============================================================================
// QUALITY METRICS QUERIES
// ============================================================================

pub async fn create_quality_metric(
    pool: &PgPool,
    data: CreateQualityMetric,
) -> Result<QualityMetric, sqlx::Error> {
    sqlx::query_as::<_, QualityMetric>(
        r#"
        INSERT INTO quality_metrics (
            message_id, conversation_id, relevance_score, source_diversity,
            retrieval_precision, chunks_retrieved, retrieval_time_ms,
            generation_time_ms, metadata
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
        RETURNING id, message_id, conversation_id, relevance_score, source_diversity,
                  retrieval_precision, chunks_retrieved, retrieval_time_ms,
                  generation_time_ms, metadata, created_at
        "#,
    )
    .bind(&data.message_id)
    .bind(&data.conversation_id)
    .bind(data.relevance_score)
    .bind(data.source_diversity)
    .bind(data.retrieval_precision)
    .bind(data.chunks_retrieved)
    .bind(data.retrieval_time_ms)
    .bind(data.generation_time_ms)
    .bind(&data.metadata)
    .fetch_one(pool)
    .await
}

pub async fn get_conversation_quality_metrics(
    pool: &PgPool,
    conversation_id: Uuid,
) -> Result<Vec<QualityMetric>, sqlx::Error> {
    sqlx::query_as::<_, QualityMetric>(
        r#"
        SELECT id, message_id, conversation_id, relevance_score, source_diversity,
               retrieval_precision, chunks_retrieved, retrieval_time_ms,
               generation_time_ms, metadata, created_at
        FROM quality_metrics
        WHERE conversation_id = $1
        ORDER BY created_at DESC
        "#,
    )
    .bind(conversation_id)
    .fetch_all(pool)
    .await
}
