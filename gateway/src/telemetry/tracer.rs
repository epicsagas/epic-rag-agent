/// OpenTelemetry tracer initialization and configuration
use anyhow::{Context, Result};
use opentelemetry::global;
use opentelemetry::KeyValue;
use opentelemetry_sdk::trace as sdktrace;
use opentelemetry_sdk::Resource;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

/// Initialize OpenTelemetry tracer with OTLP exporter
///
/// Reads configuration from environment variables:
/// - `OTEL_SERVICE_NAME`: Service name (default: "epic-rag-gateway")
/// - `OTEL_EXPORTER_OTLP_ENDPOINT`: OTLP endpoint (default: "http://localhost:4317")
/// - `OTEL_TRACES_SAMPLER`: Sampling strategy (default: "always_on")
/// - `RUST_LOG`: Log level filter
pub fn init_tracer() -> Result<()> {
    // Get configuration from environment
    let service_name = std::env::var("OTEL_SERVICE_NAME")
        .unwrap_or_else(|_| "epic-rag-gateway".to_string());

    // Set endpoint via environment variable (used by exporter automatically)
    if std::env::var("OTEL_EXPORTER_OTLP_ENDPOINT").is_err() {
        std::env::set_var("OTEL_EXPORTER_OTLP_ENDPOINT", "http://localhost:4317");
    }

    let endpoint = std::env::var("OTEL_EXPORTER_OTLP_ENDPOINT")
        .unwrap_or_else(|_| "http://localhost:4317".to_string());

    tracing::info!(
        "Initializing OpenTelemetry tracer: service={}, endpoint={}",
        service_name,
        endpoint
    );

    // Create OTLP pipeline - exporter reads endpoint from env var
    let tracer = opentelemetry_otlp::new_pipeline()
        .tracing()
        .with_exporter(opentelemetry_otlp::new_exporter().tonic())
        .with_trace_config(
            sdktrace::config().with_resource(Resource::new(vec![
                KeyValue::new("service.name", service_name.clone()),
                KeyValue::new("service.version", env!("CARGO_PKG_VERSION")),
                KeyValue::new("deployment.environment", get_environment()),
            ])),
        )
        .install_simple()
        .context("Failed to install OpenTelemetry tracer")?;

    // Create tracing subscriber with OpenTelemetry layer
    let telemetry = tracing_opentelemetry::layer().with_tracer(tracer);

    // Create env filter for log levels
    let env_filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));

    // Initialize subscriber with multiple layers
    tracing_subscriber::registry()
        .with(env_filter)
        .with(tracing_subscriber::fmt::layer().with_target(true))
        .with(telemetry)
        .try_init()
        .context("Failed to initialize tracing subscriber")?;

    tracing::info!("OpenTelemetry tracer initialized successfully");

    Ok(())
}

/// Shutdown the tracer provider and flush remaining spans
pub async fn shutdown_tracer() {
    tracing::info!("Shutting down OpenTelemetry tracer");

    // Flush any remaining spans
    global::shutdown_tracer_provider();

    tracing::info!("OpenTelemetry tracer shutdown complete");
}

/// Get deployment environment from ENVIRONMENT variable
fn get_environment() -> String {
    std::env::var("ENVIRONMENT")
        .unwrap_or_else(|_| "development".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_environment_default() {
        std::env::remove_var("ENVIRONMENT");
        assert_eq!(get_environment(), "development");
    }

    #[test]
    fn test_get_environment_production() {
        std::env::set_var("ENVIRONMENT", "production");
        assert_eq!(get_environment(), "production");
        std::env::remove_var("ENVIRONMENT");
    }
}
