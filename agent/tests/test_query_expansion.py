"""
Unit tests for Query Expansion module (Phase 7.5)
"""

import pytest

from src.search.query_expansion import DEFAULT_RAG_EXPANSIONS, ExpandedQuery, QueryExpander


class TestQueryExpander:
    """Test suite for QueryExpander"""

    def test_basic_expansion(self):
        """Test basic query expansion"""
        expander = QueryExpander(max_synonyms_per_term=2, enable_wordnet=True)
        result = expander.expand("search", strategy="balanced")

        assert isinstance(result, ExpandedQuery)
        assert result.original == "search"
        assert "search" in result.final_query
        # May or may not have synonyms depending on WordNet availability
        assert isinstance(result.expanded_terms, list)

    def test_stop_word_filtering(self):
        """Test that stop words are filtered out"""
        expander = QueryExpander(enable_wordnet=True)
        result = expander.expand("the database is running", strategy="balanced")

        # "the" and "is" should be filtered
        assert "the" not in result.synonyms
        assert "is" not in result.synonyms

    def test_custom_expansions(self):
        """Test custom domain-specific expansions"""
        custom_expansions = {
            "auth": ["authentication", "login", "oauth"],
            "db": ["database", "storage"],
        }
        expander = QueryExpander(custom_expansions=custom_expansions, enable_wordnet=False)
        result = expander.expand("auth error", strategy="balanced")

        # Should include custom expansions
        assert "authentication" in result.expanded_terms or "authentication" in result.final_query
        assert "login" in result.expanded_terms or "login" in result.final_query

    def test_expansion_strategies(self):
        """Test different expansion strategies"""
        expander = QueryExpander(max_synonyms_per_term=6, enable_wordnet=True)

        conservative = expander.expand("search", strategy="conservative")
        balanced = expander.expand("search", strategy="balanced")
        aggressive = expander.expand("search", strategy="aggressive")

        # Conservative should have fewer expansions than aggressive
        assert len(conservative.expanded_terms) <= len(balanced.expanded_terms)
        assert len(balanced.expanded_terms) <= len(aggressive.expanded_terms)

    def test_expand_with_custom_rules(self):
        """Test expansion with temporary domain terms"""
        expander = QueryExpander(enable_wordnet=False)

        domain_terms = {
            "bug": ["error", "issue", "defect"],
        }

        result = expander.expand_with_custom_rules("bug report", domain_terms=domain_terms)

        # Should include domain-specific terms
        assert any(term in result.final_query for term in ["error", "issue", "defect"])

    def test_default_rag_expansions(self):
        """Test that default RAG expansions are defined"""
        assert "document" in DEFAULT_RAG_EXPANSIONS
        assert "search" in DEFAULT_RAG_EXPANSIONS
        assert "error" in DEFAULT_RAG_EXPANSIONS
        assert isinstance(DEFAULT_RAG_EXPANSIONS["document"], list)

    def test_empty_query(self):
        """Test handling of empty query"""
        expander = QueryExpander()
        result = expander.expand("", strategy="balanced")

        assert result.original == ""
        assert result.final_query == ""
        assert len(result.expanded_terms) == 0

    def test_single_term_query(self):
        """Test single term expansion"""
        expander = QueryExpander(enable_wordnet=True)
        result = expander.expand("error", strategy="balanced")

        assert result.original == "error"
        assert "error" in result.final_query

    def test_synonym_uniqueness(self):
        """Test that synonyms don't duplicate the original term"""
        expander = QueryExpander(enable_wordnet=True)
        result = expander.expand("search", strategy="balanced")

        # Synonyms should not include the original term
        for term, synonyms in result.synonyms.items():
            assert term.lower() not in [s.lower() for s in synonyms]

    def test_wordnet_disabled(self):
        """Test expansion with WordNet disabled"""
        custom_expansions = {"test": ["testing", "verify"]}
        expander = QueryExpander(enable_wordnet=False, custom_expansions=custom_expansions)
        result = expander.expand("test case", strategy="balanced")

        # Should only use custom expansions
        assert "testing" in result.final_query or "verify" in result.final_query


class TestExpandedQuery:
    """Test ExpandedQuery dataclass"""

    def test_expanded_query_structure(self):
        """Test ExpandedQuery has expected structure"""
        query = ExpandedQuery(
            original="test query",
            expanded_terms=["testing", "verification"],
            synonyms={"test": ["testing", "verification"]},
            final_query="test query testing verification",
        )

        assert query.original == "test query"
        assert len(query.expanded_terms) == 2
        assert "test" in query.synonyms
        assert query.final_query.startswith("test query")


if __name__ == "__main__":
    pytest.main([__file__, "-v"])
