use serde::Deserialize;
use std::net::SocketAddr;

#[derive(Debug, Clone, Deserialize)]
pub struct AppConfig {
    /// Gateway server configuration
    #[serde(default = "default_host")]
    pub gateway_host: String,

    #[serde(default = "default_port")]
    pub gateway_port: u16,

    /// Python agent URL
    #[serde(default = "default_python_agent_url")]
    pub python_agent_url: String,

    /// JWT configuration
    pub jwt_secret: String,

    #[serde(default = "default_jwt_expiration")]
    pub jwt_expiration_hours: i64,

    /// Rate limiting
    #[serde(default = "default_rate_limit")]
    pub rate_limit_rpm: u32,

    /// CORS
    #[serde(default = "default_cors_origins")]
    pub cors_allowed_origins: Vec<String>,

    /// Metrics
    #[serde(default = "default_metrics_enabled")]
    pub metrics_enabled: bool,
}

impl AppConfig {
    pub fn from_env() -> Result<Self, config::ConfigError> {
        dotenvy::dotenv().ok();

        let mut settings = config::Config::builder()
            .add_source(config::Environment::default())
            .build()?;

        // Handle CORS_ALLOWED_ORIGINS as comma-separated string
        if let Ok(cors_str) = std::env::var("CORS_ALLOWED_ORIGINS") {
            let origins: Vec<String> = cors_str
                .split(',')
                .map(|s| s.trim().to_string())
                .collect();
            settings = config::Config::builder()
                .add_source(settings)
                .set_override("cors_allowed_origins", origins)?
                .build()?;
        }

        settings.try_deserialize()
    }

    pub fn socket_addr(&self) -> SocketAddr {
        format!("{}:{}", self.gateway_host, self.gateway_port)
            .parse()
            .expect("Invalid socket address")
    }
}

fn default_host() -> String {
    "0.0.0.0".to_string()
}

fn default_port() -> u16 {
    8080
}

fn default_python_agent_url() -> String {
    "http://localhost:8000".to_string()
}

fn default_jwt_expiration() -> i64 {
    24
}

fn default_rate_limit() -> u32 {
    60
}

fn default_cors_origins() -> Vec<String> {
    vec!["http://localhost:3000".to_string()]
}

fn default_metrics_enabled() -> bool {
    true
}
