"""Tests for the LLM-free eval metrics."""

import pytest

from eval.metrics import context_relevance, keyword_hit_rate, length_score


class TestKeywordHitRate:
    def test_all_hit(self):
        assert (
            keyword_hit_rate(
                "retrieval uses context from documents",
                ["retrieval", "context", "documents"],
            )
            == 1.0
        )

    def test_partial_hit(self):
        rate = keyword_hit_rate("retrieval and context", ["retrieval", "context", "vector"])
        assert rate == 2 / 3

    def test_case_insensitive(self):
        assert keyword_hit_rate("Retrieval Context", ["retrieval", "context"]) == 1.0

    def test_no_keywords(self):
        assert keyword_hit_rate("anything", []) == 0.0

    def test_empty_answer(self):
        assert keyword_hit_rate("", ["x"]) == 0.0


class TestContextRelevance:
    def test_relevant_sources(self):
        rate = context_relevance(
            "what is vector search",
            ["vector search engine", "vector embedding store", "unrelated text"],
        )
        assert rate == pytest.approx(2 / 3)

    def test_no_relevant_sources(self):
        assert context_relevance("quantum computing", ["a", "b"]) == 0.0

    def test_empty_sources(self):
        assert context_relevance("anything", []) == 0.0

    def test_stopwords_ignored(self):
        # 'what' and 'is' are stopwords; only 'qdrant' is content.
        rate = context_relevance("what is qdrant", ["qdrant vector db", "no match here"])
        assert rate == 0.5


class TestLengthScore:
    def test_long_enough(self):
        assert length_score("a" * 100) == 1.0

    def test_empty(self):
        assert length_score("") == 0.0

    def test_scaled(self):
        assert 0.0 < length_score("short") < 1.0
