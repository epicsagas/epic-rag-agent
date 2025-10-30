use axum::{
    routing::{get, post},
    Router,
};
use epic_rag_processor::{Settings, Result};
use std::net::SocketAddr;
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

    tracing::info!("Starting Epic RAG Document Processor");
    tracing::info!("Server: {}:{}", settings.server.host, settings.server.port);

    // Build router
    let app = Router::new()
        .route("/health", get(health_check))
        .route("/ingest", post(ingest_placeholder))
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(DefaultMakeSpan::new().level(Level::INFO))
                .on_response(DefaultOnResponse::new().level(Level::INFO)),
        )
        .layer(CorsLayer::permissive());

    // Create server address
    let addr = SocketAddr::from((
        settings.server.host.parse::<std::net::IpAddr>().unwrap(),
        settings.server.port,
    ));

    tracing::info!("Listening on {}", addr);

    // Start server
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();

    Ok(())
}

async fn health_check() -> &'static str {
    "healthy"
}

async fn ingest_placeholder() -> &'static str {
    "Document ingestion endpoint (coming soon)"
}
