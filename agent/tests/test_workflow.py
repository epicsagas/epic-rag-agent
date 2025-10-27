"""Tests for LangGraph RAG workflow."""

import pytest
from unittest.mock import AsyncMock, patch

from src.workflows import RAGWorkflow
from src.models.schemas import Document


class TestRAGWorkflow:
    """Tests for RAG workflow orchestration."""

    @pytest.fixture
    def workflow(self, mock_es_connector, mock_qdrant_connector, mock_openai_api_key):
        """Create RAG workflow instance."""
        return RAGWorkflow(
            es_connector=mock_es_connector,
            qdrant_connector=mock_qdrant_connector,
            openai_api_key=mock_openai_api_key,
            top_k=10,
            bm25_weight=0.5,
            vector_weight=0.5,
        )

    @pytest.mark.asyncio
    async def test_search_node_executes_parallel_search(
        self, workflow, mock_es_connector, mock_qdrant_connector, sample_documents
    ):
        """Test that search node executes both BM25 and vector search."""
        mock_es_connector.search.return_value = sample_documents[:2]
        mock_qdrant_connector.search.return_value = sample_documents[1:]

        state = {"query": "test query"}
        result = await workflow._search_node(state)

        assert len(result["bm25_results"]) == 2
        assert len(result["vector_results"]) == 2
        mock_es_connector.search.assert_called_once()
        mock_qdrant_connector.search.assert_called_once()

    @pytest.mark.asyncio
    async def test_merge_node_applies_reciprocal_rank_fusion(self, workflow):
        """Test that merge node correctly applies RRF algorithm."""
        # Create documents with overlapping IDs
        bm25_docs = [
            Document(id="doc1", content="content1", metadata={}, score=0.9),
            Document(id="doc2", content="content2", metadata={}, score=0.8),
        ]
        vector_docs = [
            Document(id="doc2", content="content2", metadata={}, score=0.85),
            Document(id="doc3", content="content3", metadata={}, score=0.7),
        ]

        state = {
            "query": "test",
            "bm25_results": bm25_docs,
            "vector_results": vector_docs,
        }

        result = await workflow._merge_node(state)
        merged = result["merged_results"]

        # Check that results are merged and scored
        assert len(merged) == 3
        assert all(doc.score is not None for doc in merged)
        # doc2 should rank highest (appears in both result sets)
        assert merged[0].id == "doc2"

    @pytest.mark.asyncio
    async def test_generate_node_creates_llm_response(self, workflow, sample_documents):
        """Test that generate node produces LLM response."""
        state = {
            "query": "What is machine learning?",
            "merged_results": sample_documents,
        }

        # Mock LLM response
        mock_response = type("Response", (), {"content": "Machine learning is..."})()
        with patch.object(workflow.llm, "ainvoke", return_value=mock_response):
            result = await workflow._generate_node(state)

        assert result["llm_response"] == "Machine learning is..."
        assert "error" not in result or not result["error"]

    @pytest.mark.asyncio
    async def test_workflow_end_to_end(
        self, workflow, mock_es_connector, mock_qdrant_connector, sample_documents
    ):
        """Test complete workflow execution."""
        # Setup mocks
        mock_es_connector.search.return_value = sample_documents[:2]
        mock_qdrant_connector.search.return_value = sample_documents[1:]

        mock_response = type("Response", (), {"content": "Test answer"})()
        with patch.object(workflow.llm, "ainvoke", return_value=mock_response):
            result = await workflow.run("test query")

        assert result["query"] == "test query"
        assert result["llm_response"] == "Test answer"
        assert len(result["merged_results"]) > 0
        assert "error" not in result or not result["error"]
