"""LangGraph-backed RAG runner.

This is the concrete :class:`WorkflowRunner` implementation. All framework
imports (LangGraph, LangChain message types) live HERE — callers that depend
only on ``WorkflowRunner`` never see them.

The node logic (search/merge/generate) is expressed in domain terms: it
reads :class:`~epic_rag_agent.models.schemas.Document` objects and writes a
plain state dict, and the generate step formats prompts with domain strings
rather than leaking ``SystemMessage``/``HumanMessage`` into business code.
"""

from __future__ import annotations

import logging
import time
from typing import Any, List, Optional, TypedDict

from langchain_core.messages import HumanMessage, SystemMessage
from langgraph.graph import END, StateGraph

from ..connectors import ElasticsearchConnector, QdrantConnector
from ..llm import BaseLLMProvider
from ..metrics import (
    llm_api_calls_total,
    llm_api_duration_seconds,
    llm_api_errors_total,
    query_errors_total,
    query_processing_duration_seconds,
    query_success_total,
    search_duration_seconds,
    search_operations_total,
    search_results_count,
    workflow_step_duration_seconds,
    workflow_step_errors_total,
)
from ..models.schemas import Document
from .base import WorkflowContext, WorkflowResult, WorkflowRunner

logger = logging.getLogger(__name__)


class _RAGState(TypedDict, total=False):
    """Internal LangGraph state.

    Framework-private: not part of the public domain API. Total=False so
    every node may return a partial update.
    """

    query: str
    session_id: Optional[str]
    history: str
    top_k: int
    bm25_results: List[Document]
    vector_results: List[Document]
    merged_results: List[Document]
    llm_response: str
    error: str


class LangGraphRAGRunner(WorkflowRunner):
    """RAG runner orchestrated by LangGraph.

    The graph topology (search -> merge -> generate) and all LangChain types
    are encapsulated here. Externally this class is just a
    :class:`WorkflowRunner`.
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
        self.es_connector = es_connector
        self.qdrant_connector = qdrant_connector
        self.llm_provider = llm_provider
        self.llm = llm_provider.client
        self.top_k = top_k
        self.bm25_weight = bm25_weight
        self.vector_weight = vector_weight
        self.graph = self._build_graph()

        logger.info(
            "LangGraphRAGRunner initialized with %s (model: %s)",
            llm_provider.provider_name,
            llm_provider.model,
        )

    # -- public API ---------------------------------------------------------

    async def run(
        self,
        query: str,
        context: Optional[WorkflowContext] = None,
    ) -> WorkflowResult:
        """Execute the RAG workflow, returning a domain result.

        When ``context.session_id`` and a :class:`BaseMemory` are supplied,
        recent conversation history is injected into the prompt and the new
        turn is recorded after generation.
        """
        context = context or WorkflowContext()
        # Effective top_k is carried per-run inside the state dict so concurrent
        # runs on a shared runner instance never observe each other's override
        # (the runner is a module-global singleton under FastAPI). Nodes read it
        # off ``state``, not ``self``.
        top_k = context.top_k or self.top_k
        history = ""
        if context.session_id and context.memory is not None:
            history = await context.memory.render_history(context.session_id)

        initial_state: _RAGState = {
            "query": query,
            "session_id": context.session_id,
            "history": history,
            "top_k": top_k,
            "bm25_results": [],
            "vector_results": [],
            "merged_results": [],
            "llm_response": "",
            "error": "",
        }

        logger.info("Starting RAG workflow for query: %s", query)
        start_time = time.time()
        try:
            state = await self.graph.ainvoke(initial_state)
            query_success_total.inc()
            query_processing_duration_seconds.observe(time.time() - start_time)

            # Record the turn into memory (best-effort).
            if context.session_id and context.memory is not None:
                await context.memory.add_user_message(context.session_id, query)
                answer = state.get("llm_response", "")
                if answer:
                    await context.memory.add_assistant_message(context.session_id, answer)

            return WorkflowResult(
                query=state.get("query", query),
                answer=state.get("llm_response", ""),
                bm25_results=state.get("bm25_results", []) or [],
                vector_results=state.get("vector_results", []) or [],
                merged_results=state.get("merged_results", []) or [],
                sources=(state.get("merged_results", []) or [])[:5],
                error=state.get("error") or None,
                metadata={
                    "provider": self.llm_provider.provider_name,
                    "model": self.llm_provider.model,
                },
            )
        except Exception as exc:  # pragma: no cover - defensive
            logger.error("RAG workflow failed: %s", exc)
            query_errors_total.labels(error_type=type(exc).__name__).inc()
            query_processing_duration_seconds.observe(time.time() - start_time)
            return WorkflowResult(
                query=query,
                answer="I apologize, but I encountered an error processing your query.",
                error=str(exc),
            )

    # -- graph construction -------------------------------------------------

    def _build_graph(self) -> Any:
        """Build and compile the LangGraph workflow."""
        workflow = StateGraph(_RAGState)
        workflow.add_node("search", self._search_node)
        workflow.add_node("merge", self._merge_node)
        workflow.add_node("generate", self._generate_node)
        workflow.set_entry_point("search")
        workflow.add_edge("search", "merge")
        workflow.add_edge("merge", "generate")
        workflow.add_edge("generate", END)
        return workflow.compile()

    # -- nodes (domain logic, framework only for message types) -------------

    async def _search_node(self, state: _RAGState) -> _RAGState:
        """Parallel BM25 + vector retrieval."""
        query = state["query"]
        top_k = state.get("top_k", self.top_k)
        logger.info("Executing hybrid search for query: %s", query)
        start_time = time.time()
        try:
            bm25_start = time.time()
            search_operations_total.labels(search_type="bm25", backend="elasticsearch").inc()
            bm25_results = await self.es_connector.search(query, top_k)
            search_duration_seconds.labels(search_type="bm25", backend="elasticsearch").observe(
                time.time() - bm25_start
            )
            search_results_count.labels(search_type="bm25", backend="elasticsearch").observe(
                len(bm25_results)
            )

            vector_start = time.time()
            search_operations_total.labels(search_type="vector", backend="qdrant").inc()
            vector_results = await self.qdrant_connector.search(query, top_k)
            search_duration_seconds.labels(search_type="vector", backend="qdrant").observe(
                time.time() - vector_start
            )
            search_results_count.labels(search_type="vector", backend="qdrant").observe(
                len(vector_results)
            )

            state["bm25_results"] = bm25_results
            state["vector_results"] = vector_results
            logger.info(
                "Retrieved %d BM25 results, %d vector results",
                len(bm25_results),
                len(vector_results),
            )
            workflow_step_duration_seconds.labels(step_name="search").observe(
                time.time() - start_time
            )
        except Exception as exc:
            logger.error("Search node failed: %s", exc)
            workflow_step_errors_total.labels(
                step_name="search", error_type=type(exc).__name__
            ).inc()
            state["error"] = f"Search failed: {exc}"
        return state

    async def _merge_node(self, state: _RAGState) -> _RAGState:
        """Reciprocal Rank Fusion of the two result lists."""
        bm25_results = state.get("bm25_results", []) or []
        vector_results = state.get("vector_results", []) or []
        top_k = state.get("top_k", self.top_k)
        logger.info("Merging search results with Reciprocal Rank Fusion")
        start_time = time.time()
        try:
            k = 60  # RRF constant
            scores: dict = {}
            for rank, doc in enumerate(bm25_results, 1):
                scores[doc.id] = scores.get(doc.id, 0.0) + self.bm25_weight / (k + rank)
            for rank, doc in enumerate(vector_results, 1):
                scores[doc.id] = scores.get(doc.id, 0.0) + self.vector_weight / (k + rank)

            doc_map = {doc.id: doc for doc in list(bm25_results) + list(vector_results)}
            sorted_ids = sorted(scores.keys(), key=lambda x: scores[x], reverse=True)

            merged: List[Document] = []
            for doc_id in sorted_ids[:top_k]:
                doc = doc_map[doc_id]
                doc.score = scores[doc_id]
                merged.append(doc)

            state["merged_results"] = merged
            logger.info("Merged to %d unique results", len(merged))
            workflow_step_duration_seconds.labels(step_name="merge").observe(
                time.time() - start_time
            )
        except Exception as exc:
            logger.error("Merge node failed: %s", exc)
            workflow_step_errors_total.labels(
                step_name="merge", error_type=type(exc).__name__
            ).inc()
            state["error"] = f"Merge failed: {exc}"
        return state

    async def _generate_node(self, state: _RAGState) -> _RAGState:
        """Generate the final answer from fused context.

        Prompt construction is done with plain domain strings; LangChain
        message wrappers are used only at the final ``ainvoke`` boundary.
        """
        query = state["query"]
        documents = state.get("merged_results", []) or []
        history = state.get("history", "") or ""
        logger.info("Generating LLM response with %d context documents", len(documents))
        start_time = time.time()
        try:
            context_parts = [
                f"[Document {i}]\n{doc.content}\n" for i, doc in enumerate(documents[:5], 1)
            ]
            context = "\n".join(context_parts)

            system_prompt = (
                "You are a helpful AI assistant that answers questions based on the "
                "provided context.\nUse the context documents to provide accurate, "
                "well-structured answers.\nIf the context doesn't contain enough "
                "information to answer the question, acknowledge this limitation.\n"
                "Cite document numbers [Document N] when referencing specific information."
            )
            user_body_parts = []
            if history:
                user_body_parts.append(f"Prior conversation:\n{history}\n")
            user_body_parts.append(f"Context:\n{context}")
            user_body_parts.append(f"Question: {query}")
            user_body_parts.append("Answer:")
            user_body = "\n\n".join(user_body_parts)

            llm_start = time.time()
            llm_api_calls_total.labels(
                provider=self.llm_provider.provider_name, model=self.llm_provider.model
            ).inc()
            response = await self.llm.ainvoke(
                [
                    SystemMessage(content=system_prompt),
                    HumanMessage(content=user_body),
                ]
            )
            # response.content may be str or a content-block list; coerce to str.
            state["llm_response"] = (
                response.content if isinstance(response.content, str) else str(response.content)
            )
            llm_api_duration_seconds.labels(
                provider=self.llm_provider.provider_name, model=self.llm_provider.model
            ).observe(time.time() - llm_start)
            logger.info("LLM response generated successfully")
            workflow_step_duration_seconds.labels(step_name="generate").observe(
                time.time() - start_time
            )
        except Exception as exc:
            logger.error("Generate node failed: %s", exc)
            llm_api_errors_total.labels(
                provider=self.llm_provider.provider_name, error_type=type(exc).__name__
            ).inc()
            workflow_step_errors_total.labels(
                step_name="generate", error_type=type(exc).__name__
            ).inc()
            state["error"] = f"Generation failed: {exc}"
            state["llm_response"] = "I apologize, but I encountered an error generating a response."
        return state
