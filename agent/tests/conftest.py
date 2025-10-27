"""Pytest configuration and shared fixtures."""

import pytest
from unittest.mock import AsyncMock, MagicMock

from src.connectors import ElasticsearchConnector, QdrantConnector
from src.models.schemas import Document


@pytest.fixture
def sample_documents():
    """Sample documents for testing."""
    return [
        Document(
            id="doc1",
            content="Machine learning is a subset of artificial intelligence.",
            metadata={"source": "test", "topic": "AI"},
            score=0.95,
        ),
        Document(
            id="doc2",
            content="RAG combines retrieval and generation for better responses.",
            metadata={"source": "test", "topic": "RAG"},
            score=0.87,
        ),
        Document(
            id="doc3",
            content="Vector databases enable semantic search capabilities.",
            metadata={"source": "test", "topic": "databases"},
            score=0.76,
        ),
    ]


@pytest.fixture
def mock_es_connector():
    """Mock Elasticsearch connector."""
    connector = AsyncMock(spec=ElasticsearchConnector)
    connector.search = AsyncMock(return_value=[])
    connector.index_document = AsyncMock(return_value=True)
    connector.health_check = AsyncMock(return_value=True)
    return connector


@pytest.fixture
def mock_qdrant_connector():
    """Mock Qdrant connector."""
    connector = AsyncMock(spec=QdrantConnector)
    connector.search = AsyncMock(return_value=[])
    connector.upsert_document = AsyncMock(return_value=True)
    connector.health_check = AsyncMock(return_value=True)
    return connector


@pytest.fixture
def mock_openai_api_key():
    """Mock OpenAI API key for testing."""
    return "sk-test-fake-api-key-for-testing"
