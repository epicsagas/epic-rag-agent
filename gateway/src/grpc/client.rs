/// gRPC client for Agent communication
///
/// Provides high-performance communication with the Python Agent service
/// using gRPC and Protocol Buffers for reduced latency and payload size.
use anyhow::{Context, Result};
use tonic::metadata::MetadataMap;
use tonic::transport::Channel;
use tracing::{debug, info, warn};

// Include generated protobuf code
pub mod rag {
    // tonic-generated service methods return the 176-byte `tonic::Status` by
    // design. The code is generated, so allow result_large_err here instead
    // of editing the build output.
    #![allow(clippy::result_large_err)]

    tonic::include_proto!("rag");
}

use rag::rag_service_client::RagServiceClient;
use rag::{AskRequest, AskResponse};

/// gRPC client for communicating with Agent
pub struct GrpcAgentClient {
    client: RagServiceClient<Channel>,
}

impl GrpcAgentClient {
    /// Create new gRPC client with connection to Agent
    ///
    /// # Arguments
    /// * `endpoint` - gRPC endpoint URL (e.g., "http://agent:50051")
    ///
    /// # Example
    /// ```no_run
    /// let client = GrpcAgentClient::new("http://agent:50051".to_string()).await?;
    /// ```
    pub async fn new(endpoint: String) -> Result<Self> {
        info!("Connecting to Agent via gRPC: {}", endpoint);

        let channel = Channel::from_shared(endpoint.clone())
            .context("Invalid gRPC endpoint")?
            .connect()
            .await
            .context(format!("Failed to connect to Agent gRPC at {}", endpoint))?;

        let client = RagServiceClient::new(channel);

        info!("gRPC client connected successfully");
        Ok(Self { client })
    }

    /// Send query to Agent via gRPC
    ///
    /// # Arguments
    /// * `query` - User query text
    /// * `user_id` - Optional user identifier
    /// * `session_id` - Optional session identifier
    ///
    /// # Returns
    /// `AskResponse` containing the generated answer and source documents
    ///
    /// # Example
    /// ```no_run
    /// let response = client.ask("What is RAG?", None, None).await?;
    /// println!("Answer: {}", response.answer);
    /// ```
    pub async fn ask(
        &mut self,
        query: &str,
        user_id: Option<String>,
        session_id: Option<String>,
    ) -> Result<AskResponse> {
        debug!("Sending gRPC Ask request: query={}", query);

        let mut request = tonic::Request::new(AskRequest {
            query: query.to_string(),
            user_id,
            session_id,
            metadata: Default::default(),
        });

        // Inject OpenTelemetry trace context into gRPC metadata
        self.inject_trace_context(request.metadata_mut());

        let response = self
            .client
            .ask(request)
            .await
            .context("gRPC Ask request failed")?;

        let inner = response.into_inner();
        debug!(
            "Received gRPC Ask response: answer_length={}, sources_count={}",
            inner.answer.len(),
            inner.sources.len()
        );

        Ok(inner)
    }

    /// Inject OpenTelemetry trace context into gRPC metadata
    ///
    /// This ensures distributed tracing works across the gRPC boundary
    /// by propagating W3C Trace Context via gRPC metadata headers.
    fn inject_trace_context(&self, metadata: &mut MetadataMap) {
        use opentelemetry::global;

        let mut injector = MetadataInjector(metadata);

        global::get_text_map_propagator(|propagator| {
            propagator.inject(&mut injector);
        });

        debug!("Injected OpenTelemetry trace context into gRPC metadata");
    }

    /// Health check via gRPC
    ///
    /// Checks if the Agent gRPC service is healthy and responding.
    ///
    /// # Returns
    /// `true` if service is healthy, `false` otherwise
    pub async fn health_check(&mut self) -> bool {
        use rag::HealthCheckRequest;

        debug!("Performing gRPC health check");

        let request = tonic::Request::new(HealthCheckRequest {
            service: "rag.RAGService".to_string(),
        });

        match self.client.check(request).await {
            Ok(response) => {
                let status = response.into_inner().status;
                let is_healthy =
                    status == rag::health_check_response::ServingStatus::Serving as i32;

                if is_healthy {
                    debug!("gRPC health check: HEALTHY");
                } else {
                    warn!("gRPC health check: UNHEALTHY (status={})", status);
                }

                is_healthy
            }
            Err(e) => {
                warn!("gRPC health check failed: {}", e);
                false
            }
        }
    }
}

/// Adapter to inject OpenTelemetry trace context into gRPC metadata
///
/// Implements the `Injector` trait to set trace propagation headers
/// (traceparent, tracestate) in gRPC metadata.
struct MetadataInjector<'a>(&'a mut MetadataMap);

impl<'a> opentelemetry::propagation::Injector for MetadataInjector<'a> {
    fn set(&mut self, key: &str, value: String) {
        // Convert key to gRPC metadata key format
        if let Ok(metadata_key) = tonic::metadata::MetadataKey::from_bytes(key.as_bytes()) {
            // Convert value to gRPC metadata value
            if let Ok(metadata_value) = tonic::metadata::MetadataValue::try_from(&value) {
                self.0.insert(metadata_key, metadata_value);
                debug!("Set gRPC metadata: {}={}", key, value);
            } else {
                warn!("Failed to convert trace context value: {}", key);
            }
        } else {
            warn!("Failed to convert trace context key: {}", key);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_grpc_client_creation_invalid_endpoint() {
        let result = GrpcAgentClient::new("invalid://endpoint".to_string()).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_metadata_injector() {
        let mut metadata = MetadataMap::new();
        let mut injector = MetadataInjector(&mut metadata);

        use opentelemetry::propagation::Injector;
        injector.set("test-key", "test-value".to_string());

        // Verify metadata was set
        assert!(metadata.get("test-key").is_some());
    }
}
