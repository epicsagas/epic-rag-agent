use axum::routing::get;
use axum_prometheus::PrometheusMetricLayer;
use epic_rag_processor::{Result, Settings};
use std::net::SocketAddr;
use std::sync::Arc;
use tower_http::{
    cors::CorsLayer,
    trace::{DefaultMakeSpan, DefaultOnResponse, TraceLayer},
};
use tracing::Level;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "epic_rag_processor=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Load configuration
    let settings = Settings::new()?;

    tracing::info!(
        "Starting Epic RAG Document Processor v{}",
        env!("CARGO_PKG_VERSION")
    );
    tracing::info!("Server: {}:{}", settings.server.host, settings.server.port);

    // Initialize OpenAI embedder
    tracing::info!("Initializing OpenAI embedder...");
    let embedder = Arc::new(epic_rag_processor::embedder::OpenAIEmbedder::new(
        settings.openai.api_key.clone(),
        Some(settings.openai.embedding_model.clone()),
        Some(settings.openai.max_batch_size),
    )?);

    // Initialize Elasticsearch
    tracing::info!("Initializing Elasticsearch storage...");
    let elasticsearch = Arc::new(
        epic_rag_processor::storage::ElasticsearchStorage::new(
            settings.elasticsearch.url.clone(),
            settings.elasticsearch.index.clone(),
            Some(settings.elasticsearch.bulk_size),
        )
        .await?,
    );

    // Initialize Qdrant
    tracing::info!("Initializing Qdrant storage...");
    let qdrant = Arc::new(
        epic_rag_processor::storage::QdrantStorage::new(
            settings.qdrant.url.clone(),
            settings.qdrant.collection.clone(),
            settings.qdrant.vector_size,
            None, // No batch_size in config
        )
        .await?,
    );

    // Create storage manager
    let storage = Arc::new(epic_rag_processor::storage::StorageManager::new(
        elasticsearch,
        qdrant,
    ));

    // Check storage health
    tracing::info!("Checking storage health...");
    let health = storage.health_check().await?;
    if health.is_healthy() {
        tracing::info!("✓ All storage backends healthy");
    } else {
        tracing::warn!(
            "⚠ Storage health degraded: ES={}, Qdrant={}",
            health.elasticsearch_healthy,
            health.qdrant_healthy
        );
    }

    // Create application state
    let state = epic_rag_processor::api::AppState { storage, embedder };

    // Create Prometheus metrics layer
    let (prometheus_layer, metric_handle) = PrometheusMetricLayer::pair();

    // Build router with all routes
    let app = epic_rag_processor::api::create_router(state)
        // Add metrics endpoint
        .route("/metrics", get(|| async move { metric_handle.render() }))
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(DefaultMakeSpan::new().level(Level::INFO))
                .on_response(DefaultOnResponse::new().level(Level::INFO)),
        )
        .layer(prometheus_layer)
        .layer(CorsLayer::permissive());

    // Create server address
    let addr = SocketAddr::from((
        settings
            .server
            .host
            .parse::<std::net::IpAddr>()
            .map_err(|e| {
                epic_rag_processor::models::ProcessorError::ConfigError(format!(
                    "Invalid host: {}",
                    e
                ))
            })?,
        settings.server.port,
    ));

    tracing::info!("🚀 Server listening on {}", addr);
    tracing::info!("📝 API Documentation:");
    tracing::info!("  POST   /ingest           - Ingest new document");
    tracing::info!("  GET    /ingest/:job_id/status - Get job status");
    tracing::info!("  DELETE /documents/:id    - Delete document");
    tracing::info!("  GET    /health           - Health check");
    tracing::info!("  GET    /metrics          - Prometheus metrics");

    // Start server
    let listener = tokio::net::TcpListener::bind(addr).await.map_err(|e| {
        epic_rag_processor::models::ProcessorError::IoError(std::io::Error::new(
            std::io::ErrorKind::AddrInUse,
            format!("Failed to bind: {}", e),
        ))
    })?;

    axum::serve(listener, app).await.map_err(|e| {
        epic_rag_processor::models::ProcessorError::IoError(std::io::Error::other(format!(
            "Server error: {}",
            e
        )))
    })?;

    Ok(())
}
