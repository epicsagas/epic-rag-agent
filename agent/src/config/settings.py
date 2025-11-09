"""Application configuration management using Pydantic Settings."""

from typing import Optional

from pydantic import Field
from pydantic_settings import BaseSettings, SettingsConfigDict


class Settings(BaseSettings):
    """Application settings loaded from environment variables."""

    model_config = SettingsConfigDict(
        env_file=".env",
        env_file_encoding="utf-8",
        case_sensitive=False,
    )

    # LLM Provider Configuration
    llm_provider: str = Field(
        default="openai",
        description="LLM provider: openai, gemini, ollama, lmstudio",
    )
    llm_model: Optional[str] = Field(
        default=None,
        description="Model name (provider-specific default if not set)",
    )
    llm_temperature: float = Field(
        default=0.7,
        description="Sampling temperature",
        ge=0.0,
        le=2.0,
    )

    # OpenAI Configuration
    openai_api_key: Optional[str] = Field(
        default=None,
        description="OpenAI API key for LLM calls",
    )

    # Gemini Configuration
    gemini_api_key: Optional[str] = Field(
        default=None,
        description="Google Gemini API key",
    )

    # Ollama Configuration
    ollama_base_url: str = Field(
        default="http://localhost:11434",
        description="Ollama server URL",
    )

    # LMStudio Configuration
    lmstudio_base_url: str = Field(
        default="http://localhost:1234/v1",
        description="LMStudio server URL",
    )

    # Search Infrastructure
    elasticsearch_url: str = Field(
        default="http://localhost:9200",
        description="Elasticsearch cluster URL",
    )
    qdrant_url: str = Field(
        default="http://localhost:6333",
        description="Qdrant vector database URL",
    )

    # Application Settings
    log_level: str = Field(default="INFO", description="Logging level")
    api_host: str = Field(default="0.0.0.0", description="API server host")
    api_port: int = Field(default=8000, description="API server port")

    # gRPC Configuration (Phase 7.4)
    use_grpc: bool = Field(
        default=False,
        description="Enable gRPC server alongside REST API",
    )
    grpc_host: str = Field(default="0.0.0.0", description="gRPC server host")
    grpc_port: int = Field(default=50051, description="gRPC server port")

    # Index Names
    elasticsearch_index: str = Field(
        default="documents",
        description="Elasticsearch index name",
    )
    qdrant_collection: str = Field(
        default="embeddings",
        description="Qdrant collection name",
    )

    # Search Configuration
    top_k_results: int = Field(default=10, description="Number of results to retrieve")
    hybrid_search_weight_bm25: float = Field(
        default=0.5,
        description="Weight for BM25 scores in hybrid search",
        ge=0.0,
        le=1.0,
    )
    hybrid_search_weight_vector: float = Field(
        default=0.5,
        description="Weight for vector scores in hybrid search",
        ge=0.0,
        le=1.0,
    )

    def get_llm_config(self) -> dict:
        """Get LLM configuration based on selected provider.

        Returns:
            Dictionary with provider-specific configuration

        Raises:
            ValueError: If required configuration is missing
        """
        provider = self.llm_provider.lower()

        config = {
            "model": self.llm_model,
            "temperature": self.llm_temperature,
        }

        if provider == "openai":
            if not self.openai_api_key:
                raise ValueError("OPENAI_API_KEY is required for OpenAI provider")
            config["api_key"] = self.openai_api_key

        elif provider == "gemini":
            if not self.gemini_api_key:
                raise ValueError("GEMINI_API_KEY is required for Gemini provider")
            config["api_key"] = self.gemini_api_key

        elif provider == "ollama":
            config["base_url"] = self.ollama_base_url

        elif provider == "lmstudio":
            config["base_url"] = self.lmstudio_base_url

        else:
            raise ValueError(f"Unsupported LLM provider: {provider}")

        return config


# Global settings instance
settings = Settings()
