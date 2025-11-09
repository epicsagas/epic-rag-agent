"""RAG service implementation for gRPC."""

import logging
from typing import AsyncIterator

import grpc

from .proto import rag_service_pb2, rag_service_pb2_grpc
from ..workflows import RAGWorkflow

logger = logging.getLogger(__name__)


class RAGServicer(rag_service_pb2_grpc.RAGServiceServicer):
    """Implementation of RAG gRPC service.

    Provides gRPC endpoints for RAG queries with both unary and streaming responses.
    """

    def __init__(
        self,
        es_connector,
        qdrant_connector,
        llm_provider,
        rag_workflow: RAGWorkflow,
    ):
        """Initialize RAG servicer with dependencies.

        Args:
            es_connector: Elasticsearch connector for keyword search
            qdrant_connector: Qdrant connector for vector search
            llm_provider: LLM provider for answer generation
            rag_workflow: RAG workflow orchestrator
        """
        self.es_connector = es_connector
        self.qdrant_connector = qdrant_connector
        self.llm_provider = llm_provider
        self.rag_workflow = rag_workflow

    async def Ask(
        self,
        request: rag_service_pb2.AskRequest,
        context: grpc.aio.ServicerContext,
    ) -> rag_service_pb2.AskResponse:
        """Handle unary Ask request.

        Executes the full RAG workflow and returns a complete response.

        Args:
            request: AskRequest containing the user query
            context: gRPC service context

        Returns:
            AskResponse with generated answer and source documents
        """
        logger.info(f"Received gRPC Ask request: {request.query}")

        try:
            # Execute RAG workflow
            result = await self.rag_workflow.run(request.query)

            # Check for errors
            if result.get("error"):
                logger.error(f"RAG workflow error: {result['error']}")
                context.set_code(grpc.StatusCode.INTERNAL)
                context.set_details(result["error"])
                return rag_service_pb2.AskResponse()

            # Build source documents
            sources = [
                rag_service_pb2.Source(
                    content=src.get("content", ""),
                    score=src.get("score", 0.0),
                    metadata=src.get("metadata", {}),
                )
                for src in result.get("merged_results", [])[:5]  # Top 5 sources
            ]

            # Build response with metadata
            response = rag_service_pb2.AskResponse(
                query=request.query,
                answer=result["llm_response"],
                sources=sources,
                metadata={
                    "bm25_results_count": str(len(result.get("bm25_results", []))),
                    "vector_results_count": str(len(result.get("vector_results", []))),
                    "merged_results_count": str(len(result.get("merged_results", []))),
                },
            )

            logger.info("gRPC Ask request processed successfully")
            return response

        except Exception as e:
            logger.error(f"gRPC Ask request failed: {e}", exc_info=True)
            context.set_code(grpc.StatusCode.INTERNAL)
            context.set_details(str(e))
            return rag_service_pb2.AskResponse()

    async def AskStream(
        self,
        request: rag_service_pb2.AskRequest,
        context: grpc.aio.ServicerContext,
    ) -> AsyncIterator[rag_service_pb2.AskStreamChunk]:
        """Handle streaming Ask request.

        Future enhancement: Stream LLM tokens as they're generated.
        Currently returns the full response as a single chunk.

        Args:
            request: AskRequest containing the user query
            context: gRPC service context

        Yields:
            AskStreamChunk with incremental text or final response
        """
        logger.info(f"Received gRPC AskStream request: {request.query}")

        # TODO: Implement streaming LLM response
        # For now, return unary response as final chunk
        response = await self.Ask(request, context)

        # Yield final response
        yield rag_service_pb2.AskStreamChunk(final_response=response)

    async def Check(
        self,
        request: rag_service_pb2.HealthCheckRequest,
        context: grpc.aio.ServicerContext,
    ) -> rag_service_pb2.HealthCheckResponse:
        """Handle health check request.

        Args:
            request: HealthCheckRequest
            context: gRPC service context

        Returns:
            HealthCheckResponse with service status
        """
        logger.debug(f"Health check request for service: {request.service}")

        # Check service health
        es_healthy = await self.es_connector.health_check()
        qdrant_healthy = await self.qdrant_connector.health_check()

        if es_healthy and qdrant_healthy:
            status = rag_service_pb2.HealthCheckResponse.SERVING
            logger.debug("Health check: SERVING")
        else:
            status = rag_service_pb2.HealthCheckResponse.NOT_SERVING
            logger.warning("Health check: NOT_SERVING")

        return rag_service_pb2.HealthCheckResponse(status=status)
