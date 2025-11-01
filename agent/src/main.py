"""FastAPI server for RAG system."""

import logging
from contextlib import asynccontextmanager
from typing import AsyncIterator

from fastapi import FastAPI, HTTPException
from fastapi.middleware.cors import CORSMiddleware
from prometheus_fastapi_instrumentator import Instrumentator

from . import __version__
from .config.settings import settings
from .connectors import ElasticsearchConnector, QdrantConnector
from .llm import LLMFactory
from .models.schemas import HealthResponse, QueryRequest, QueryResponse
from .workflows import RAGWorkflow

# Configure logging
logging.basicConfig(
    level=settings.log_level,
    format="%(asctime)s - %(name)s - %(levelname)s - %(message)s",
)
logger = logging.getLogger(__name__)

# Global connector instances
es_connector: ElasticsearchConnector
qdrant_connector: QdrantConnector
rag_workflow: RAGWorkflow


@asynccontextmanager
async def lifespan(app: FastAPI) -> AsyncIterator[None]:
    """Application lifespan manager for startup/shutdown tasks."""
    global es_connector, qdrant_connector, rag_workflow

    # Startup
    logger.info("Starting Epic RAG Agent...")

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
        api_key=qdrant_api_key,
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

    yield

    # Shutdown
    logger.info("Shutting down Epic RAG Agent...")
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

    try:
        # Execute RAG workflow
        result = await rag_workflow.run(request.query)

        # Check for errors
        if result.get("error"):
            logger.error(f"Workflow error: {result['error']}")
            raise HTTPException(status_code=500, detail=result["error"])

        # Build response
        response = QueryResponse(
            query=request.query,
            answer=result["llm_response"],
            sources=result["merged_results"][:5],  # Return top 5 sources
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
