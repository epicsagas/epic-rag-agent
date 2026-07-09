use crate::cache::cache_key::CacheKey;
use crate::cache::cache_types::CachedQueryResult;
use crate::models::{AppError, AskRequest, AskResponse};
use crate::AppState;
use axum::{
    body::Body,
    extract::{Request, State},
    http::StatusCode,
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;
use tracing::{debug, info};

/// TTL for cached query results (1 hour)
const QUERY_CACHE_TTL_SECONDS: u64 = 3600;

/// Cache middleware for /ask endpoint
///
/// This middleware:
/// 1. Checks if Redis is available
/// 2. Generates cache key from query parameters
/// 3. Attempts to retrieve cached result
/// 4. On cache hit: returns cached response
/// 5. On cache miss: forwards request, caches response, returns response
pub async fn query_cache_middleware(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Result<Response, AppError> {
    // Check if Redis is available
    let redis_client = match &state.redis_client {
        Some(client) => client,
        None => {
            // Redis not available, forward request without caching
            debug!("Redis not available, bypassing cache");
            return Ok(next.run(request).await);
        }
    };

    // Extract request body
    let (parts, body) = request.into_parts();
    let bytes = axum::body::to_bytes(body, usize::MAX)
        .await
        .map_err(|e| AppError::ValidationError(format!("Failed to read request body: {}", e)))?;

    // Parse request body
    let ask_request: AskRequest = serde_json::from_slice(&bytes)
        .map_err(|e| AppError::ValidationError(format!("Invalid request format: {}", e)))?;

    // Generate cache key
    let cache_key = CacheKey::query(
        &ask_request.query,
        ask_request.top_k.unwrap_or(10),
        ask_request.temperature.unwrap_or(0.7),
        ask_request.use_hybrid_search,
    );

    // Try to get cached result
    match redis_client.get::<CachedQueryResult>(&cache_key).await {
        Ok(Some(cached_result)) => {
            // Cache HIT - return cached response
            info!("Cache HIT for query: {}", ask_request.query);

            let response = AskResponse {
                answer: cached_result.response,
                sources: cached_result
                    .sources
                    .iter()
                    .map(|s| crate::models::response::SourceDocument {
                        content: s.content.clone(),
                        score: Some(s.score),
                        metadata: s.metadata.clone().map(|v| {
                            if let serde_json::Value::Object(m) = v {
                                m.into_iter().collect()
                            } else {
                                std::collections::HashMap::new()
                            }
                        }),
                    })
                    .collect(),
                metadata: Some(
                    vec![
                        ("cached".to_string(), json!(true)),
                        (
                            "cache_age_seconds".to_string(),
                            json!((chrono::Utc::now() - cached_result.created_at).num_seconds()),
                        ),
                        (
                            "original_metadata".to_string(),
                            json!(cached_result.metadata),
                        ),
                    ]
                    .into_iter()
                    .collect(),
                ),
            };

            return Ok(Json(response).into_response());
        }
        Ok(None) => {
            // Cache MISS - forward request
            debug!("Cache MISS for query: {}", ask_request.query);
        }
        Err(e) => {
            // Cache error - log and continue
            tracing::warn!("Cache retrieval error: {}. Continuing without cache.", e);
        }
    }

    // Reconstruct request with original body
    let request = Request::from_parts(parts, Body::from(bytes));

    // Forward request to handler
    let response = next.run(request).await;

    // Extract response status and body
    let (parts, body) = response.into_parts();
    let bytes = axum::body::to_bytes(body, usize::MAX)
        .await
        .map_err(|e| AppError::InternalError(format!("Failed to read response body: {}", e)))?;

    // If response is successful, cache it
    if parts.status == StatusCode::OK {
        match serde_json::from_slice::<AskResponse>(&bytes) {
            Ok(ask_response) => {
                // Create cached result
                let cached_result = CachedQueryResult {
                    query: ask_request.query.clone(),
                    response: ask_response.answer.clone(),
                    sources: ask_response
                        .sources
                        .iter()
                        .enumerate()
                        .map(|(i, src)| crate::cache::cache_types::Source {
                            document_id: format!("doc_{}", i),
                            content: src.content.clone(),
                            score: src.score.unwrap_or(1.0),
                            metadata: src.metadata.as_ref().map(|m| {
                                serde_json::to_value(m).unwrap_or(serde_json::Value::Null)
                            }),
                        })
                        .collect(),
                    metadata: crate::cache::cache_types::QueryMetadata {
                        top_k: ask_request.top_k.unwrap_or(10),
                        temperature: ask_request.temperature.unwrap_or(0.7),
                        use_hybrid_search: ask_request.use_hybrid_search,
                        search_latency_ms: 0,
                        generation_latency_ms: 0,
                        total_latency_ms: 0,
                    },
                    created_at: chrono::Utc::now(),
                };

                // Cache the result (fire and forget)
                if let Err(e) = redis_client
                    .set(&cache_key, &cached_result, QUERY_CACHE_TTL_SECONDS)
                    .await
                {
                    tracing::warn!("Failed to cache query result: {}", e);
                }

                info!("Cached query result for: {}", ask_request.query);
            }
            Err(e) => {
                tracing::warn!("Failed to parse response for caching: {}", e);
            }
        }
    }

    // Reconstruct and return response
    Ok(Response::from_parts(parts, Body::from(bytes)))
}

/// Invalidate cache for specific query
pub async fn invalidate_query_cache(
    redis_client: &crate::cache::RedisClient,
    query: &str,
    top_k: usize,
    temperature: f32,
    use_hybrid: bool,
) -> anyhow::Result<()> {
    let cache_key = CacheKey::query(query, top_k, temperature, use_hybrid);
    redis_client.delete(&cache_key).await?;
    info!("Invalidated cache for query: {}", query);
    Ok(())
}

/// Invalidate all query caches (useful after document updates)
pub async fn invalidate_all_query_caches(
    redis_client: &crate::cache::RedisClient,
) -> anyhow::Result<u64> {
    let pattern = "query:v1:*";
    let count = redis_client.delete_pattern(pattern).await?;
    info!("Invalidated {} query cache entries", count);
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cache_key_consistency() {
        let key1 = CacheKey::query("What is RAG?", 10, 0.7, true);
        let key2 = CacheKey::query("What is RAG?", 10, 0.7, true);
        let key3 = CacheKey::query("What is rag?", 10, 0.7, true); // Case insensitive

        assert_eq!(key1, key2, "Same query should generate same cache key");
        assert_eq!(key1, key3, "Case insensitive queries should have same key");
    }

    #[test]
    fn test_cache_key_parameters() {
        let key1 = CacheKey::query("What is RAG?", 10, 0.7, true);
        let key2 = CacheKey::query("What is RAG?", 20, 0.7, true); // Different top_k
        let key3 = CacheKey::query("What is RAG?", 10, 0.9, true); // Different temperature
        let key4 = CacheKey::query("What is RAG?", 10, 0.7, false); // Different hybrid flag

        assert_ne!(key1, key2, "Different top_k should generate different keys");
        assert_ne!(
            key1, key3,
            "Different temperature should generate different keys"
        );
        assert_ne!(
            key1, key4,
            "Different hybrid flag should generate different keys"
        );
    }
}
