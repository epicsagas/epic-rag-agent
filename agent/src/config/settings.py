"""Application configuration management using Pydantic Settings."""

from pydantic import Field
from pydantic_settings import BaseSettings, SettingsConfigDict


class Settings(BaseSettings):
    """Application settings loaded from environment variables."""

    model_config = SettingsConfigDict(
        env_file=".env",
        env_file_encoding="utf-8",
        case_sensitive=False,
    )

    # LLM Configuration
    openai_api_key: str = Field(
        default="sk-test-key-for-testing",
        description="OpenAI API key for LLM calls",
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


# Global settings instance
settings = Settings()
