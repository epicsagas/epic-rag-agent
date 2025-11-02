use axum::{extract::State, response::Json};
use serde::{Deserialize, Serialize};
use tracing::info;

use crate::{auth::Claims, models::AppError, AppState};

// ============================================================================
// REQUEST/RESPONSE TYPES
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RagConfig {
    pub chunking: ChunkingConfig,
    pub retrieval: RetrievalConfig,
    pub generation: GenerationConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChunkingConfig {
    pub default_strategy: String,
    pub max_tokens: u32,
    pub overlap: u32,
    pub preserve_sentences: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetrievalConfig {
    pub max_results: u32,
    pub similarity_threshold: f32,
    pub bm25_weight: f32,
    pub vector_weight: f32,
    pub rerank_enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerationConfig {
    pub model: String,
    pub temperature: f32,
    pub max_tokens: u32,
    pub stream: bool,
}

#[derive(Debug, Deserialize)]
pub struct UpdateConfigRequest {
    pub chunking: Option<ChunkingConfig>,
    pub retrieval: Option<RetrievalConfig>,
    pub generation: Option<GenerationConfig>,
}

#[derive(Debug, Serialize)]
pub struct UpdateConfigResponse {
    pub message: String,
    pub updated_fields: Vec<String>,
}

// ============================================================================
// HANDLERS
// ============================================================================

/// GET /api/v1/config/rag - Get RAG configuration
pub async fn get_rag_config(
    State(_state): State<AppState>,
    _claims: Claims,
) -> Result<Json<RagConfig>, AppError> {
    // TODO: Load from persistent storage or config service
    // For now, return default configuration

    let config = RagConfig {
        chunking: ChunkingConfig {
            default_strategy: "semantic".to_string(),
            max_tokens: 512,
            overlap: 50,
            preserve_sentences: true,
        },
        retrieval: RetrievalConfig {
            max_results: 5,
            similarity_threshold: 0.7,
            bm25_weight: 0.4,
            vector_weight: 0.6,
            rerank_enabled: true,
        },
        generation: GenerationConfig {
            model: "gpt-4-turbo".to_string(),
            temperature: 0.7,
            max_tokens: 2000,
            stream: true,
        },
    };

    Ok(Json(config))
}

/// PUT /api/v1/config/rag - Update RAG configuration
pub async fn update_rag_config(
    State(_state): State<AppState>,
    _claims: Claims,
    Json(req): Json<UpdateConfigRequest>,
) -> Result<Json<UpdateConfigResponse>, AppError> {
    let mut updated_fields = Vec::new();

    // TODO: Persist configuration changes to database or config service
    // For now, just track what would be updated

    if req.chunking.is_some() {
        updated_fields.push("chunking.*".to_string());
        info!("Chunking config updated");
    }

    if req.retrieval.is_some() {
        updated_fields.push("retrieval.*".to_string());
        info!("Retrieval config updated");
    }

    if req.generation.is_some() {
        updated_fields.push("generation.*".to_string());
        info!("Generation config updated");
    }

    Ok(Json(UpdateConfigResponse {
        message: "Configuration updated successfully".to_string(),
        updated_fields,
    }))
}
