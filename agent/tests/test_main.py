"""Tests for FastAPI application in main.py."""

import pytest
from unittest.mock import AsyncMock, Mock, patch
from fastapi.testclient import TestClient

# We'll import the app later to control initialization


class TestApplicationLifespan:
    """Test application lifespan events (startup/shutdown)."""

    @pytest.mark.asyncio
    async def test_startup_successful(self) -> None:
        """Test successful application startup with all services."""
        with patch("src.main.settings") as mock_settings:
            with patch("src.main.init_telemetry"):
                with patch("src.main.ElasticsearchConnector") as MockES:
                    with patch("src.main.QdrantConnector") as MockQdrant:
                        with patch("src.main.LLMFactory") as MockLLM:
                            with patch("src.main.RAGWorkflow") as MockWorkflow:
                                # Configure mocks
                                mock_settings.elasticsearch_url = "http://localhost:9200"
                                mock_settings.elasticsearch_index = "documents"
                                mock_settings.qdrant_url = "http://localhost:6333"
                                mock_settings.qdrant_collection = "embeddings"
                                mock_settings.openai_api_key = "test-key"
                                mock_settings.llm_provider = "openai"
                                mock_settings.use_grpc = False
                                mock_settings.get_llm_config.return_value = {
                                    "api_key": "test-key"
                                }

                                mock_es = AsyncMock()
                                mock_qdrant = AsyncMock()
                                mock_llm = Mock()
                                mock_llm.provider_name = "openai"
                                mock_llm.model = "gpt-3.5-turbo"

                                MockES.return_value = mock_es
                                MockQdrant.return_value = mock_qdrant
                                MockLLM.create.return_value = mock_llm

                                # Import and execute lifespan
                                from src.main import lifespan, app

                                async with lifespan(app):
                                    # Verify startup sequence
                                    mock_es.connect.assert_called_once()
                                    mock_qdrant.connect.assert_called_once()
                                    mock_qdrant.create_collection.assert_called_once()
                                    MockLLM.create.assert_called_once()

                                # Verify shutdown sequence
                                mock_es.disconnect.assert_called_once()
                                mock_qdrant.disconnect.assert_called_once()

    @pytest.mark.asyncio
    async def test_startup_with_grpc(self) -> None:
        """Test application startup with gRPC enabled."""
        with patch("src.main.settings") as mock_settings:
            with patch("src.main.init_telemetry"):
                with patch("src.main.ElasticsearchConnector") as MockES:
                    with patch("src.main.QdrantConnector") as MockQdrant:
                        with patch("src.main.LLMFactory") as MockLLM:
                            with patch("src.main.RAGWorkflow"):
                                with patch("src.main.GrpcServer") as MockGrpcServer:
                                    # Configure mocks
                                    mock_settings.elasticsearch_url = "http://localhost:9200"
                                    mock_settings.elasticsearch_index = "documents"
                                    mock_settings.qdrant_url = "http://localhost:6333"
                                    mock_settings.qdrant_collection = "embeddings"
                                    mock_settings.openai_api_key = "test-key"
                                    mock_settings.llm_provider = "openai"
                                    mock_settings.use_grpc = True
                                    mock_settings.grpc_host = "0.0.0.0"
                                    mock_settings.grpc_port = 50051
                                    mock_settings.get_llm_config.return_value = {
                                        "api_key": "test-key"
                                    }

                                    MockES.return_value = AsyncMock()
                                    MockQdrant.return_value = AsyncMock()
                                    MockLLM.create.return_value = Mock(
                                        provider_name="openai", model="gpt-3.5-turbo"
                                    )

                                    mock_grpc_server = AsyncMock()
                                    MockGrpcServer.return_value = mock_grpc_server

                                    from src.main import lifespan, app

                                    async with lifespan(app):
                                        # Verify gRPC server was started
                                        MockGrpcServer.assert_called_once_with(
                                            host="0.0.0.0", port=50051
                                        )
                                        mock_grpc_server.start.assert_called_once()

                                    # Verify gRPC server was stopped
                                    mock_grpc_server.stop.assert_called_once()

    @pytest.mark.asyncio
    async def test_startup_telemetry_failure(self) -> None:
        """Test that startup continues if OpenTelemetry initialization fails."""
        with patch("src.main.settings") as mock_settings:
            with patch("src.main.init_telemetry", side_effect=RuntimeError("Telemetry error")):
                with patch("src.main.ElasticsearchConnector") as MockES:
                    with patch("src.main.QdrantConnector") as MockQdrant:
                        with patch("src.main.LLMFactory") as MockLLM:
                            with patch("src.main.RAGWorkflow"):
                                mock_settings.elasticsearch_url = "http://localhost:9200"
                                mock_settings.elasticsearch_index = "documents"
                                mock_settings.qdrant_url = "http://localhost:6333"
                                mock_settings.qdrant_collection = "embeddings"
                                mock_settings.openai_api_key = "test-key"
                                mock_settings.llm_provider = "openai"
                                mock_settings.use_grpc = False
                                mock_settings.get_llm_config.return_value = {
                                    "api_key": "test-key"
                                }

                                MockES.return_value = AsyncMock()
                                MockQdrant.return_value = AsyncMock()
                                MockLLM.create.return_value = Mock(
                                    provider_name="openai", model="gpt-3.5-turbo"
                                )

                                from src.main import lifespan, app

                                # Should not raise exception
                                async with lifespan(app):
                                    pass

    @pytest.mark.asyncio
    async def test_startup_service_connection_failure(self) -> None:
        """Test that startup fails if service connection fails."""
        with patch("src.main.settings") as mock_settings:
            with patch("src.main.init_telemetry"):
                with patch("src.main.ElasticsearchConnector") as MockES:
                    with patch("src.main.QdrantConnector") as MockQdrant:
                        mock_settings.elasticsearch_url = "http://localhost:9200"
                        mock_settings.elasticsearch_index = "documents"
                        mock_settings.qdrant_url = "http://localhost:6333"
                        mock_settings.qdrant_collection = "embeddings"
                        mock_settings.openai_api_key = "test-key"
                        mock_settings.llm_provider = "openai"
                        mock_settings.use_grpc = False
                        mock_settings.get_llm_config.return_value = {
                            "api_key": "test-key"
                        }

                        mock_es = AsyncMock()
                        mock_es.connect.side_effect = Exception("Connection failed")
                        MockES.return_value = mock_es
                        MockQdrant.return_value = AsyncMock()

                        from src.main import lifespan, app

                        # Should raise exception
                        with pytest.raises(Exception, match="Connection failed"):
                            async with lifespan(app):
                                pass


class TestHealthEndpoint:
    """Test /health endpoint."""

    def test_health_all_services_healthy(self) -> None:
        """Test health check when all services are healthy."""
        with patch("src.main.es_connector") as mock_es:
            with patch("src.main.qdrant_connector") as mock_qdrant:
                mock_es.health_check = AsyncMock(return_value=True)
                mock_qdrant.health_check = AsyncMock(return_value=True)

                from src.main import app

                client = TestClient(app)
                response = client.get("/health")

                assert response.status_code == 200
                data = response.json()
                assert data["status"] == "healthy"
                assert data["services"]["elasticsearch"] == "healthy"
                assert data["services"]["qdrant"] == "healthy"
                assert "version" in data

    def test_health_elasticsearch_unhealthy(self) -> None:
        """Test health check when Elasticsearch is unhealthy."""
        with patch("src.main.es_connector") as mock_es:
            with patch("src.main.qdrant_connector") as mock_qdrant:
                mock_es.health_check = AsyncMock(return_value=False)
                mock_qdrant.health_check = AsyncMock(return_value=True)

                from src.main import app

                client = TestClient(app)
                response = client.get("/health")

                assert response.status_code == 200
                data = response.json()
                assert data["status"] == "degraded"
                assert data["services"]["elasticsearch"] == "unhealthy"
                assert data["services"]["qdrant"] == "healthy"

    def test_health_all_services_unhealthy(self) -> None:
        """Test health check when all services are unhealthy."""
        with patch("src.main.es_connector") as mock_es:
            with patch("src.main.qdrant_connector") as mock_qdrant:
                mock_es.health_check = AsyncMock(return_value=False)
                mock_qdrant.health_check = AsyncMock(return_value=False)

                from src.main import app

                client = TestClient(app)
                response = client.get("/health")

                assert response.status_code == 200
                data = response.json()
                assert data["status"] == "degraded"
                assert data["services"]["elasticsearch"] == "unhealthy"
                assert data["services"]["qdrant"] == "unhealthy"


class TestAskEndpoint:
    """Test /ask endpoint."""

    def test_ask_successful_query(self) -> None:
        """Test successful query processing."""
        with patch("src.main.rag_workflow") as mock_workflow:
            mock_workflow.run = AsyncMock(
                return_value={
                    "llm_response": "Machine learning is a subset of AI",
                    "bm25_results": [{"content": "doc1"}],
                    "vector_results": [{"content": "doc2"}],
                    "merged_results": [
                        {"content": "ML doc", "score": 0.9, "metadata": {}}
                    ],
                }
            )

            from src.main import app

            client = TestClient(app)
            response = client.post("/ask", json={"query": "What is machine learning?"})

            assert response.status_code == 200
            data = response.json()
            assert data["query"] == "What is machine learning?"
            assert data["answer"] == "Machine learning is a subset of AI"
            assert len(data["sources"]) == 1
            assert data["metadata"]["bm25_results_count"] == 1
            assert data["metadata"]["vector_results_count"] == 1

    def test_ask_workflow_error(self) -> None:
        """Test query processing with workflow error."""
        with patch("src.main.rag_workflow") as mock_workflow:
            mock_workflow.run = AsyncMock(return_value={"error": "Search failed"})

            from src.main import app

            client = TestClient(app)
            response = client.post("/ask", json={"query": "test query"})

            assert response.status_code == 500
            assert "Search failed" in response.json()["detail"]

    def test_ask_workflow_exception(self) -> None:
        """Test query processing with unexpected exception."""
        with patch("src.main.rag_workflow") as mock_workflow:
            mock_workflow.run = AsyncMock(side_effect=RuntimeError("Unexpected error"))

            from src.main import app

            client = TestClient(app)
            response = client.post("/ask", json={"query": "test query"})

            assert response.status_code == 500
            assert "Unexpected error" in response.json()["detail"]

    def test_ask_truncates_sources(self) -> None:
        """Test that /ask returns only top 5 sources."""
        with patch("src.main.rag_workflow") as mock_workflow:
            mock_workflow.run = AsyncMock(
                return_value={
                    "llm_response": "Answer",
                    "bm25_results": [],
                    "vector_results": [],
                    "merged_results": [
                        {"content": f"doc{i}", "score": 1.0 - i * 0.1, "metadata": {}}
                        for i in range(10)
                    ],
                }
            )

            from src.main import app

            client = TestClient(app)
            response = client.post("/ask", json={"query": "test"})

            assert response.status_code == 200
            data = response.json()
            assert len(data["sources"]) == 5


class TestRootEndpoint:
    """Test / root endpoint."""

    def test_root_returns_api_info(self) -> None:
        """Test root endpoint returns API information."""
        from src.main import app

        client = TestClient(app)
        response = client.get("/")

        assert response.status_code == 200
        data = response.json()
        assert data["name"] == "Epic RAG Agent"
        assert "version" in data
        assert data["status"] == "operational"
        assert "endpoints" in data
        assert data["endpoints"]["health"] == "/health"
        assert data["endpoints"]["query"] == "/ask"
        assert data["endpoints"]["docs"] == "/docs"


class TestMiddleware:
    """Test FastAPI middleware configuration."""

    def test_cors_middleware_configured(self) -> None:
        """Test that CORS middleware is properly configured."""
        from src.main import app

        # Find CORS middleware
        cors_middleware = None
        for middleware in app.user_middleware:
            if "CORSMiddleware" in str(middleware):
                cors_middleware = middleware
                break

        assert cors_middleware is not None, "CORS middleware should be configured"

    def test_prometheus_instrumentation_configured(self) -> None:
        """Test that Prometheus metrics are exposed."""
        from src.main import app

        client = TestClient(app)
        response = client.get("/metrics")

        # Metrics endpoint should be available
        assert response.status_code == 200
        assert "http_requests_total" in response.text or "process_" in response.text
