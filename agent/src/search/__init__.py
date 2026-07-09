"""
Phase 7.5: Advanced Search Features

This module provides advanced search capabilities including:
- Query expansion with synonyms
- Semantic re-ranking with cross-encoders
- Advanced filtering by metadata, date, and document type
"""

from .filters import SearchFilters, apply_filters
from .query_expansion import QueryExpander
from .reranker import SemanticReranker

__all__ = [
    "QueryExpander",
    "SemanticReranker",
    "SearchFilters",
    "apply_filters",
]
