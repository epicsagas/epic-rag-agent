"""Data models and schemas for RAG system."""

from typing import Any, Dict, List, Optional

from pydantic import BaseModel, Field


class Document(BaseModel):
    """Document representation with content and metadata."""

    id: str = Field(..., description="Unique document identifier")
    content: str = Field(..., description="Document text content")
    metadata: Dict[str, Any] = Field(
        default_factory=dict,
        description="Document metadata (source, timestamp, etc.)",
    )
    score: Optional[float] = Field(None, description="Relevance score")


class QueryRequest(BaseModel):
    """Request model for RAG query endpoint."""

    query: str = Field(..., description="User query", min_length=1)
    top_k: Optional[int] = Field(None, description="Number of results to retrieve")
    use_hybrid_search: bool = Field(
        default=True,
        description="Use hybrid search (BM25 + vector)",
    )
    session_id: Optional[str] = Field(
        default=None,
        description=(
            "Optional session id. When set, conversation history for this "
            "session is included as context and the new turn is recorded. "
            "Omit for stateless single-shot queries."
        ),
    )


class QueryResponse(BaseModel):
    """Response model for RAG query endpoint."""

    query: str = Field(..., description="Original user query")
    answer: str = Field(..., description="LLM-generated answer")
    sources: List[Document] = Field(
        default_factory=list,
        description="Source documents used for generation",
    )
    metadata: Dict[str, Any] = Field(
        default_factory=dict,
        description="Additional response metadata (latency, model, etc.)",
    )


class HealthResponse(BaseModel):
    """Health check response."""

    status: str = Field(..., description="Service status")
    version: str = Field(..., description="Application version")
    services: Dict[str, str] = Field(
        default_factory=dict,
        description="External service connectivity status",
    )
