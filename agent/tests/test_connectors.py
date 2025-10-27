"""Tests for search connector implementations."""

import pytest
from unittest.mock import AsyncMock, patch

from src.connectors import ElasticsearchConnector, QdrantConnector
from src.models.schemas import Document


class TestElasticsearchConnector:
    """Tests for Elasticsearch connector."""

    @pytest.fixture
    def es_connector(self):
        """Create Elasticsearch connector instance."""
        return ElasticsearchConnector(
            url="http://localhost:9200",
            index_name="test_index",
        )

    @pytest.mark.asyncio
    async def test_search_returns_documents(self, es_connector, sample_documents):
        """Test that search returns formatted documents."""
        mock_response = {
            "hits": {
                "hits": [
                    {
                        "_id": doc.id,
                        "_score": doc.score,
                        "_source": {
                            "content": doc.content,
                            "metadata": doc.metadata,
                        },
                    }
                    for doc in sample_documents
                ]
            }
        }

        with patch.object(es_connector, "client") as mock_client:
            mock_client.search = AsyncMock(return_value=mock_response)
            results = await es_connector.search("test query", top_k=10)

        assert len(results) == len(sample_documents)
        assert all(isinstance(doc, Document) for doc in results)
        assert results[0].id == sample_documents[0].id

    @pytest.mark.asyncio
    async def test_search_handles_empty_results(self, es_connector):
        """Test search with no results."""
        mock_response = {"hits": {"hits": []}}

        with patch.object(es_connector, "client") as mock_client:
            mock_client.search = AsyncMock(return_value=mock_response)
            results = await es_connector.search("test query")

        assert len(results) == 0

    @pytest.mark.asyncio
    async def test_index_document_success(self, es_connector, sample_documents):
        """Test successful document indexing."""
        doc = sample_documents[0]

        with patch.object(es_connector, "client") as mock_client:
            mock_client.index = AsyncMock()
            result = await es_connector.index_document(doc)

        assert result is True
        mock_client.index.assert_called_once()


class TestQdrantConnector:
    """Tests for Qdrant connector."""

    @pytest.fixture
    def qdrant_connector(self, mock_openai_api_key):
        """Create Qdrant connector instance."""
        return QdrantConnector(
            url="http://localhost:6333",
            collection_name="test_collection",
            api_key=mock_openai_api_key,
        )

    @pytest.mark.asyncio
    async def test_search_returns_documents(self, qdrant_connector, sample_documents):
        """Test that vector search returns documents."""
        # Mock embedding generation
        with patch.object(qdrant_connector.embeddings, "aembed_query") as mock_embed:
            mock_embed.return_value = [0.1] * 1536

            # Mock Qdrant search
            mock_results = [
                type("SearchResult", (), {
                    "id": doc.id,
                    "score": doc.score,
                    "payload": {"content": doc.content, "metadata": doc.metadata},
                })()
                for doc in sample_documents
            ]

            with patch.object(qdrant_connector, "client") as mock_client:
                mock_client.search = AsyncMock(return_value=mock_results)
                results = await qdrant_connector.search("test query", top_k=10)

        assert len(results) == len(sample_documents)
        assert all(isinstance(doc, Document) for doc in results)

    @pytest.mark.asyncio
    async def test_create_collection_success(self, qdrant_connector):
        """Test collection creation."""
        mock_collections = type("Collections", (), {"collections": []})()

        with patch.object(qdrant_connector, "client") as mock_client:
            mock_client.get_collections = AsyncMock(return_value=mock_collections)
            mock_client.create_collection = AsyncMock()
            result = await qdrant_connector.create_collection()

        assert result is True
        mock_client.create_collection.assert_called_once()
