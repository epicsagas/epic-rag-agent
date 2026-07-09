"""
Unit tests for Semantic Re-ranking module (Phase 7.5)
"""

import pytest

from src.search.reranker import (
    RECOMMENDED_MODELS,
    RankedResult,
    RerankedResults,
    SemanticReranker,
)


class TestSemanticReranker:
    """Test suite for SemanticReranker"""

    @pytest.fixture
    def sample_results(self):
        """Sample search results for testing"""
        return [
            {
                "content": "How to fix authentication errors in web applications",
                "score": 0.75,
                "metadata": {"source": "doc1.pdf"},
            },
            {
                "content": "Database connection timeout issues",
                "score": 0.65,
                "metadata": {"source": "doc2.md"},
            },
            {
                "content": "Authentication best practices for secure login",
                "score": 0.80,
                "metadata": {"source": "doc3.txt"},
            },
        ]

    @pytest.fixture
    def reranker(self):
        """Create a reranker instance with fast model"""
        return SemanticReranker(
            model_name="cross-encoder/ms-marco-TinyBERT-L-2-v2",
            batch_size=8,
            normalize_scores=True,
        )

    def test_reranker_initialization(self, reranker):
        """Test reranker initializes correctly"""
        assert reranker.model_name == "cross-encoder/ms-marco-TinyBERT-L-2-v2"
        assert reranker.batch_size == 8
        assert reranker.normalize_scores is True
        assert reranker.model is not None

    def test_rerank_basic(self, reranker, sample_results):
        """Test basic re-ranking functionality"""
        query = "authentication error fix"
        reranked = reranker.rerank(query, sample_results, top_k=3)

        assert isinstance(reranked, RerankedResults)
        assert reranked.query == query
        assert len(reranked.results) <= 3
        assert reranked.reranking_time_ms > 0

    def test_rerank_empty_results(self, reranker):
        """Test re-ranking with empty results"""
        reranked = reranker.rerank("test query", [], top_k=10)

        assert len(reranked.results) == 0
        assert reranked.reranking_time_ms == 0.0

    def test_rerank_top_k_limiting(self, reranker, sample_results):
        """Test top_k limiting works correctly"""
        reranked = reranker.rerank("test", sample_results, top_k=2)

        assert len(reranked.results) == 2

    def test_rerank_score_ordering(self, reranker, sample_results):
        """Test that results are ordered by score descending"""
        reranked = reranker.rerank("authentication", sample_results)

        scores = [result.score for result in reranked.results]
        assert scores == sorted(scores, reverse=True)

    def test_rerank_rank_assignment(self, reranker, sample_results):
        """Test that ranks are assigned correctly"""
        reranked = reranker.rerank("test", sample_results)

        for idx, result in enumerate(reranked.results, 1):
            assert result.rank == idx

    def test_rerank_preserves_metadata(self, reranker, sample_results):
        """Test that metadata is preserved"""
        reranked = reranker.rerank("test", sample_results)

        for result in reranked.results:
            assert "metadata" in result.metadata or "source" in result.metadata

    def test_rerank_with_fusion(self, reranker, sample_results):
        """Test score fusion between original and semantic scores"""
        reranked = reranker.rerank_with_fusion(
            query="authentication",
            results=sample_results,
            original_weight=0.3,
            semantic_weight=0.7,
            top_k=3,
        )

        assert len(reranked.results) <= 3
        # Scores should be fused
        for result in reranked.results:
            assert 0.0 <= result.score <= 1.0

    def test_score_normalization(self, reranker):
        """Test score normalization to [0, 1] range"""
        import numpy as np

        scores = np.array([0.5, 1.5, 2.5, 3.5])
        normalized = reranker._normalize_scores(scores)

        assert normalized.min() >= 0.0
        assert normalized.max() <= 1.0
        assert len(normalized) == len(scores)

    def test_score_normalization_identical(self, reranker):
        """Test normalization with identical scores"""
        import numpy as np

        scores = np.array([1.0, 1.0, 1.0])
        normalized = reranker._normalize_scores(scores)

        # Should return 0.5 for all identical scores
        assert all(s == 0.5 for s in normalized)

    def test_metadata_extraction_default(self, reranker):
        """Test default metadata extraction"""
        result = {
            "content": "test",
            "score": 0.8,
            "metadata": {"source": "doc.pdf", "author": "John"},
        }

        metadata = reranker._extract_metadata(result, metadata_keys=None)

        assert "metadata" in metadata
        assert "score" not in metadata  # score should be excluded
        assert "content" not in metadata  # content should be excluded

    def test_metadata_extraction_specific_keys(self, reranker):
        """Test metadata extraction with specific keys"""
        result = {
            "content": "test",
            "score": 0.8,
            "source": "doc.pdf",
            "author": "John",
            "extra": "data",
        }

        metadata = reranker._extract_metadata(result, metadata_keys=["source", "author"])

        assert metadata["source"] == "doc.pdf"
        assert metadata["author"] == "John"
        assert "extra" not in metadata

    def test_recommended_models(self):
        """Test that recommended models are defined"""
        assert "fast" in RECOMMENDED_MODELS
        assert "balanced" in RECOMMENDED_MODELS
        assert "accurate" in RECOMMENDED_MODELS
        assert "multilingual" in RECOMMENDED_MODELS

        # Check they are valid model names
        for model in RECOMMENDED_MODELS.values():
            assert isinstance(model, str)
            assert "/" in model  # Should be in format "org/model"


class TestRankedResult:
    """Test RankedResult dataclass"""

    def test_ranked_result_structure(self):
        """Test RankedResult has expected structure"""
        result = RankedResult(
            content="test content",
            score=0.95,
            original_score=0.75,
            metadata={"source": "doc.pdf"},
            rank=1,
        )

        assert result.content == "test content"
        assert result.score == 0.95
        assert result.original_score == 0.75
        assert result.rank == 1


class TestRerankedResults:
    """Test RerankedResults dataclass"""

    def test_reranked_results_structure(self):
        """Test RerankedResults has expected structure"""
        ranked = RankedResult(
            content="test",
            score=0.9,
            original_score=0.8,
            metadata={},
            rank=1,
        )

        results = RerankedResults(
            results=[ranked],
            query="test query",
            model_name="test-model",
            reranking_time_ms=123.45,
        )

        assert len(results.results) == 1
        assert results.query == "test query"
        assert results.model_name == "test-model"
        assert results.reranking_time_ms == 123.45


if __name__ == "__main__":
    pytest.main([__file__, "-v"])
