"""LangGraph RAG workflow with hybrid search orchestration."""

import logging
import time
from typing import List, TypedDict

from langchain_core.messages import HumanMessage, SystemMessage
from langgraph.graph import END, StateGraph

from ..connectors import ElasticsearchConnector, QdrantConnector
from ..llm import BaseLLMProvider, LLMFactory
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

logger = logging.getLogger(__name__)


class RAGState(TypedDict):
    """State definition for RAG workflow."""

    query: str
    bm25_results: List[Document]
    vector_results: List[Document]
    merged_results: List[Document]
    llm_response: str
    error: str


class RAGWorkflow:
    """LangGraph workflow for RAG with hybrid search."""

    def __init__(
        self,
        es_connector: ElasticsearchConnector,
        qdrant_connector: QdrantConnector,
        llm_provider: BaseLLMProvider,
        top_k: int = 10,
        bm25_weight: float = 0.5,
        vector_weight: float = 0.5,
    ) -> None:
        """Initialize RAG workflow.

        Args:
            es_connector: Elasticsearch connector instance
            qdrant_connector: Qdrant connector instance
            llm_provider: LLM provider instance (created by LLMFactory)
            top_k: Number of results to retrieve from each search
            bm25_weight: Weight for BM25 scores in hybrid fusion
            vector_weight: Weight for vector scores in hybrid fusion
        """
        self.es_connector = es_connector
        self.qdrant_connector = qdrant_connector
        self.llm_provider = llm_provider
        self.llm = llm_provider.client
        self.top_k = top_k
        self.bm25_weight = bm25_weight
        self.vector_weight = vector_weight

        logger.info(
            f"RAG workflow initialized with {llm_provider.provider_name} "
            f"(model: {llm_provider.model})"
        )

        # Build workflow graph
        self.graph = self._build_graph()

    def _build_graph(self) -> StateGraph:
        """Build LangGraph workflow."""
        workflow = StateGraph(RAGState)

        # Add nodes
        workflow.add_node("search", self._search_node)
        workflow.add_node("merge", self._merge_node)
        workflow.add_node("generate", self._generate_node)

        # Define edges
        workflow.set_entry_point("search")
        workflow.add_edge("search", "merge")
        workflow.add_edge("merge", "generate")
        workflow.add_edge("generate", END)

        return workflow.compile()

    async def _search_node(self, state: RAGState) -> RAGState:
        """Perform parallel BM25 and vector search.

        Args:
            state: Current workflow state

        Returns:
            Updated state with search results
        """
        query = state["query"]
        logger.info(f"Executing hybrid search for query: {query}")

        start_time = time.time()

        try:
            # BM25 search
            bm25_start = time.time()
            search_operations_total.labels(search_type="bm25", backend="elasticsearch").inc()
            bm25_results = await self.es_connector.search(query, self.top_k)
            bm25_duration = time.time() - bm25_start
            search_duration_seconds.labels(
                search_type="bm25", backend="elasticsearch"
            ).observe(bm25_duration)
            search_results_count.labels(
                search_type="bm25", backend="elasticsearch"
            ).observe(len(bm25_results))

            # Vector search
            vector_start = time.time()
            search_operations_total.labels(search_type="vector", backend="qdrant").inc()
            vector_results = await self.qdrant_connector.search(query, self.top_k)
            vector_duration = time.time() - vector_start
            search_duration_seconds.labels(
                search_type="vector", backend="qdrant"
            ).observe(vector_duration)
            search_results_count.labels(
                search_type="vector", backend="qdrant"
            ).observe(len(vector_results))

            state["bm25_results"] = bm25_results
            state["vector_results"] = vector_results
            logger.info(
                f"Retrieved {len(bm25_results)} BM25 results, "
                f"{len(vector_results)} vector results"
            )

            # Record workflow step duration
            workflow_step_duration_seconds.labels(step_name="search").observe(
                time.time() - start_time
            )

        except Exception as e:
            logger.error(f"Search node failed: {e}")
            workflow_step_errors_total.labels(
                step_name="search", error_type=type(e).__name__
            ).inc()
            state["error"] = f"Search failed: {str(e)}"

        return state

    async def _merge_node(self, state: RAGState) -> RAGState:
        """Merge and re-rank search results using Reciprocal Rank Fusion.

        Args:
            state: Current workflow state

        Returns:
            Updated state with merged results
        """
        bm25_results = state.get("bm25_results", [])
        vector_results = state.get("vector_results", [])

        logger.info("Merging search results with Reciprocal Rank Fusion")

        start_time = time.time()

        try:
            # Reciprocal Rank Fusion (RRF)
            k = 60  # RRF constant
            scores = {}

            # Score BM25 results
            for rank, doc in enumerate(bm25_results, 1):
                doc_id = doc.id
                rrf_score = self.bm25_weight / (k + rank)
                scores[doc_id] = scores.get(doc_id, 0) + rrf_score

            # Score vector results
            for rank, doc in enumerate(vector_results, 1):
                doc_id = doc.id
                rrf_score = self.vector_weight / (k + rank)
                scores[doc_id] = scores.get(doc_id, 0) + rrf_score

            # Create document map
            doc_map = {doc.id: doc for doc in bm25_results + vector_results}

            # Sort by fused score
            sorted_ids = sorted(scores.keys(), key=lambda x: scores[x], reverse=True)

            # Create merged results with updated scores
            merged = []
            for doc_id in sorted_ids[: self.top_k]:
                doc = doc_map[doc_id]
                doc.score = scores[doc_id]
                merged.append(doc)

            state["merged_results"] = merged
            logger.info(f"Merged to {len(merged)} unique results")

            # Record workflow step duration
            workflow_step_duration_seconds.labels(step_name="merge").observe(
                time.time() - start_time
            )

        except Exception as e:
            logger.error(f"Merge node failed: {e}")
            workflow_step_errors_total.labels(
                step_name="merge", error_type=type(e).__name__
            ).inc()
            state["error"] = f"Merge failed: {str(e)}"

        return state

    async def _generate_node(self, state: RAGState) -> RAGState:
        """Generate LLM response using retrieved context.

        Args:
            state: Current workflow state

        Returns:
            Updated state with LLM response
        """
        query = state["query"]
        documents = state.get("merged_results", [])

        logger.info(f"Generating LLM response with {len(documents)} context documents")

        start_time = time.time()

        try:
            # Build context from top documents
            context_parts = []
            for i, doc in enumerate(documents[:5], 1):  # Use top 5 for context
                context_parts.append(f"[Document {i}]\n{doc.content}\n")

            context = "\n".join(context_parts)

            # Create prompt messages
            system_prompt = """You are a helpful AI assistant that answers questions based on the provided context.
Use the context documents to provide accurate, well-structured answers.
If the context doesn't contain enough information to answer the question, acknowledge this limitation.
Cite document numbers [Document N] when referencing specific information."""

            messages = [
                SystemMessage(content=system_prompt),
                HumanMessage(
                    content=f"Context:\n{context}\n\nQuestion: {query}\n\nAnswer:"
                ),
            ]

            # Record LLM API call
            llm_start = time.time()
            llm_api_calls_total.labels(
                provider=self.llm_provider.provider_name, model=self.llm_provider.model
            ).inc()

            # Generate response
            response = await self.llm.ainvoke(messages)
            state["llm_response"] = response.content

            # Record LLM metrics
            llm_duration = time.time() - llm_start
            llm_api_duration_seconds.labels(
                provider=self.llm_provider.provider_name, model=self.llm_provider.model
            ).observe(llm_duration)

            logger.info("LLM response generated successfully")

            # Record workflow step duration
            workflow_step_duration_seconds.labels(step_name="generate").observe(
                time.time() - start_time
            )

        except Exception as e:
            logger.error(f"Generate node failed: {e}")
            llm_api_errors_total.labels(
                provider=self.llm_provider.provider_name, error_type=type(e).__name__
            ).inc()
            workflow_step_errors_total.labels(
                step_name="generate", error_type=type(e).__name__
            ).inc()
            state["error"] = f"Generation failed: {str(e)}"
            state["llm_response"] = (
                "I apologize, but I encountered an error generating a response."
            )

        return state

    async def run(self, query: str) -> RAGState:
        """Execute RAG workflow for a query.

        Args:
            query: User query text

        Returns:
            Final workflow state with LLM response
        """
        initial_state: RAGState = {
            "query": query,
            "bm25_results": [],
            "vector_results": [],
            "merged_results": [],
            "llm_response": "",
            "error": "",
        }

        logger.info(f"Starting RAG workflow for query: {query}")

        start_time = time.time()

        try:
            result = await self.graph.ainvoke(initial_state)
            logger.info("RAG workflow completed")

            # Record success metrics
            query_success_total.inc()
            query_processing_duration_seconds.observe(time.time() - start_time)

            return result

        except Exception as e:
            logger.error(f"RAG workflow failed: {e}")
            query_errors_total.labels(error_type=type(e).__name__).inc()
            query_processing_duration_seconds.observe(time.time() - start_time)

            # Return error state
            return {
                "query": query,
                "bm25_results": [],
                "vector_results": [],
                "merged_results": [],
                "llm_response": "I apologize, but I encountered an error processing your query.",
                "error": str(e),
            }
