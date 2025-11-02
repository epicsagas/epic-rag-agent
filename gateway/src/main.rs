use axum::{
    middleware as axum_middleware,
    routing::{get, post},
    Router,
};
use std::sync::Arc;
use tower_http::trace::TraceLayer;
use tracing::info;
use axum_prometheus::PrometheusMetricLayer;

// Use the library modules
use epic_rag_gateway::{
    auth::auth_middleware,
    client::AgentClient,
    db::create_pool,
    middleware::{configure_cors, rate_limit::rate_limit_middleware, setup_tracing, RateLimitLayer},
    models::AppConfig,
    routes::{
        ask_handler, create_conversation, delete_conversation, delete_document,
        get_conversation, get_conversation_messages, get_document, get_document_status,
        get_quality_metrics, get_rag_config, get_usage_analytics, health_handler,
        list_conversations, list_documents, login_handler, update_rag_config, upload_document,
    },
    websocket::websocket_handler,
    AppState,
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Setup logging
    setup_tracing();

    // Load configuration
    let config = AppConfig::from_env()?;
    info!("Configuration loaded successfully");

    // Create database pool
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://rag_user:changeme@localhost:5432/epic_rag".to_string());
    let db_pool = create_pool(&database_url).await?;
    info!("Database connection pool created");

    // Create agent client
    let agent_client = AgentClient::new(config.python_agent_url.clone());

    // Create rate limiter
    let rate_limiter = RateLimitLayer::new(config.rate_limit_rpm);

    // Create shared state
    let state = AppState {
        config: Arc::new(config.clone()),
        agent_client,
        db_pool,
    };

    // Create Prometheus metrics layer
    let (prometheus_layer, metric_handle) = PrometheusMetricLayer::pair();

    // Build router
    let app = Router::new()
        // Public routes (no auth required)
        .route("/health", get(health_handler))
        .route("/metrics", get(|| async move { metric_handle.render() }))
        .route("/auth/login", post(login_handler))
        // Protected routes (auth required)
        .route(
            "/ask",
            post(ask_handler)
                .layer(axum_middleware::from_fn_with_state(
                    state.clone(),
                    auth_middleware,
                ))
                .layer(axum_middleware::from_fn_with_state(
                    rate_limiter.limiter(),
                    rate_limit_middleware,
                )),
        )
        // WebSocket route
        .route(
            "/ws/chat",
            get(websocket_handler).layer(axum_middleware::from_fn_with_state(
                state.clone(),
                auth_middleware,
            )),
        )
        // Document management API
        .route(
            "/api/v1/documents",
            post(upload_document)
                .get(list_documents)
                .layer(axum_middleware::from_fn_with_state(
                    state.clone(),
                    auth_middleware,
                )),
        )
        .route(
            "/api/v1/documents/:id",
            get(get_document)
                .delete(delete_document)
                .layer(axum_middleware::from_fn_with_state(
                    state.clone(),
                    auth_middleware,
                )),
        )
        .route(
            "/api/v1/documents/:id/status",
            get(get_document_status).layer(axum_middleware::from_fn_with_state(
                state.clone(),
                auth_middleware,
            )),
        )
        // Conversation management API
        .route(
            "/api/v1/conversations",
            post(create_conversation)
                .get(list_conversations)
                .layer(axum_middleware::from_fn_with_state(
                    state.clone(),
                    auth_middleware,
                )),
        )
        .route(
            "/api/v1/conversations/:id",
            get(get_conversation)
                .delete(delete_conversation)
                .layer(axum_middleware::from_fn_with_state(
                    state.clone(),
                    auth_middleware,
                )),
        )
        .route(
            "/api/v1/conversations/:id/messages",
            get(get_conversation_messages).layer(axum_middleware::from_fn_with_state(
                state.clone(),
                auth_middleware,
            )),
        )
        // Config API
        .route(
            "/api/v1/config/rag",
            get(get_rag_config)
                .put(update_rag_config)
                .layer(axum_middleware::from_fn_with_state(
                    state.clone(),
                    auth_middleware,
                )),
        )
        // Analytics API
        .route(
            "/api/v1/analytics/usage",
            get(get_usage_analytics).layer(axum_middleware::from_fn_with_state(
                state.clone(),
                auth_middleware,
            )),
        )
        .route(
            "/api/v1/analytics/quality/:conversation_id",
            get(get_quality_metrics).layer(axum_middleware::from_fn_with_state(
                state.clone(),
                auth_middleware,
            )),
        )
        // Global middleware
        .layer(TraceLayer::new_for_http())
        .layer(prometheus_layer)
        .layer(configure_cors(config.cors_allowed_origins.clone()))
        .with_state(state);

    // Start server
    let addr = config.socket_addr();
    info!("🚀 Gateway server starting on {}", addr);
    info!("📍 Python agent URL: {}", config.python_agent_url);
    info!("🔐 JWT authentication enabled");
    info!("🚦 Rate limit: {} requests/minute", config.rate_limit_rpm);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
