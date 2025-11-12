"""Tests for gRPC servicer implementation."""

import pytest
from unittest.mock import AsyncMock, Mock
import grpc
import grpc.aio

from src.grpc.servicer import RAGServicer
from src.grpc.proto import rag_service_pb2


class TestRAGServicerInit:
    """Test RAGServicer initialization."""

    def test_servicer_creation(self) -> None:
        """Test servicer initialization with all dependencies."""
        es_connector = Mock()
        qdrant_connector = Mock()
        llm_provider = Mock()
        rag_workflow = Mock()

        servicer = RAGServicer(
            es_connector=es_connector,
            qdrant_connector=qdrant_connector,
            llm_provider=llm_provider,
            rag_workflow=rag_workflow,
        )

        assert servicer.es_connector == es_connector
        assert servicer.qdrant_connector == qdrant_connector
        assert servicer.llm_provider == llm_provider
        assert servicer.rag_workflow == rag_workflow


class TestRAGServicerAsk:
    """Test RAGServicer Ask method (unary)."""

    @pytest.mark.asyncio
    async def test_ask_success(self) -> None:
        """Test successful Ask request with valid response."""
        # Mock dependencies
        es_connector = Mock()
        qdrant_connector = Mock()
        llm_provider = Mock()
        rag_workflow = AsyncMock()

        # Mock workflow response
        rag_workflow.run.return_value = {
            "llm_response": "Test answer about machine learning",
            "bm25_results": [{"content": "doc1"}],
            "vector_results": [{"content": "doc2"}],
            "merged_results": [
                {
                    "content": "Document about ML",
                    "score": 0.95,
                    "metadata": {"source": "paper.pdf"},
                },
                {
                    "content": "Another ML document",
                    "score": 0.85,
                    "metadata": {"source": "book.pdf"},
                },
            ],
        }

        servicer = RAGServicer(
            es_connector=es_connector,
            qdrant_connector=qdrant_connector,
            llm_provider=llm_provider,
            rag_workflow=rag_workflow,
        )

        # Create request
        request = rag_service_pb2.AskRequest(query="What is machine learning?")
        context = Mock(spec=grpc.aio.ServicerContext)

        # Execute
        response = await servicer.Ask(request, context)

        # Verify
        assert response.query == "What is machine learning?"
        assert response.answer == "Test answer about machine learning"
        assert len(response.sources) == 2
        assert response.sources[0].content == "Document about ML"
        assert response.sources[0].score == 0.95
        assert response.metadata["bm25_results_count"] == "1"
        assert response.metadata["vector_results_count"] == "1"
        assert response.metadata["merged_results_count"] == "2"

        rag_workflow.run.assert_called_once_with("What is machine learning?")

    @pytest.mark.asyncio
    async def test_ask_workflow_error(self) -> None:
        """Test Ask request when workflow returns error."""
        es_connector = Mock()
        qdrant_connector = Mock()
        llm_provider = Mock()
        rag_workflow = AsyncMock()

        # Mock workflow error response
        rag_workflow.run.return_value = {"error": "Elasticsearch connection failed"}

        servicer = RAGServicer(
            es_connector=es_connector,
            qdrant_connector=qdrant_connector,
            llm_provider=llm_provider,
            rag_workflow=rag_workflow,
        )

        request = rag_service_pb2.AskRequest(query="test query")
        context = Mock(spec=grpc.aio.ServicerContext)

        response = await servicer.Ask(request, context)

        # Verify error handling
        context.set_code.assert_called_once_with(grpc.StatusCode.INTERNAL)
        context.set_details.assert_called_once_with("Elasticsearch connection failed")
        assert response == rag_service_pb2.AskResponse()

    @pytest.mark.asyncio
    async def test_ask_exception(self) -> None:
        """Test Ask request when workflow raises exception."""
        es_connector = Mock()
        qdrant_connector = Mock()
        llm_provider = Mock()
        rag_workflow = AsyncMock()

        # Mock workflow exception
        rag_workflow.run.side_effect = RuntimeError("Unexpected error")

        servicer = RAGServicer(
            es_connector=es_connector,
            qdrant_connector=qdrant_connector,
            llm_provider=llm_provider,
            rag_workflow=rag_workflow,
        )

        request = rag_service_pb2.AskRequest(query="test query")
        context = Mock(spec=grpc.aio.ServicerContext)

        response = await servicer.Ask(request, context)

        # Verify exception handling
        context.set_code.assert_called_once_with(grpc.StatusCode.INTERNAL)
        context.set_details.assert_called_once()
        assert "Unexpected error" in context.set_details.call_args[0][0]
        assert response == rag_service_pb2.AskResponse()

    @pytest.mark.asyncio
    async def test_ask_truncates_to_top_5_sources(self) -> None:
        """Test that Ask returns only top 5 sources."""
        es_connector = Mock()
        qdrant_connector = Mock()
        llm_provider = Mock()
        rag_workflow = AsyncMock()

        # Mock workflow with many results
        rag_workflow.run.return_value = {
            "llm_response": "Answer",
            "bm25_results": [],
            "vector_results": [],
            "merged_results": [
                {"content": f"doc{i}", "score": 1.0 - i * 0.1, "metadata": {}}
                for i in range(10)
            ],
        }

        servicer = RAGServicer(
            es_connector=es_connector,
            qdrant_connector=qdrant_connector,
            llm_provider=llm_provider,
            rag_workflow=rag_workflow,
        )

        request = rag_service_pb2.AskRequest(query="test")
        context = Mock(spec=grpc.aio.ServicerContext)

        response = await servicer.Ask(request, context)

        # Verify only top 5 sources returned
        assert len(response.sources) == 5
        assert response.sources[0].content == "doc0"
        assert response.sources[4].content == "doc4"

    @pytest.mark.asyncio
    async def test_ask_empty_sources(self) -> None:
        """Test Ask with no source documents."""
        es_connector = Mock()
        qdrant_connector = Mock()
        llm_provider = Mock()
        rag_workflow = AsyncMock()

        rag_workflow.run.return_value = {
            "llm_response": "No documents found",
            "bm25_results": [],
            "vector_results": [],
            "merged_results": [],
        }

        servicer = RAGServicer(
            es_connector=es_connector,
            qdrant_connector=qdrant_connector,
            llm_provider=llm_provider,
            rag_workflow=rag_workflow,
        )

        request = rag_service_pb2.AskRequest(query="test")
        context = Mock(spec=grpc.aio.ServicerContext)

        response = await servicer.Ask(request, context)

        assert len(response.sources) == 0
        assert response.answer == "No documents found"


class TestRAGServicerAskStream:
    """Test RAGServicer AskStream method (streaming)."""

    @pytest.mark.asyncio
    async def test_ask_stream_returns_final_response(self) -> None:
        """Test AskStream returns complete response as final chunk."""
        es_connector = Mock()
        qdrant_connector = Mock()
        llm_provider = Mock()
        rag_workflow = AsyncMock()

        rag_workflow.run.return_value = {
            "llm_response": "Streaming answer",
            "bm25_results": [],
            "vector_results": [],
            "merged_results": [],
        }

        servicer = RAGServicer(
            es_connector=es_connector,
            qdrant_connector=qdrant_connector,
            llm_provider=llm_provider,
            rag_workflow=rag_workflow,
        )

        request = rag_service_pb2.AskRequest(query="test streaming")
        context = Mock(spec=grpc.aio.ServicerContext)

        # Collect all chunks
        chunks = []
        async for chunk in servicer.AskStream(request, context):
            chunks.append(chunk)

        # Verify single chunk with final response
        assert len(chunks) == 1
        assert chunks[0].HasField("final_response")
        assert chunks[0].final_response.answer == "Streaming answer"


class TestRAGServicerHealthCheck:
    """Test RAGServicer Check method (health)."""

    @pytest.mark.asyncio
    async def test_check_healthy(self) -> None:
        """Test health check when all services are healthy."""
        es_connector = AsyncMock()
        qdrant_connector = AsyncMock()
        llm_provider = Mock()
        rag_workflow = Mock()

        es_connector.health_check.return_value = True
        qdrant_connector.health_check.return_value = True

        servicer = RAGServicer(
            es_connector=es_connector,
            qdrant_connector=qdrant_connector,
            llm_provider=llm_provider,
            rag_workflow=rag_workflow,
        )

        request = rag_service_pb2.HealthCheckRequest(service="rag.RAGService")
        context = Mock(spec=grpc.aio.ServicerContext)

        response = await servicer.Check(request, context)

        assert response.status == rag_service_pb2.HealthCheckResponse.SERVING
        es_connector.health_check.assert_called_once()
        qdrant_connector.health_check.assert_called_once()

    @pytest.mark.asyncio
    async def test_check_elasticsearch_unhealthy(self) -> None:
        """Test health check when Elasticsearch is unhealthy."""
        es_connector = AsyncMock()
        qdrant_connector = AsyncMock()
        llm_provider = Mock()
        rag_workflow = Mock()

        es_connector.health_check.return_value = False
        qdrant_connector.health_check.return_value = True

        servicer = RAGServicer(
            es_connector=es_connector,
            qdrant_connector=qdrant_connector,
            llm_provider=llm_provider,
            rag_workflow=rag_workflow,
        )

        request = rag_service_pb2.HealthCheckRequest(service="rag.RAGService")
        context = Mock(spec=grpc.aio.ServicerContext)

        response = await servicer.Check(request, context)

        assert response.status == rag_service_pb2.HealthCheckResponse.NOT_SERVING

    @pytest.mark.asyncio
    async def test_check_qdrant_unhealthy(self) -> None:
        """Test health check when Qdrant is unhealthy."""
        es_connector = AsyncMock()
        qdrant_connector = AsyncMock()
        llm_provider = Mock()
        rag_workflow = Mock()

        es_connector.health_check.return_value = True
        qdrant_connector.health_check.return_value = False

        servicer = RAGServicer(
            es_connector=es_connector,
            qdrant_connector=qdrant_connector,
            llm_provider=llm_provider,
            rag_workflow=rag_workflow,
        )

        request = rag_service_pb2.HealthCheckRequest(service="rag.RAGService")
        context = Mock(spec=grpc.aio.ServicerContext)

        response = await servicer.Check(request, context)

        assert response.status == rag_service_pb2.HealthCheckResponse.NOT_SERVING

    @pytest.mark.asyncio
    async def test_check_all_unhealthy(self) -> None:
        """Test health check when all services are unhealthy."""
        es_connector = AsyncMock()
        qdrant_connector = AsyncMock()
        llm_provider = Mock()
        rag_workflow = Mock()

        es_connector.health_check.return_value = False
        qdrant_connector.health_check.return_value = False

        servicer = RAGServicer(
            es_connector=es_connector,
            qdrant_connector=qdrant_connector,
            llm_provider=llm_provider,
            rag_workflow=rag_workflow,
        )

        request = rag_service_pb2.HealthCheckRequest(service="rag.RAGService")
        context = Mock(spec=grpc.aio.ServicerContext)

        response = await servicer.Check(request, context)

        assert response.status == rag_service_pb2.HealthCheckResponse.NOT_SERVING
