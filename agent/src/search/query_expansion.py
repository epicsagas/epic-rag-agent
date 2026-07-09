"""
Phase 7.5: Query Expansion Module

Expands user queries with synonyms and related terms to improve retrieval recall.
Uses WordNet for semantic expansion and custom domain-specific expansions.
"""

import logging
from dataclasses import dataclass
from typing import Dict, List, Optional, Set

import nltk
from nltk.corpus import wordnet

logger = logging.getLogger(__name__)


@dataclass
class ExpandedQuery:
    """Result of query expansion"""

    original: str
    expanded_terms: List[str]
    synonyms: Dict[str, List[str]]
    final_query: str


class QueryExpander:
    """
    Expands queries with synonyms and related terms for better retrieval.

    Features:
    - WordNet-based synonym expansion
    - Domain-specific term expansions
    - Configurable expansion strategies
    - Stop word filtering
    """

    def __init__(
        self,
        max_synonyms_per_term: int = 3,
        enable_wordnet: bool = True,
        custom_expansions: Optional[Dict[str, List[str]]] = None,
    ):
        """
        Initialize query expander.

        Args:
            max_synonyms_per_term: Maximum number of synonyms to add per term
            enable_wordnet: Whether to use WordNet for synonym expansion
            custom_expansions: Domain-specific term expansions
        """
        self.max_synonyms_per_term = max_synonyms_per_term
        self.enable_wordnet = enable_wordnet
        self.custom_expansions = custom_expansions or {}

        # Download WordNet if enabled
        if self.enable_wordnet:
            self._ensure_wordnet()

        # Common stop words to exclude from expansion
        self.stop_words = {
            "a",
            "an",
            "and",
            "are",
            "as",
            "at",
            "be",
            "by",
            "for",
            "from",
            "has",
            "he",
            "in",
            "is",
            "it",
            "its",
            "of",
            "on",
            "that",
            "the",
            "to",
            "was",
            "will",
            "with",
        }

    def _ensure_wordnet(self):
        """Download WordNet data if not already present"""
        try:
            wordnet.ensure_loaded()
        except LookupError:
            logger.info("Downloading WordNet data...")
            try:
                nltk.download("wordnet", quiet=True)
                nltk.download("omw-1.4", quiet=True)  # Open Multilingual WordNet
            except Exception as e:
                logger.warning(f"Failed to download WordNet: {e}")
                self.enable_wordnet = False

    def expand(self, query: str, strategy: str = "balanced") -> ExpandedQuery:
        """
        Expand query with synonyms and related terms.

        Args:
            query: Original search query
            strategy: Expansion strategy (conservative, balanced, aggressive)

        Returns:
            ExpandedQuery with original, expanded terms, and final query
        """
        # Tokenize and clean query
        terms = self._tokenize(query)

        # Expand each term
        expanded_terms = []
        synonyms_map = {}

        for term in terms:
            if term.lower() in self.stop_words:
                continue

            # Get synonyms for this term
            term_synonyms = self._get_synonyms(term, strategy)

            if term_synonyms:
                synonyms_map[term] = term_synonyms
                expanded_terms.extend(term_synonyms)

        # Build final expanded query
        all_terms = terms + expanded_terms
        final_query = " ".join(all_terms)

        return ExpandedQuery(
            original=query,
            expanded_terms=expanded_terms,
            synonyms=synonyms_map,
            final_query=final_query,
        )

    def _tokenize(self, query: str) -> List[str]:
        """Tokenize query into terms"""
        # Simple whitespace tokenization
        # Could be enhanced with proper NLP tokenization
        return [term.strip() for term in query.split() if term.strip()]

    def _get_synonyms(self, term: str, strategy: str) -> List[str]:
        """
        Get synonyms for a term using various sources.

        Args:
            term: Term to expand
            strategy: Expansion strategy

        Returns:
            List of synonym terms
        """
        synonyms: Set[str] = set()

        # Check custom expansions first (domain-specific)
        if term.lower() in self.custom_expansions:
            synonyms.update(self.custom_expansions[term.lower()])

        # Use WordNet if enabled
        if self.enable_wordnet:
            wordnet_synonyms = self._get_wordnet_synonyms(term)
            synonyms.update(wordnet_synonyms)

        # Apply strategy-based filtering
        max_synonyms = self._get_max_synonyms_for_strategy(strategy)

        # Convert to list and limit
        synonym_list = list(synonyms)[:max_synonyms]

        return synonym_list

    def _get_wordnet_synonyms(self, term: str) -> List[str]:
        """Get synonyms from WordNet"""
        synonyms = set()

        try:
            # Get synsets for the term
            synsets = wordnet.synsets(term)

            for synset in synsets[:2]:  # Limit to first 2 synsets to avoid noise
                # Get lemmas (word forms)
                for lemma in synset.lemmas()[: self.max_synonyms_per_term]:
                    synonym = lemma.name().replace("_", " ")

                    # Avoid adding the original term
                    if synonym.lower() != term.lower():
                        synonyms.add(synonym)
        except Exception as e:
            logger.debug(f"WordNet lookup failed for '{term}': {e}")

        return list(synonyms)

    def _get_max_synonyms_for_strategy(self, strategy: str) -> int:
        """Get maximum synonyms based on strategy"""
        strategy_limits = {
            "conservative": 1,
            "balanced": self.max_synonyms_per_term,
            "aggressive": self.max_synonyms_per_term * 2,
        }
        return strategy_limits.get(strategy, self.max_synonyms_per_term)

    def expand_with_custom_rules(
        self,
        query: str,
        domain_terms: Optional[Dict[str, List[str]]] = None,
    ) -> ExpandedQuery:
        """
        Expand query with custom domain-specific rules.

        Args:
            query: Original search query
            domain_terms: Additional domain-specific expansions

        Returns:
            ExpandedQuery with domain-aware expansions
        """
        # Temporarily add domain terms
        original_expansions = self.custom_expansions.copy()

        if domain_terms:
            self.custom_expansions.update(domain_terms)

        try:
            result = self.expand(query, strategy="balanced")
        finally:
            # Restore original expansions
            self.custom_expansions = original_expansions

        return result


# Default domain-specific expansions for RAG systems
DEFAULT_RAG_EXPANSIONS = {
    "document": ["file", "text", "content", "article"],
    "search": ["find", "query", "lookup", "retrieve"],
    "question": ["query", "ask", "inquiry"],
    "answer": ["response", "reply", "solution"],
    "code": ["programming", "script", "source"],
    "error": ["bug", "issue", "problem", "exception"],
    "api": ["interface", "endpoint", "service"],
    "database": ["db", "storage", "data store"],
    "user": ["account", "profile", "person"],
    "authentication": ["auth", "login", "credentials"],
}
