"""FastAPI server for RAG system."""

import hashlib
import logging
from contextlib import asynccontextmanager
from typing import Any, AsyncIterator, Optional

from fastapi import FastAPI, HTTPException
from fastapi.middleware.cors import CORSMiddleware
from prometheus_fastapi_instrumentator import Instrumentator

from . import __version__
from .config.settings import settings
from .connectors import ElasticsearchConnector, QdrantConnector
from .llm import LLMFactory
from .memory import BaseMemory, InMemoryStore
from .models.schemas import Document, HealthResponse, QueryRequest, QueryResponse
from .telemetry import init_telemetry, shutdown_telemetry
from .workflows import RAGWorkflow

# Configure logging
logging.basicConfig(
    level=settings.log_level,
    format="%(asctime)s - %(name)s - %(levelname)s - %(message)s",
)
logger = logging.getLogger(__name__)

# Global connector instances — initialized in lifespan(). Defaulted to None
# so the names exist as module attributes before startup (lets tests patch
# them and lets import-time references resolve to a defined value).
es_connector: Optional[ElasticsearchConnector] = None
qdrant_connector: Optional[QdrantConnector] = None
rag_workflow: Optional[RAGWorkflow] = None
conversation_memory: Optional[BaseMemory] = None  # session-scoped memory
grpc_server = None  # gRPC server instance (Phase 7.4)


@asynccontextmanager
async def lifespan(app: FastAPI) -> AsyncIterator[None]:
    """Application lifespan manager for startup/shutdown tasks."""
    global es_connector, qdrant_connector, rag_workflow, conversation_memory, grpc_server

    # Startup
    logger.info("Starting Epic RAG Agent...")

    # Initialize OpenTelemetry tracing (before FastAPI routes are registered)
    try:
        init_telemetry(app)
        logger.info("OpenTelemetry initialized successfully")
    except Exception as e:
        logger.warning(f"Failed to initialize OpenTelemetry: {e}")
        logger.warning("Continuing without distributed tracing...")

    # Initialize connectors
    es_connector = ElasticsearchConnector(
        url=settings.elasticsearch_url,
        index_name=settings.elasticsearch_index,
    )

    # Get LLM configuration based on selected provider
    llm_config = settings.get_llm_config()
    logger.info(f"Using LLM provider: {settings.llm_provider}")

    # For Qdrant, use the appropriate API key based on provider
    # Qdrant only uses OpenAI API key for embedding generation
    qdrant_api_key = settings.openai_api_key
    if settings.llm_provider.lower() == "openai":
        qdrant_api_key = settings.openai_api_key
    elif qdrant_api_key is None:
        logger.warning("No OpenAI API key provided for Qdrant embeddings")

    qdrant_connector = QdrantConnector(
        url=settings.qdrant_url,
        collection_name=settings.qdrant_collection,
        api_key=qdrant_api_key or "",
    )

    # Connect to services
    try:
        await es_connector.connect()
        await qdrant_connector.connect()
        await qdrant_connector.create_collection()
        logger.info("Connected to all search services")
    except Exception as e:
        logger.error(f"Failed to connect to services: {e}")
        raise

    # Create LLM provider instance
    try:
        llm_provider = LLMFactory.create(
            provider=settings.llm_provider,
            **llm_config,
        )
        logger.info(
            f"LLM provider initialized: {llm_provider.provider_name} "
            f"(model: {llm_provider.model})"
        )
    except Exception as e:
        logger.error(f"Failed to initialize LLM provider: {e}")
        raise

    # Initialize RAG workflow
    rag_workflow = RAGWorkflow(
        es_connector=es_connector,
        qdrant_connector=qdrant_connector,
        llm_provider=llm_provider,
        top_k=settings.top_k_results,
        bm25_weight=settings.hybrid_search_weight_bm25,
        vector_weight=settings.hybrid_search_weight_vector,
    )
    logger.info("RAG workflow initialized")

    # Initialize conversation memory (session-scoped multi-turn context).
    # InMemoryStore is the default single-instance backend; swap for a
    # distributed backend (Redis/DB) in multi-replica deployments.
    conversation_memory = InMemoryStore()
    logger.info("Conversation memory initialized (%s)", conversation_memory.name)

    # Start gRPC server if enabled (Phase 7.4)
    if settings.use_grpc:
        try:
            from .grpc import GrpcServer

            grpc_server = GrpcServer(
                host=settings.grpc_host,
                port=settings.grpc_port,
            )
            await grpc_server.start(
                es_connector=es_connector,
                qdrant_connector=qdrant_connector,
                llm_provider=llm_provider,
                rag_workflow=rag_workflow,
            )
            logger.info(f"gRPC server enabled on {settings.grpc_host}:{settings.grpc_port}")
        except Exception as e:
            logger.error(f"Failed to start gRPC server: {e}")
            logger.warning("Continuing with REST API only...")

    yield

    # Shutdown
    logger.info("Shutting down Epic RAG Agent...")

    # Shutdown gRPC server
    if settings.use_grpc and grpc_server:
        try:
            await grpc_server.stop()
            logger.info("gRPC server stopped")
        except Exception as e:
            logger.warning(f"Error stopping gRPC server: {e}")

    # Shutdown OpenTelemetry
    try:
        shutdown_telemetry()
        logger.info("OpenTelemetry shutdown complete")
    except Exception as e:
        logger.warning(f"Error shutting down OpenTelemetry: {e}")

    await es_connector.disconnect()
    await qdrant_connector.disconnect()
    logger.info("Disconnected from all services")


# Initialize FastAPI app
app = FastAPI(
    title="Epic RAG Agent",
    description="Hybrid Rust + Python Enterprise RAG System - Phase 1: Python Agent",
    version=__version__,
    lifespan=lifespan,
)

# Add CORS middleware
app.add_middleware(
    CORSMiddleware,
    allow_origins=["*"],  # Configure appropriately for production
    allow_credentials=True,
    allow_methods=["*"],
    allow_headers=["*"],
)

# Add Prometheus metrics instrumentation
Instrumentator().instrument(app).expose(app)


@app.get("/health", response_model=HealthResponse)
async def health_check() -> HealthResponse:
    """Health check endpoint."""
    # Connectors are initialized in lifespan() before requests are served.
    # Use an explicit guard (not ``assert``, which is stripped under python -O)
    # so a request arriving before startup completes gets a clean 503.
    if es_connector is None or qdrant_connector is None:
        raise HTTPException(status_code=503, detail="Service not ready")
    # Check service connectivity
    es_healthy = await es_connector.health_check()
    qdrant_healthy = await qdrant_connector.health_check()

    services = {
        "elasticsearch": "healthy" if es_healthy else "unhealthy",
        "qdrant": "healthy" if qdrant_healthy else "unhealthy",
    }

    overall_status = "healthy" if all([es_healthy, qdrant_healthy]) else "degraded"

    return HealthResponse(
        status=overall_status,
        version=__version__,
        services=services,
    )


def _content_id(content: str) -> str:
    """Stable, process-independent short id derived from content."""
    return hashlib.sha1(content.encode("utf-8")).hexdigest()[:16]


def _to_document(src: Any) -> Document:
    """Coerce a source into a :class:`Document`.

    Accepts an existing ``Document`` or a plain dict (``content``/``score``/
    ``metadata``/optional ``id``). Missing ``id`` gets a stable synthetic id
    derived from content, since ``Document.id`` is required.
    """
    if isinstance(src, Document):
        return src
    if isinstance(src, dict):
        content = src.get("content", "")
        # Derive a *stable* synthetic id from content. ``hash()`` is salted per
        # process (PYTHONHASHSEED) and would give a different id every run, so
        # anything downstream keyed on the id (dedup/caching/logs) would break.
        doc_id = src.get("id") or f"src-{_content_id(content)}"
        return Document(
            id=doc_id,
            content=content,
            score=src.get("score"),
            metadata=src.get("metadata", {}),
        )
    # Last resort: wrap the raw value as opaque content.
    content = str(src)
    return Document(id=f"src-{_content_id(content)}", content=content, score=None, metadata={})


@app.post("/ask", response_model=QueryResponse)
async def ask(request: QueryRequest) -> QueryResponse:
    """RAG query endpoint with hybrid search.

    Args:
        request: Query request with user question

    Returns:
        Generated answer with source documents

    Raises:
        HTTPException: If query processing fails
    """
    logger.info(f"Received query: {request.query}")

    # rag_workflow is initialized in lifespan() before requests are served.
    # Explicit guard (not ``assert``, stripped under python -O) → clean 503.
    if rag_workflow is None:
        raise HTTPException(status_code=503, detail="Service not ready")
    try:
        # Execute RAG workflow (memory-aware when session_id is supplied)
        result = await rag_workflow.run(
            request.query,
            session_id=request.session_id,
            memory=conversation_memory,
        )

        # Check for errors
        if result.get("error"):
            logger.error(f"Workflow error: {result['error']}")
            raise HTTPException(status_code=500, detail=result["error"])

        # Normalize sources: tolerate both Document objects (live workflow)
        # and plain dicts (tests / external callers) so response validation
        # never breaks on shape differences.
        raw_sources = result.get("merged_results", []) or []
        sources = [_to_document(src) for src in raw_sources[:5]]

        # Build response
        response = QueryResponse(
            query=request.query,
            answer=result["llm_response"],
            sources=sources,  # Return top 5 sources
            metadata={
                "bm25_results_count": len(result.get("bm25_results", [])),
                "vector_results_count": len(result.get("vector_results", [])),
                "merged_results_count": len(result.get("merged_results", [])),
            },
        )

        logger.info("Query processed successfully")
        return response

    except Exception as e:
        logger.error(f"Query processing failed: {e}")
        raise HTTPException(status_code=500, detail=str(e))


@app.get("/")
async def root() -> dict:
    """Root endpoint with API information."""
    return {
        "name": "Epic RAG Agent",
        "version": __version__,
        "status": "operational",
        "endpoints": {
            "health": "/health",
            "query": "/ask",
            "docs": "/docs",
        },
    }


if __name__ == "__main__":
    import uvicorn

    uvicorn.run(
        "src.main:app",
        host=settings.api_host,
        port=settings.api_port,
        reload=True,
        log_level=settings.log_level.lower(),
    )
