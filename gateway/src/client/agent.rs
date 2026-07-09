use reqwest::{Client, StatusCode};
use std::time::Duration;
use tracing::{debug, error, info};

use crate::models::{AppError, AskRequest, AskResponse};

#[derive(Clone)]
pub struct AgentClient {
    client: Client,
    base_url: String,
}

impl AgentClient {
    pub fn new(base_url: String) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .connect_timeout(Duration::from_secs(5))
            .pool_idle_timeout(Duration::from_secs(90))
            .pool_max_idle_per_host(10)
            .build()
            .expect("Failed to create HTTP client");

        Self { client, base_url }
    }

    /// Forward request to Python agent /ask endpoint
    pub async fn ask(&self, request: &AskRequest) -> Result<AskResponse, AppError> {
        let url = format!("{}/ask", self.base_url);

        debug!("Forwarding request to Python agent: {}", url);

        let response = self
            .client
            .post(&url)
            .json(request)
            .send()
            .await
            .map_err(|e| {
                error!("Failed to send request to Python agent: {}", e);
                AppError::from(e)
            })?;

        let status = response.status();

        if status.is_success() {
            let body = response.json::<AskResponse>().await.map_err(|e| {
                error!("Failed to parse Python agent response: {}", e);
                AppError::AgentError(format!("Invalid response format: {}", e))
            })?;

            info!("Successfully received response from Python agent");
            Ok(body)
        } else {
            let error_text = response.text().await.unwrap_or_default();
            error!("Python agent returned error: {} - {}", status, error_text);

            match status {
                StatusCode::BAD_REQUEST => Err(AppError::ValidationError(format!(
                    "Agent validation error: {}",
                    error_text
                ))),
                StatusCode::SERVICE_UNAVAILABLE => Err(AppError::ServiceUnavailable(
                    "Python agent unavailable".to_string(),
                )),
                _ => Err(AppError::AgentError(format!(
                    "Agent returned {}: {}",
                    status, error_text
                ))),
            }
        }
    }

    /// Check health of Python agent
    pub async fn health_check(&self) -> Result<String, AppError> {
        let url = format!("{}/health", self.base_url);

        let response = self.client.get(&url).send().await.map_err(|e| {
            error!("Health check failed: {}", e);
            AppError::ServiceUnavailable("Python agent unreachable".to_string())
        })?;

        if response.status().is_success() {
            Ok("healthy".to_string())
        } else {
            Ok("unhealthy".to_string())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_client_creation() {
        let client = AgentClient::new("http://localhost:8000".to_string());
        assert_eq!(client.base_url, "http://localhost:8000");
    }
}
