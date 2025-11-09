"""gRPC server for RAG service."""

import asyncio
import logging
from concurrent import futures
from typing import Optional

import grpc
from grpc_health.v1 import health, health_pb2, health_pb2_grpc
from opentelemetry.instrumentation.grpc import GrpcInstrumentorServer

from .servicer import RAGServicer
from .proto import rag_service_pb2_grpc

logger = logging.getLogger(__name__)


class GrpcServer:
    """gRPC server for RAG service.

    Manages the gRPC server lifecycle and provides RAG functionality
    via Protocol Buffers.
    """

    def __init__(
        self,
        host: str = "0.0.0.0",
        port: int = 50051,
        max_workers: int = 10,
    ):
        """Initialize gRPC server configuration.

        Args:
            host: Bind address (default: 0.0.0.0)
            port: Port number (default: 50051)
            max_workers: Maximum concurrent RPC handlers
        """
        self.host = host
        self.port = port
        self.max_workers = max_workers
        self.server: Optional[grpc.aio.Server] = None

    async def start(
        self,
        es_connector,
        qdrant_connector,
        llm_provider,
        rag_workflow,
    ) -> None:
        """Start the gRPC server with RAG workflow.

        Initializes OpenTelemetry instrumentation, registers services,
        and starts listening for requests.

        Args:
            es_connector: Elasticsearch connector
            qdrant_connector: Qdrant connector
            llm_provider: LLM provider
            rag_workflow: RAG workflow orchestrator
        """
        logger.info("Starting gRPC server...")

        # Instrument gRPC server with OpenTelemetry
        try:
            GrpcInstrumentorServer().instrument()
            logger.info("OpenTelemetry gRPC instrumentation enabled")
        except Exception as e:
            logger.warning(f"Failed to instrument gRPC with OpenTelemetry: {e}")
            logger.warning("Continuing without gRPC tracing...")

        # Create async server
        self.server = grpc.aio.server(
            futures.ThreadPoolExecutor(max_workers=self.max_workers),
            options=[
                ("grpc.max_send_message_length", 50 * 1024 * 1024),  # 50MB
                ("grpc.max_receive_message_length", 50 * 1024 * 1024),  # 50MB
            ],
        )

        # Add RAG service
        servicer = RAGServicer(
            es_connector=es_connector,
            qdrant_connector=qdrant_connector,
            llm_provider=llm_provider,
            rag_workflow=rag_workflow,
        )
        rag_service_pb2_grpc.add_RAGServiceServicer_to_server(servicer, self.server)
        logger.info("RAG service registered")

        # Add health check service
        health_servicer = health.HealthServicer()
        health_servicer.set(
            "rag.RAGService",
            health_pb2.HealthCheckResponse.SERVING
        )
        health_pb2_grpc.add_HealthServicer_to_server(health_servicer, self.server)
        logger.info("Health check service registered")

        # Bind to address
        listen_addr = f"{self.host}:{self.port}"
        self.server.add_insecure_port(listen_addr)

        # Start server
        await self.server.start()
        logger.info(f"gRPC server listening on {listen_addr}")

    async def stop(self, grace: int = 5) -> None:
        """Stop the gRPC server gracefully.

        Args:
            grace: Grace period in seconds for in-flight RPCs
        """
        if self.server:
            logger.info(f"Stopping gRPC server (grace={grace}s)...")
            await self.server.stop(grace)
            logger.info("gRPC server stopped")

    async def wait_for_termination(self) -> None:
        """Wait for server termination.

        Blocks until the server is terminated.
        """
        if self.server:
            await self.server.wait_for_termination()
