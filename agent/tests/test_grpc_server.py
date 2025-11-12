"""Tests for gRPC server lifecycle and configuration."""

import pytest
from unittest.mock import AsyncMock, Mock, patch
import grpc.aio

from src.grpc.server import GrpcServer


class TestGrpcServerInit:
    """Test GrpcServer initialization."""

    def test_default_configuration(self) -> None:
        """Test server initialization with default values."""
        server = GrpcServer()
        assert server.host == "0.0.0.0"
        assert server.port == 50051
        assert server.max_workers == 10
        assert server.server is None

    def test_custom_configuration(self) -> None:
        """Test server initialization with custom values."""
        server = GrpcServer(host="127.0.0.1", port=9090, max_workers=20)
        assert server.host == "127.0.0.1"
        assert server.port == 9090
        assert server.max_workers == 20


class TestGrpcServerLifecycle:
    """Test GrpcServer lifecycle methods."""

    @pytest.mark.asyncio
    async def test_server_start_success(self) -> None:
        """Test successful server startup with all dependencies."""
        # Mock dependencies
        es_connector = Mock()
        qdrant_connector = Mock()
        llm_provider = Mock()
        rag_workflow = Mock()

        # Mock gRPC components
        mock_server = AsyncMock(spec=grpc.aio.Server)
        mock_server.start = AsyncMock()
        mock_server.add_insecure_port = Mock()

        with patch("grpc.aio.server", return_value=mock_server):
            with patch(
                "src.grpc.server.GrpcInstrumentorServer"
            ) as mock_instrumentor:
                mock_instrumentor.return_value.instrument = Mock()

                server = GrpcServer(host="127.0.0.1", port=50052)
                await server.start(
                    es_connector=es_connector,
                    qdrant_connector=qdrant_connector,
                    llm_provider=llm_provider,
                    rag_workflow=rag_workflow,
                )

                # Verify server was created and started
                assert server.server is not None
                mock_server.start.assert_called_once()
                mock_server.add_insecure_port.assert_called_once_with("127.0.0.1:50052")

    @pytest.mark.asyncio
    async def test_server_start_instrumentation_failure(self) -> None:
        """Test server starts even if OpenTelemetry instrumentation fails."""
        es_connector = Mock()
        qdrant_connector = Mock()
        llm_provider = Mock()
        rag_workflow = Mock()

        mock_server = AsyncMock(spec=grpc.aio.Server)
        mock_server.start = AsyncMock()
        mock_server.add_insecure_port = Mock()

        with patch("grpc.aio.server", return_value=mock_server):
            with patch(
                "src.grpc.server.GrpcInstrumentorServer"
            ) as mock_instrumentor:
                # Simulate instrumentation failure
                mock_instrumentor.return_value.instrument.side_effect = RuntimeError(
                    "Instrumentation failed"
                )

                server = GrpcServer()
                # Should not raise exception
                await server.start(
                    es_connector=es_connector,
                    qdrant_connector=qdrant_connector,
                    llm_provider=llm_provider,
                    rag_workflow=rag_workflow,
                )

                # Server should still be started
                assert server.server is not None
                mock_server.start.assert_called_once()

    @pytest.mark.asyncio
    async def test_server_stop_graceful(self) -> None:
        """Test graceful server shutdown."""
        mock_server = AsyncMock(spec=grpc.aio.Server)
        mock_server.stop = AsyncMock()

        server = GrpcServer()
        server.server = mock_server

        await server.stop(grace=10)

        mock_server.stop.assert_called_once_with(10)

    @pytest.mark.asyncio
    async def test_server_stop_no_server(self) -> None:
        """Test stop when server is not started."""
        server = GrpcServer()
        # Should not raise exception
        await server.stop()

    @pytest.mark.asyncio
    async def test_wait_for_termination(self) -> None:
        """Test waiting for server termination."""
        mock_server = AsyncMock(spec=grpc.aio.Server)
        mock_server.wait_for_termination = AsyncMock()

        server = GrpcServer()
        server.server = mock_server

        await server.wait_for_termination()

        mock_server.wait_for_termination.assert_called_once()

    @pytest.mark.asyncio
    async def test_wait_for_termination_no_server(self) -> None:
        """Test wait_for_termination when server is not started."""
        server = GrpcServer()
        # Should not raise exception
        await server.wait_for_termination()


class TestGrpcServerConfiguration:
    """Test gRPC server configuration options."""

    @pytest.mark.asyncio
    async def test_message_size_limits(self) -> None:
        """Test that message size limits are configured correctly."""
        es_connector = Mock()
        qdrant_connector = Mock()
        llm_provider = Mock()
        rag_workflow = Mock()

        captured_options = None

        def capture_options(*args, **kwargs):
            nonlocal captured_options
            captured_options = kwargs.get("options", args[1] if len(args) > 1 else None)
            mock = AsyncMock(spec=grpc.aio.Server)
            mock.start = AsyncMock()
            mock.add_insecure_port = Mock()
            return mock

        with patch("grpc.aio.server", side_effect=capture_options):
            with patch("src.grpc.server.GrpcInstrumentorServer"):
                server = GrpcServer()
                await server.start(
                    es_connector=es_connector,
                    qdrant_connector=qdrant_connector,
                    llm_provider=llm_provider,
                    rag_workflow=rag_workflow,
                )

        # Verify message size limits are configured
        assert captured_options is not None
        assert ("grpc.max_send_message_length", 50 * 1024 * 1024) in captured_options
        assert (
            "grpc.max_receive_message_length",
            50 * 1024 * 1024,
        ) in captured_options

    @pytest.mark.asyncio
    async def test_service_registration(self) -> None:
        """Test that RAG and health services are registered."""
        es_connector = Mock()
        qdrant_connector = Mock()
        llm_provider = Mock()
        rag_workflow = Mock()

        mock_server = AsyncMock(spec=grpc.aio.Server)
        mock_server.start = AsyncMock()
        mock_server.add_insecure_port = Mock()

        with patch("grpc.aio.server", return_value=mock_server):
            with patch("src.grpc.server.GrpcInstrumentorServer"):
                with patch(
                    "src.grpc.server.rag_service_pb2_grpc.add_RAGServiceServicer_to_server"
                ) as mock_add_rag:
                    with patch(
                        "src.grpc.server.health_pb2_grpc.add_HealthServicer_to_server"
                    ) as mock_add_health:
                        server = GrpcServer()
                        await server.start(
                            es_connector=es_connector,
                            qdrant_connector=qdrant_connector,
                            llm_provider=llm_provider,
                            rag_workflow=rag_workflow,
                        )

                        # Verify services were registered
                        mock_add_rag.assert_called_once()
                        mock_add_health.assert_called_once()
