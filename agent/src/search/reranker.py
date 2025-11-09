"""
Phase 7.5: Semantic Re-ranking Module

Re-ranks search results using cross-encoder models for improved relevance.
Provides fine-grained semantic similarity scoring beyond initial retrieval.
"""

import logging
from typing import List, Dict, Any, Optional
from dataclasses import dataclass
import numpy as np

logger = logging.getLogger(__name__)


@dataclass
class RankedResult:
    """A single ranked search result"""
    content: str
    score: float
    original_score: float
    metadata: Dict[str, Any]
    rank: int


@dataclass
class RerankedResults:
    """Collection of re-ranked results"""
    results: List[RankedResult]
    query: str
    model_name: str
    reranking_time_ms: float


class SemanticReranker:
    """
    Re-ranks search results using cross-encoder models.

    Cross-encoders provide more accurate relevance scoring than bi-encoders
    by encoding query and document together, at the cost of slower inference.

    Features:
    - Cross-encoder-based semantic similarity
    - Configurable model selection
    - Batch processing for efficiency
    - Score normalization and calibration
    """

    def __init__(
        self,
        model_name: str = "cross-encoder/ms-marco-MiniLM-L-6-v2",
        batch_size: int = 32,
        normalize_scores: bool = True,
    ):
        """
        Initialize semantic re-ranker.

        Args:
            model_name: HuggingFace cross-encoder model name
            batch_size: Batch size for model inference
            normalize_scores: Whether to normalize scores to [0, 1]
        """
        self.model_name = model_name
        self.batch_size = batch_size
        self.normalize_scores = normalize_scores
        self.model = None

        # Lazy load model
        self._load_model()

    def _load_model(self):
        """Lazy load the cross-encoder model"""
        if self.model is not None:
            return

        try:
            from sentence_transformers import CrossEncoder

            logger.info(f"Loading cross-encoder model: {self.model_name}")
            self.model = CrossEncoder(self.model_name)
            logger.info("Cross-encoder model loaded successfully")
        except ImportError:
            logger.error(
                "sentence-transformers not installed. "
                "Install with: pip install sentence-transformers"
            )
            raise
        except Exception as e:
            logger.error(f"Failed to load cross-encoder model: {e}")
            raise

    def rerank(
        self,
        query: str,
        results: List[Dict[str, Any]],
        top_k: Optional[int] = None,
        content_key: str = "content",
        metadata_keys: Optional[List[str]] = None,
    ) -> RerankedResults:
        """
        Re-rank search results using cross-encoder model.

        Args:
            query: Search query
            results: List of search results (dicts with content and metadata)
            top_k: Number of top results to return (None = all)
            content_key: Key for content field in results
            metadata_keys: Keys to extract from results for metadata

        Returns:
            RerankedResults with scored and ranked results
        """
        import time

        start_time = time.time()

        if not results:
            return RerankedResults(
                results=[],
                query=query,
                model_name=self.model_name,
                reranking_time_ms=0.0,
            )

        # Extract content and metadata
        contents = [result.get(content_key, "") for result in results]
        original_scores = [result.get("score", 0.0) for result in results]

        # Create query-content pairs
        pairs = [[query, content] for content in contents]

        # Predict scores
        scores = self.model.predict(pairs, batch_size=self.batch_size)

        # Normalize scores if requested
        if self.normalize_scores:
            scores = self._normalize_scores(scores)

        # Create ranked results
        ranked_results = []
        for idx, (content, score, original_score, result) in enumerate(
            zip(contents, scores, original_scores, results)
        ):
            metadata = self._extract_metadata(result, metadata_keys)

            ranked_results.append(
                RankedResult(
                    content=content,
                    score=float(score),
                    original_score=float(original_score),
                    metadata=metadata,
                    rank=idx + 1,  # Will be updated after sorting
                )
            )

        # Sort by score (descending)
        ranked_results.sort(key=lambda x: x.score, reverse=True)

        # Update ranks
        for idx, result in enumerate(ranked_results):
            result.rank = idx + 1

        # Limit to top_k if specified
        if top_k is not None:
            ranked_results = ranked_results[:top_k]

        elapsed_ms = (time.time() - start_time) * 1000

        return RerankedResults(
            results=ranked_results,
            query=query,
            model_name=self.model_name,
            reranking_time_ms=elapsed_ms,
        )

    def _normalize_scores(self, scores: np.ndarray) -> np.ndarray:
        """
        Normalize scores to [0, 1] range using min-max normalization.

        Args:
            scores: Raw scores from model

        Returns:
            Normalized scores
        """
        scores = np.array(scores)

        # Handle edge case of all same scores
        if scores.max() == scores.min():
            return np.ones_like(scores) * 0.5

        # Min-max normalization
        normalized = (scores - scores.min()) / (scores.max() - scores.min())

        return normalized

    def _extract_metadata(
        self,
        result: Dict[str, Any],
        metadata_keys: Optional[List[str]] = None,
    ) -> Dict[str, Any]:
        """Extract metadata from result"""
        if metadata_keys is None:
            # Extract all keys except content and score
            return {
                k: v
                for k, v in result.items()
                if k not in ("content", "score")
            }

        return {key: result.get(key) for key in metadata_keys if key in result}

    def rerank_with_fusion(
        self,
        query: str,
        results: List[Dict[str, Any]],
        original_weight: float = 0.3,
        semantic_weight: float = 0.7,
        top_k: Optional[int] = None,
    ) -> RerankedResults:
        """
        Re-rank with score fusion between original and semantic scores.

        Combines original retrieval scores with semantic re-ranking scores
        using weighted fusion for balanced relevance.

        Args:
            query: Search query
            results: List of search results
            original_weight: Weight for original scores (0-1)
            semantic_weight: Weight for semantic scores (0-1)
            top_k: Number of top results to return

        Returns:
            RerankedResults with fused scores
        """
        # Ensure weights sum to 1
        total_weight = original_weight + semantic_weight
        original_weight /= total_weight
        semantic_weight /= total_weight

        # Get semantic reranking
        reranked = self.rerank(query, results, top_k=None)

        # Normalize original scores
        original_scores = np.array(
            [result.original_score for result in reranked.results]
        )

        if original_scores.max() > 0:
            original_scores = original_scores / original_scores.max()

        # Fuse scores
        for idx, result in enumerate(reranked.results):
            semantic_score = result.score
            original_score = original_scores[idx]

            fused_score = (
                original_weight * original_score +
                semantic_weight * semantic_score
            )

            result.score = float(fused_score)

        # Re-sort by fused scores
        reranked.results.sort(key=lambda x: x.score, reverse=True)

        # Update ranks
        for idx, result in enumerate(reranked.results):
            result.rank = idx + 1

        # Limit to top_k
        if top_k is not None:
            reranked.results = reranked.results[:top_k]

        return reranked


# Recommended models for different use cases
RECOMMENDED_MODELS = {
    "fast": "cross-encoder/ms-marco-TinyBERT-L-2-v2",  # Fast, lightweight
    "balanced": "cross-encoder/ms-marco-MiniLM-L-6-v2",  # Default
    "accurate": "cross-encoder/ms-marco-MiniLM-L-12-v2",  # More accurate
    "multilingual": "cross-encoder/mmarco-mMiniLMv2-L12-H384-v1",  # Multilingual
}
