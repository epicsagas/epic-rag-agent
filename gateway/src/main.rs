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
    middleware::{configure_cors, rate_limit::rate_limit_middleware, setup_tracing, RateLimitLayer},
    models::AppConfig,
    routes::{ask_handler, health_handler, login_handler},
    AppState,
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Setup logging
    setup_tracing();

    // Load configuration
    let config = AppConfig::from_env()?;
    info!("Configuration loaded successfully");

    // Create agent client
    let agent_client = AgentClient::new(config.python_agent_url.clone());

    // Create rate limiter
    let rate_limiter = RateLimitLayer::new(config.rate_limit_rpm);

    // Create shared state
    let state = AppState {
        config: Arc::new(config.clone()),
        agent_client,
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
