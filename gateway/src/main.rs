use axum::{
    middleware as axum_middleware,
    routing::{delete, get, post},
    Router,
};
use axum_prometheus::PrometheusMetricLayer;
use std::sync::Arc;
use tower_http::trace::TraceLayer;
use tracing::info;

// Use the library modules
use epic_rag_gateway::{
    auth::auth_middleware,
    cache::RedisClient,
    client::AgentClient,
    db::create_pool,
    middleware::{configure_cors, rate_limit::rate_limit_middleware, RateLimitLayer},
    models::AppConfig,
    routes::{
        // Core routes
        ask_handler,
        // User management routes (Phase 6)
        assign_role_endpoint,
        // Auth routes (Phase 6)
        change_password,
        check_user_permission,
        // Conversation routes
        create_conversation,
        deactivate_user_admin,
        delete_account,
        delete_conversation,
        // Document routes
        delete_document,
        get_audit_logs,
        get_conversation,
        get_conversation_messages,
        get_current_user,
        get_document,
        get_document_status,
        get_my_profile,
        get_profile,
        // Config & Analytics routes
        get_quality_metrics,
        get_rag_config,
        get_usage_analytics,
        get_user,
        get_user_permissions_endpoint,
        get_user_roles_endpoint,
        health_handler,
        list_conversations,
        list_documents,
        list_roles,
        list_users,
        login,
        logout,
        logout_all,
        refresh_token,
        register,
        remove_role_endpoint,
        request_password_reset,
        resend_verification,
        reset_password,
        update_my_profile,
        update_profile,
        update_rag_config,
        update_user,
        upload_document,
        verify_email,
    },
    telemetry::{init_tracer, shutdown_tracer},
    websocket::websocket_handler,
    AppState,
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize OpenTelemetry tracer (must be first for proper trace context)
    init_tracer()?;
    info!("OpenTelemetry tracer initialized");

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

    // Create Redis client (optional - gracefully handles connection failures)
    let redis_client = match std::env::var("REDIS_URL") {
        Ok(redis_url) => match RedisClient::new(&redis_url).await {
            Ok(client) => {
                info!("Redis connection established successfully");
                Some(client)
            }
            Err(e) => {
                tracing::warn!("Failed to connect to Redis: {}. Caching disabled.", e);
                None
            }
        },
        Err(_) => {
            info!("REDIS_URL not configured. Caching disabled.");
            None
        }
    };

    // Create rate limiter
    let rate_limiter = RateLimitLayer::new(config.rate_limit_rpm);

    // Create shared state
    let state = AppState {
        config: Arc::new(config.clone()),
        agent_client,
        db_pool,
        redis_client,
    };

    // Create Prometheus metrics layer
    let (prometheus_layer, metric_handle) = PrometheusMetricLayer::pair();

    // Build router
    let app =
        Router::new()
            // Public routes (no auth required)
            .route("/health", get(health_handler))
            .route("/metrics", get(|| async move { metric_handle.render() }))
            // ============================================================================
            // Phase 6: Authentication Routes (Public)
            // ============================================================================
            .route("/api/v1/auth/register", post(register))
            .route("/api/v1/auth/login", post(login))
            .route("/api/v1/auth/refresh", post(refresh_token))
            .route("/api/v1/auth/verify-email", post(verify_email))
            .route(
                "/api/v1/auth/request-password-reset",
                post(request_password_reset),
            )
            .route("/api/v1/auth/reset-password", post(reset_password))
            // ============================================================================
            // Phase 6: Authentication Routes (Protected)
            // ============================================================================
            .route(
                "/api/v1/auth/logout",
                post(logout).layer(axum_middleware::from_fn_with_state(
                    state.clone(),
                    auth_middleware,
                )),
            )
            .route(
                "/api/v1/auth/logout-all",
                post(logout_all).layer(axum_middleware::from_fn_with_state(
                    state.clone(),
                    auth_middleware,
                )),
            )
            .route(
                "/api/v1/auth/change-password",
                post(change_password).layer(axum_middleware::from_fn_with_state(
                    state.clone(),
                    auth_middleware,
                )),
            )
            .route(
                "/api/v1/auth/resend-verification",
                post(resend_verification).layer(axum_middleware::from_fn_with_state(
                    state.clone(),
                    auth_middleware,
                )),
            )
            .route(
                "/api/v1/auth/me",
                get(get_current_user).delete(delete_account).layer(
                    axum_middleware::from_fn_with_state(state.clone(), auth_middleware),
                ),
            )
            // ============================================================================
            // Phase 6: User Management Routes (Protected)
            // ============================================================================
            .route(
                "/api/v1/users",
                get(list_users).layer(axum_middleware::from_fn_with_state(
                    state.clone(),
                    auth_middleware,
                )),
            )
            .route(
                "/api/v1/users/:user_id",
                get(get_user)
                    .put(update_user)
                    .delete(deactivate_user_admin)
                    .layer(axum_middleware::from_fn_with_state(
                        state.clone(),
                        auth_middleware,
                    )),
            )
            .route(
                "/api/v1/users/me/profile",
                get(get_my_profile).put(update_my_profile).layer(
                    axum_middleware::from_fn_with_state(state.clone(), auth_middleware),
                ),
            )
            .route(
                "/api/v1/users/:user_id/profile",
                get(get_profile)
                    .put(update_profile)
                    .layer(axum_middleware::from_fn_with_state(
                        state.clone(),
                        auth_middleware,
                    )),
            )
            // ============================================================================
            // Phase 6: RBAC Routes (Protected)
            // ============================================================================
            .route(
                "/api/v1/roles",
                get(list_roles).layer(axum_middleware::from_fn_with_state(
                    state.clone(),
                    auth_middleware,
                )),
            )
            .route(
                "/api/v1/users/:user_id/roles",
                get(get_user_roles_endpoint)
                    .post(assign_role_endpoint)
                    .layer(axum_middleware::from_fn_with_state(
                        state.clone(),
                        auth_middleware,
                    )),
            )
            .route(
                "/api/v1/users/:user_id/roles/:role_name",
                delete(remove_role_endpoint).layer(axum_middleware::from_fn_with_state(
                    state.clone(),
                    auth_middleware,
                )),
            )
            .route(
                "/api/v1/users/:user_id/permissions",
                get(get_user_permissions_endpoint).layer(axum_middleware::from_fn_with_state(
                    state.clone(),
                    auth_middleware,
                )),
            )
            .route(
                "/api/v1/users/:user_id/permissions/check",
                post(check_user_permission).layer(axum_middleware::from_fn_with_state(
                    state.clone(),
                    auth_middleware,
                )),
            )
            // ============================================================================
            // Phase 6: Audit Logs (Protected - Admin Only)
            // ============================================================================
            .route(
                "/api/v1/audit-logs",
                get(get_audit_logs).layer(axum_middleware::from_fn_with_state(
                    state.clone(),
                    auth_middleware,
                )),
            )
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
                post(upload_document).get(list_documents).layer(
                    axum_middleware::from_fn_with_state(state.clone(), auth_middleware),
                ),
            )
            .route(
                "/api/v1/documents/:id",
                get(get_document).delete(delete_document).layer(
                    axum_middleware::from_fn_with_state(state.clone(), auth_middleware),
                ),
            )
            .route(
                "/api/v1/documents/:id/status",
                get(get_document_status).layer(axum_middleware::from_fn_with_state(
                    state.clone(),
                    auth_middleware,
                )),
            )
            // ============================================================================
            // Phase 7.6: Document Versioning API
            // ============================================================================
            .nest(
                "/api/v1",
                epic_rag_gateway::routes::versions::version_routes().layer(
                    axum_middleware::from_fn_with_state(state.clone(), auth_middleware),
                ),
            )
            // Conversation management API
            .route(
                "/api/v1/conversations",
                post(create_conversation).get(list_conversations).layer(
                    axum_middleware::from_fn_with_state(state.clone(), auth_middleware),
                ),
            )
            .route(
                "/api/v1/conversations/:id",
                get(get_conversation).delete(delete_conversation).layer(
                    axum_middleware::from_fn_with_state(state.clone(), auth_middleware),
                ),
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
                get(get_rag_config).put(update_rag_config).layer(
                    axum_middleware::from_fn_with_state(state.clone(), auth_middleware),
                ),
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

    // Shutdown telemetry gracefully
    shutdown_tracer().await;
    info!("Gateway server shutdown complete");

    Ok(())
}
