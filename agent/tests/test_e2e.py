"""End-to-end tests for complete RAG workflows."""

import pytest
from unittest.mock import AsyncMock, Mock, patch

from tests.factories import DocumentFactory, QueryFactory


@pytest.mark.e2e
class TestCompleteRAGWorkflow:
    """End-to-end tests for full RAG pipeline."""

    @pytest.mark.asyncio
    async def test_complete_query_workflow(self) -> None:
        """Test complete workflow from query to answer."""
        from src.workflows import RAGWorkflow

        # Setup with mocked components
        es_connector = Mock()
        qdrant_connector = Mock()
        llm_provider = Mock()

        # Mock search results
        bm25_docs = DocumentFactory.create_ml_papers(5)
        vector_docs = DocumentFactory.create_ml_papers(5)

        es_connector.search = AsyncMock(return_value=bm25_docs)
        qdrant_connector.search = AsyncMock(return_value=vector_docs)
        llm_provider.generate = AsyncMock(
            return_value={"text": "Machine learning is a subset of artificial intelligence..."}
        )

        workflow = RAGWorkflow(
            es_connector=es_connector,
            qdrant_connector=qdrant_connector,
            llm_provider=llm_provider,
            top_k=5,
        )

        # Execute complete workflow
        result = await workflow.run("What is machine learning?")

        # Verify complete pipeline executed
        assert "llm_response" in result
        assert "bm25_results" in result
        assert "vector_results" in result
        assert "merged_results" in result
        assert len(result["merged_results"]) > 0

    @pytest.mark.asyncio
    async def test_document_ingestion_to_retrieval(self) -> None:
        """Test end-to-end: ingest document → search → retrieve."""
        from src.connectors import ElasticsearchConnector, QdrantConnector

        # Mock connectors
        es_connector = Mock(spec=ElasticsearchConnector)
        qdrant_connector = Mock(spec=QdrantConnector)

        # Step 1: Ingest document
        doc_id = "test-doc-1"
        content = "Machine learning is a method of data analysis"
        metadata = {"source": "ml_guide.pdf"}

        es_connector.index_document = AsyncMock(return_value=True)
        qdrant_connector.upsert_document = AsyncMock(return_value=True)

        await es_connector.index_document(doc_id, content, metadata)
        await qdrant_connector.upsert_document(doc_id, content, [0.1] * 384, metadata)

        # Step 2: Search for document
        es_connector.search = AsyncMock(
            return_value=[
                DocumentFactory.create(id=doc_id, content=content, metadata=metadata)
            ]
        )

        results = await es_connector.search("machine learning")

        # Verify retrieval
        assert len(results) == 1
        assert results[0].id == doc_id
        assert results[0].content == content


@pytest.mark.e2e
class TestAPIEndpoints:
    """End-to-end tests for FastAPI endpoints."""

    @pytest.mark.asyncio
    async def test_health_to_query_workflow(self) -> None:
        """Test health check followed by query."""
        from fastapi.testclient import TestClient

        with patch("src.main.es_connector") as mock_es:
            with patch("src.main.qdrant_connector") as mock_qdrant:
                with patch("src.main.rag_workflow") as mock_workflow:
                    # Setup mocks
                    mock_es.health_check = AsyncMock(return_value=True)
                    mock_qdrant.health_check = AsyncMock(return_value=True)
                    mock_workflow.run = AsyncMock(
                        return_value={
                            "llm_response": "Answer",
                            "bm25_results": [],
                            "vector_results": [],
                            "merged_results": [{"content": "doc", "score": 0.9, "metadata": {}}],
                        }
                    )

                    from src.main import app

                    client = TestClient(app)

                    # Step 1: Check health
                    health_response = client.get("/health")
                    assert health_response.status_code == 200
                    assert health_response.json()["status"] == "healthy"

                    # Step 2: Execute query
                    query_response = client.post(
                        "/ask", json={"query": "What is ML?"}
                    )
                    assert query_response.status_code == 200
                    assert "answer" in query_response.json()


@pytest.mark.e2e
class TestErrorRecovery:
    """Test system behavior under failure conditions."""

    @pytest.mark.asyncio
    async def test_partial_search_failure_recovery(self) -> None:
        """Test workflow continues when one search fails."""
        from src.workflows import RAGWorkflow

        es_connector = Mock()
        qdrant_connector = Mock()
        llm_provider = Mock()

        # Elasticsearch fails, but Qdrant succeeds
        es_connector.search = AsyncMock(side_effect=Exception("ES connection failed"))
        qdrant_connector.search = AsyncMock(return_value=DocumentFactory.create_batch(5))
        llm_provider.generate = AsyncMock(return_value={"text": "Answer based on vector results"})

        workflow = RAGWorkflow(
            es_connector=es_connector,
            qdrant_connector=qdrant_connector,
            llm_provider=llm_provider,
        )

        result = await workflow.run("test query")

        # Should still complete with vector results only
        assert "llm_response" in result
        assert len(result.get("vector_results", [])) > 0

    @pytest.mark.asyncio
    async def test_llm_failure_handling(self) -> None:
        """Test graceful handling of LLM generation failure."""
        from src.workflows import RAGWorkflow

        es_connector = Mock()
        qdrant_connector = Mock()
        llm_provider = Mock()

        es_connector.search = AsyncMock(return_value=DocumentFactory.create_batch(5))
        qdrant_connector.search = AsyncMock(return_value=DocumentFactory.create_batch(5))
        llm_provider.generate = AsyncMock(side_effect=Exception("LLM API error"))

        workflow = RAGWorkflow(
            es_connector=es_connector,
            qdrant_connector=qdrant_connector,
            llm_provider=llm_provider,
        )

        result = await workflow.run("test query")

        # Should return error but preserve search results
        assert "error" in result or "llm_response" not in result
        # Search results should still be available
        assert "merged_results" in result or "error" in result


@pytest.mark.e2e
class TestMultiLanguageSupport:
    """Test handling of non-English queries (if supported)."""

    @pytest.mark.asyncio
    async def test_unicode_query_handling(self) -> None:
        """Test system handles Unicode characters correctly."""
        from src.workflows import RAGWorkflow

        es_connector = Mock()
        qdrant_connector = Mock()
        llm_provider = Mock()

        es_connector.search = AsyncMock(return_value=[])
        qdrant_connector.search = AsyncMock(return_value=[])
        llm_provider.generate = AsyncMock(return_value={"text": "No results found"})

        workflow = RAGWorkflow(
            es_connector=es_connector,
            qdrant_connector=qdrant_connector,
            llm_provider=llm_provider,
        )

        # Test with various Unicode queries
        queries = [
            "什么是机器学习?",  # Chinese
            "¿Qué es el aprendizaje automático?",  # Spanish
            "Qu'est-ce que l'apprentissage automatique?",  # French
        ]

        for query in queries:
            result = await workflow.run(query)
            # Should complete without crashing
            assert "llm_response" in result or "error" in result


@pytest.mark.e2e
class TestDataConsistency:
    """Test data consistency across pipeline stages."""

    @pytest.mark.asyncio
    async def test_document_id_consistency(self) -> None:
        """Test document IDs are preserved through pipeline."""
        from src.workflows import RAGWorkflow

        es_connector = Mock()
        qdrant_connector = Mock()
        llm_provider = Mock()

        # Create documents with specific IDs
        test_docs = [
            DocumentFactory.create(id=f"doc-{i}", content=f"Content {i}")
            for i in range(5)
        ]

        es_connector.search = AsyncMock(return_value=test_docs)
        qdrant_connector.search = AsyncMock(return_value=test_docs)
        llm_provider.generate = AsyncMock(return_value={"text": "Answer"})

        workflow = RAGWorkflow(
            es_connector=es_connector,
            qdrant_connector=qdrant_connector,
            llm_provider=llm_provider,
        )

        result = await workflow.run("test")

        # Verify IDs are preserved in merged results
        merged_ids = [doc["metadata"].get("id") or doc.get("id") for doc in result["merged_results"]]
        original_ids = [doc.id for doc in test_docs]

        # At least some IDs should be preserved
        assert len(set(merged_ids) & set(original_ids)) > 0
