"""Tests for search connector implementations."""

from unittest.mock import AsyncMock, patch

import pytest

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
    async def test_connect_success(self, qdrant_connector):
        """Test successful connection to Qdrant."""
        mock_collections = type("Collections", (), {"collections": []})()

        with patch("src.connectors.qdrant_client.AsyncQdrantClient") as mock_client_class:
            mock_client = AsyncMock()
            mock_client.get_collections = AsyncMock(return_value=mock_collections)
            mock_client_class.return_value = mock_client

            await qdrant_connector.connect()

            assert qdrant_connector.client is not None
            mock_client.get_collections.assert_called_once()

    @pytest.mark.asyncio
    async def test_disconnect(self, qdrant_connector):
        """Test disconnect closes client."""
        mock_client = AsyncMock()
        qdrant_connector.client = mock_client

        await qdrant_connector.disconnect()

        mock_client.close.assert_called_once()

    @pytest.mark.asyncio
    async def test_search_returns_documents(self, qdrant_connector, sample_documents):
        """Test that vector search returns documents."""
        mock_client = AsyncMock()
        qdrant_connector.client = mock_client

        # Mock embeddings object
        mock_embeddings = AsyncMock()
        mock_embeddings.aembed_query = AsyncMock(return_value=[0.1] * 1536)
        qdrant_connector.embeddings = mock_embeddings

        # Mock search results
        mock_results = [
            type(
                "SearchResult",
                (),
                {
                    "id": doc.id,
                    "score": doc.score,
                    "payload": {"content": doc.content, "metadata": doc.metadata},
                },
            )()
            for doc in sample_documents
        ]
        mock_client.search = AsyncMock(return_value=mock_results)

        results = await qdrant_connector.search("test query", top_k=10)

        assert len(results) == len(sample_documents)
        assert all(isinstance(doc, Document) for doc in results)
        assert results[0].id == sample_documents[0].id
        mock_embeddings.aembed_query.assert_called_once_with("test query")

    @pytest.mark.asyncio
    async def test_search_handles_errors(self, qdrant_connector):
        """Test search error handling."""
        mock_client = AsyncMock()
        qdrant_connector.client = mock_client

        # Mock embeddings to raise error
        mock_embeddings = AsyncMock()
        mock_embeddings.aembed_query = AsyncMock(side_effect=Exception("Embedding error"))
        qdrant_connector.embeddings = mock_embeddings

        results = await qdrant_connector.search("test query")

        assert results == []

    @pytest.mark.asyncio
    async def test_search_without_connection(self, qdrant_connector):
        """Test search raises error when not connected."""
        qdrant_connector.client = None

        with pytest.raises(RuntimeError):
            await qdrant_connector.search("test query")

    @pytest.mark.asyncio
    async def test_upsert_document_success(self, qdrant_connector, sample_documents):
        """Test successful document upsert."""
        doc = sample_documents[0]
        mock_client = AsyncMock()
        qdrant_connector.client = mock_client

        # Mock embeddings object
        mock_embeddings = AsyncMock()
        mock_embeddings.aembed_query = AsyncMock(return_value=[0.1] * 1536)
        qdrant_connector.embeddings = mock_embeddings
        mock_client.upsert = AsyncMock()

        result = await qdrant_connector.upsert_document(doc)

        assert result is True
        mock_embeddings.aembed_query.assert_called_once_with(doc.content)
        mock_client.upsert.assert_called_once()

    @pytest.mark.asyncio
    async def test_upsert_document_error(self, qdrant_connector, sample_documents):
        """Test upsert document error handling."""
        doc = sample_documents[0]
        mock_client = AsyncMock()
        qdrant_connector.client = mock_client

        # Mock embeddings to raise error
        mock_embeddings = AsyncMock()
        mock_embeddings.aembed_query = AsyncMock(side_effect=Exception("Embedding error"))
        qdrant_connector.embeddings = mock_embeddings

        result = await qdrant_connector.upsert_document(doc)

        assert result is False

    @pytest.mark.asyncio
    async def test_create_collection_success(self, qdrant_connector):
        """Test collection creation."""
        mock_collections = type("Collections", (), {"collections": []})()

        mock_client = AsyncMock()
        mock_client.get_collections = AsyncMock(return_value=mock_collections)
        mock_client.create_collection = AsyncMock()
        qdrant_connector.client = mock_client

        result = await qdrant_connector.create_collection()

        assert result is True
        mock_client.create_collection.assert_called_once()

    @pytest.mark.asyncio
    async def test_create_collection_already_exists(self, qdrant_connector):
        """Test collection creation when collection already exists."""
        mock_collection = type("Collection", (), {"name": "test_collection"})()
        mock_collections = type("Collections", (), {"collections": [mock_collection]})()

        mock_client = AsyncMock()
        mock_client.get_collections = AsyncMock(return_value=mock_collections)
        qdrant_connector.client = mock_client

        result = await qdrant_connector.create_collection()

        assert result is True
        mock_client.create_collection.assert_not_called()

    @pytest.mark.asyncio
    async def test_create_collection_error(self, qdrant_connector):
        """Test collection creation error handling."""
        mock_client = AsyncMock()
        mock_client.get_collections = AsyncMock(side_effect=Exception("Connection error"))
        qdrant_connector.client = mock_client

        result = await qdrant_connector.create_collection()

        assert result is False

    @pytest.mark.asyncio
    async def test_health_check_healthy(self, qdrant_connector):
        """Test health check when server is healthy."""
        mock_collections = type("Collections", (), {"collections": []})()
        mock_client = AsyncMock()
        mock_client.get_collections = AsyncMock(return_value=mock_collections)
        qdrant_connector.client = mock_client

        result = await qdrant_connector.health_check()

        assert result is True

    @pytest.mark.asyncio
    async def test_health_check_unhealthy(self, qdrant_connector):
        """Test health check when server is unhealthy."""
        mock_client = AsyncMock()
        mock_client.get_collections = AsyncMock(side_effect=Exception("Connection error"))
        qdrant_connector.client = mock_client

        result = await qdrant_connector.health_check()

        assert result is False

    @pytest.mark.asyncio
    async def test_health_check_not_connected(self, qdrant_connector):
        """Test health check when client is not connected."""
        qdrant_connector.client = None

        result = await qdrant_connector.health_check()

        assert result is False
