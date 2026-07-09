"""Framework-agnostic workflow abstractions.

This module defines the domain-level contract for RAG workflows. The business
logic depends ONLY on these types — the concrete orchestration framework
(LangGraph, LangChain) is an implementation detail confined to the concrete
runner classes (e.g. ``LangGraphRAGRunner``).

This isolation lets us swap or evolve the underlying framework without
touching callers (FastAPI, gRPC servicer, tests).
"""

from __future__ import annotations

import logging
from abc import ABC, abstractmethod
from dataclasses import dataclass, field
from typing import TYPE_CHECKING, Any, List, Optional

if TYPE_CHECKING:
    from ..memory.base import BaseMemory
    from ..models.schemas import Document

logger = logging.getLogger(__name__)


@dataclass
class WorkflowResult:
    """Domain-level result of a RAG workflow run.

    Decoupled from any framework's state dict. Callers (REST/gRPC) consume
    this stable shape instead of the framework-specific ``RAGState``.
    """

    query: str
    answer: str
    sources: List["Document"] = field(default_factory=list)
    bm25_results: List["Document"] = field(default_factory=list)
    vector_results: List["Document"] = field(default_factory=list)
    merged_results: List["Document"] = field(default_factory=list)
    metadata: dict = field(default_factory=dict)
    error: Optional[str] = None

    @property
    def ok(self) -> bool:
        """Whether the workflow completed without an error."""
        return self.error is None

    def to_state(self) -> dict:
        """Render as a legacy state dict for backward compatibility.

        Existing callers and tests read keys like ``llm_response`` and
        ``merged_results`` off a plain dict. This preserves that contract.
        """
        return {
            "query": self.query,
            "bm25_results": self.bm25_results,
            "vector_results": self.vector_results,
            "merged_results": self.merged_results,
            "llm_response": self.answer,
            "error": self.error or "",
        }


@dataclass
class WorkflowContext:
    """Per-request execution context.

    Carries the optional session/memory handle and any runtime knobs so the
    runner does not need to know about transport-level concerns.
    """

    session_id: Optional[str] = None
    memory: Optional["BaseMemory"] = None
    top_k: Optional[int] = None
    extra: dict = field(default_factory=dict)


class WorkflowRunner(ABC):
    """Abstract RAG workflow runner.

    Concrete implementations orchestrate retrieval, fusion and generation
    using whichever framework they prefer. The rest of the system programs
    against this interface.
    """

    @abstractmethod
    async def run(
        self,
        query: str,
        context: Optional[WorkflowContext] = None,
    ) -> WorkflowResult:
        """Execute the RAG workflow for a single query.

        Args:
            query: User query text.
            context: Optional execution context (session/memory/overrides).

        Returns:
            A :class:`WorkflowResult` with the generated answer and sources.
        """
        raise NotImplementedError


def build_default_context(
    session_id: Optional[str] = None,
    memory: Optional["BaseMemory"] = None,
    **extra: Any,
) -> WorkflowContext:
    """Build a :class:`WorkflowContext` from common kwargs."""
    return WorkflowContext(session_id=session_id, memory=memory, extra=dict(extra))
