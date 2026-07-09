"""Legacy RAG workflow facade (backward-compatibility shim).

Historically ``RAGWorkflow`` owned both the orchestration logic and the
LangGraph plumbing. That coupling is now isolated in
:class:`~epic_rag_agent.workflows.langgraph_runner.LangGraphRAGRunner`.

This module keeps the old name and call signature alive so existing
callers (FastAPI ``/ask``, gRPC servicer, 14 test files) keep working:

    >>> workflow = RAGWorkflow(es, qdrant, llm_provider)
    >>> state = await workflow.run("What is RAG?")  # returns a state dict

New code should depend on :class:`WorkflowRunner` instead.
"""

from __future__ import annotations

import logging
from typing import Any, Optional

from ..connectors import ElasticsearchConnector, QdrantConnector
from ..llm import BaseLLMProvider
from ..memory import BaseMemory
from .base import WorkflowContext
from .langgraph_runner import LangGraphRAGRunner

logger = logging.getLogger(__name__)


class RAGWorkflow:
    """Backward-compatible RAG workflow.

    Delegates to :class:`LangGraphRAGRunner` while preserving the original
    ``run(query: str) -> dict`` contract. Memory-aware variants are exposed
    via the optional ``session_id`` / ``memory`` arguments.
    """

    def __init__(
        self,
        es_connector: ElasticsearchConnector,
        qdrant_connector: QdrantConnector,
        llm_provider: BaseLLMProvider,
        top_k: int = 10,
        bm25_weight: float = 0.5,
        vector_weight: float = 0.5,
    ) -> None:
        self._runner = LangGraphRAGRunner(
            es_connector=es_connector,
            qdrant_connector=qdrant_connector,
            llm_provider=llm_provider,
            top_k=top_k,
            bm25_weight=bm25_weight,
            vector_weight=vector_weight,
        )
        # Expose attributes historically present on RAGWorkflow for any
        # caller or test that introspects them.
        self.es_connector = es_connector
        self.qdrant_connector = qdrant_connector
        self.llm_provider = llm_provider
        self.llm = self._runner.llm
        self.top_k = top_k
        self.bm25_weight = bm25_weight
        self.vector_weight = vector_weight
        self.graph = self._runner.graph

    @property
    def runner(self) -> LangGraphRAGRunner:
        """Access the underlying runner (for advanced callers)."""
        return self._runner

    # -- node accessors preserved for backward compatibility --
    # Older tests/introspection reached into RAGWorkflow._search_node /
    # _merge_node / _generate_node directly. They now live on the runner;
    # these delegating aliases keep that surface working.

    # These mirror the runner's ``async def`` nodes exactly (awaitable
    # coroutines), so callers that ``await workflow._search_node(...)`` see the
    # same contract as the real nodes rather than a coroutine-returning shim.
    async def _search_node(self, state: Any) -> Any:
        """Delegate to the runner's search node."""
        return await self._runner._search_node(state)

    async def _merge_node(self, state: Any) -> Any:
        """Delegate to the runner's merge node."""
        return await self._runner._merge_node(state)

    async def _generate_node(self, state: Any) -> Any:
        """Delegate to the runner's generate node."""
        return await self._runner._generate_node(state)

    async def run(
        self,
        query: str,
        session_id: Optional[str] = None,
        memory: Optional[BaseMemory] = None,
    ) -> dict:
        """Execute the RAG workflow and return a legacy state dict.

        Args:
            query: User query text.
            session_id: Optional session id for multi-turn context.
            memory: Optional memory backend; ignored without ``session_id``.

        Returns:
            Legacy state dict (``llm_response``, ``merged_results``, ...),
            unchanged from the original contract.
        """
        context = WorkflowContext(session_id=session_id, memory=memory)
        result = await self._runner.run(query, context)
        return result.to_state()
