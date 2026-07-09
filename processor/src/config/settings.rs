use crate::models::{ChunkConfig, ChunkingStrategy, ProcessorError, Result};
use config::{Config, ConfigError, Environment, File};
use serde::Deserialize;
use std::path::Path;

#[derive(Debug, Clone, Deserialize)]
pub struct Settings {
    pub server: ServerConfig,
    pub openai: OpenAIConfig,
    pub elasticsearch: ElasticsearchConfig,
    pub qdrant: QdrantConfig,
    pub chunking: ChunkingConfig,
    pub processing: ProcessingConfig,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct OpenAIConfig {
    pub api_key: String,
    pub embedding_model: String,
    pub max_batch_size: usize,
    pub timeout_seconds: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ElasticsearchConfig {
    pub url: String,
    pub index: String,
    pub bulk_size: usize,
}

#[derive(Debug, Clone, Deserialize)]
pub struct QdrantConfig {
    pub url: String,
    pub collection: String,
    pub vector_size: usize,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ChunkingConfig {
    pub default_strategy: String,
    pub default_max_tokens: usize,
    pub default_overlap: usize,
    pub preserve_sentences: bool,
}

impl ChunkingConfig {
    pub fn to_chunk_config(&self) -> ChunkConfig {
        ChunkConfig {
            max_tokens: self.default_max_tokens,
            overlap: self.default_overlap,
            preserve_sentences: self.preserve_sentences,
        }
    }

    pub fn strategy(&self) -> Result<ChunkingStrategy> {
        match self.default_strategy.as_str() {
            "semantic" => Ok(ChunkingStrategy::Semantic),
            "fixed_size" => Ok(ChunkingStrategy::FixedSize),
            "sliding_window" => Ok(ChunkingStrategy::SlidingWindow),
            _ => Err(ProcessorError::ConfigError(format!(
                "Unknown chunking strategy: {}",
                self.default_strategy
            ))),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct ProcessingConfig {
    pub max_concurrent_jobs: usize,
    pub job_timeout_seconds: u64,
    pub temp_upload_dir: String,
}

impl Settings {
    pub fn new() -> Result<Self> {
        Self::from_env()
    }

    pub fn from_env() -> Result<Self> {
        // Load .env file if it exists
        dotenvy::dotenv().ok();

        let mut builder = Config::builder()
            // Set defaults
            .set_default("server.host", "0.0.0.0")?
            .set_default("server.port", 8081)?
            .set_default("openai.embedding_model", "text-embedding-3-small")?
            .set_default("openai.max_batch_size", 100)?
            .set_default("openai.timeout_seconds", 30)?
            .set_default("elasticsearch.url", "http://localhost:9200")?
            .set_default("elasticsearch.index", "rag_documents")?
            .set_default("elasticsearch.bulk_size", 500)?
            .set_default("qdrant.url", "http://localhost:6333")?
            .set_default("qdrant.collection", "rag_embeddings")?
            .set_default("qdrant.vector_size", 1536)?
            .set_default("chunking.default_strategy", "semantic")?
            .set_default("chunking.default_max_tokens", 512)?
            .set_default("chunking.default_overlap", 50)?
            .set_default("chunking.preserve_sentences", true)?
            .set_default("processing.max_concurrent_jobs", 10)?
            .set_default("processing.job_timeout_seconds", 300)?
            .set_default("processing.temp_upload_dir", "/tmp/processor_uploads")?
            // Add environment variables with PROCESSOR_ prefix
            // Use _ (single underscore) as separator for nested config
            .add_source(Environment::with_prefix("PROCESSOR").separator("_"));

        // Read OPENAI_API_KEY directly (without PROCESSOR_ prefix)
        if let Ok(api_key) = std::env::var("OPENAI_API_KEY") {
            builder = builder.set_override("openai.api_key", api_key)?;
        }

        let config = builder
            .build()
            .map_err(|e| ProcessorError::ConfigError(e.to_string()))?;

        config
            .try_deserialize()
            .map_err(|e| ProcessorError::ConfigError(e.to_string()))
    }

    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self> {
        let config = Config::builder()
            .add_source(File::from(path.as_ref()))
            .build()
            .map_err(|e| ProcessorError::ConfigError(e.to_string()))?;

        config
            .try_deserialize()
            .map_err(|e| ProcessorError::ConfigError(e.to_string()))
    }
}

impl From<ConfigError> for ProcessorError {
    fn from(err: ConfigError) -> Self {
        ProcessorError::ConfigError(err.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_settings() {
        // `openai.api_key` has no default and is only sourced from the
        // environment, so provide it here to keep the test hermetic (CI has
        // no OPENAI_API_KEY set). We assert the built-in defaults still apply.
        std::env::set_var("OPENAI_API_KEY", "test-key-for-settings");
        let settings = Settings::from_env();
        assert!(settings.is_ok());

        let settings = settings.unwrap();
        assert_eq!(settings.server.host, "0.0.0.0");
        assert_eq!(settings.server.port, 8081);
        assert_eq!(settings.openai.embedding_model, "text-embedding-3-small");
    }

    #[test]
    fn test_chunking_config_conversion() {
        let chunking_config = ChunkingConfig {
            default_strategy: "semantic".to_string(),
            default_max_tokens: 512,
            default_overlap: 50,
            preserve_sentences: true,
        };

        let chunk_config = chunking_config.to_chunk_config();
        assert_eq!(chunk_config.max_tokens, 512);
        assert_eq!(chunk_config.overlap, 50);
        assert!(chunk_config.preserve_sentences);
    }

    #[test]
    fn test_chunking_strategy_parsing() {
        let config = ChunkingConfig {
            default_strategy: "semantic".to_string(),
            default_max_tokens: 512,
            default_overlap: 50,
            preserve_sentences: true,
        };
        assert_eq!(config.strategy().unwrap(), ChunkingStrategy::Semantic);

        let config = ChunkingConfig {
            default_strategy: "fixed_size".to_string(),
            default_max_tokens: 512,
            default_overlap: 50,
            preserve_sentences: true,
        };
        assert_eq!(config.strategy().unwrap(), ChunkingStrategy::FixedSize);

        let config = ChunkingConfig {
            default_strategy: "invalid".to_string(),
            default_max_tokens: 512,
            default_overlap: 50,
            preserve_sentences: true,
        };
        assert!(config.strategy().is_err());
    }
}
