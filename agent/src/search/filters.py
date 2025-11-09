"""
Phase 7.5: Advanced Filtering Module

Provides advanced filtering capabilities for search results:
- Date range filtering
- Document type filtering
- Metadata-based filtering
- Custom filter expressions
"""

import logging
from typing import List, Dict, Any, Optional, Callable
from dataclasses import dataclass
from datetime import datetime, date
from enum import Enum

logger = logging.getLogger(__name__)


class FilterOperator(Enum):
    """Filter comparison operators"""
    EQUALS = "eq"
    NOT_EQUALS = "ne"
    GREATER_THAN = "gt"
    GREATER_THAN_OR_EQUAL = "gte"
    LESS_THAN = "lt"
    LESS_THAN_OR_EQUAL = "lte"
    IN = "in"
    NOT_IN = "not_in"
    CONTAINS = "contains"
    NOT_CONTAINS = "not_contains"
    STARTS_WITH = "starts_with"
    ENDS_WITH = "ends_with"
    REGEX = "regex"


@dataclass
class SearchFilters:
    """
    Advanced search filters for RAG queries.

    Supports filtering by:
    - Date ranges (created_at, updated_at)
    - Document types (pdf, txt, md, etc.)
    - Custom metadata fields
    - Full-text conditions
    """

    # Date filters
    date_from: Optional[datetime] = None
    date_to: Optional[datetime] = None
    date_field: str = "created_at"  # Field to filter on

    # Document type filters
    document_types: Optional[List[str]] = None  # e.g., ["pdf", "txt"]
    exclude_types: Optional[List[str]] = None

    # Metadata filters (key-value pairs)
    metadata_filters: Optional[Dict[str, Any]] = None

    # Full-text filters
    must_contain: Optional[List[str]] = None  # All terms must be present
    must_not_contain: Optional[List[str]] = None  # None of these terms

    # Size filters
    min_content_length: Optional[int] = None
    max_content_length: Optional[int] = None

    # Score threshold
    min_score: Optional[float] = None

    def to_dict(self) -> Dict[str, Any]:
        """Convert filters to dictionary representation"""
        return {
            "date_from": self.date_from.isoformat() if self.date_from else None,
            "date_to": self.date_to.isoformat() if self.date_to else None,
            "date_field": self.date_field,
            "document_types": self.document_types,
            "exclude_types": self.exclude_types,
            "metadata_filters": self.metadata_filters,
            "must_contain": self.must_contain,
            "must_not_contain": self.must_not_contain,
            "min_content_length": self.min_content_length,
            "max_content_length": self.max_content_length,
            "min_score": self.min_score,
        }


def apply_filters(
    results: List[Dict[str, Any]],
    filters: SearchFilters,
) -> List[Dict[str, Any]]:
    """
    Apply filters to search results.

    Args:
        results: List of search results to filter
        filters: SearchFilters configuration

    Returns:
        Filtered list of results
    """
    if not results:
        return results

    filtered = results

    # Apply date range filter
    if filters.date_from or filters.date_to:
        filtered = _apply_date_filter(
            filtered,
            filters.date_from,
            filters.date_to,
            filters.date_field,
        )

    # Apply document type filters
    if filters.document_types:
        filtered = _apply_document_type_filter(filtered, filters.document_types, include=True)

    if filters.exclude_types:
        filtered = _apply_document_type_filter(filtered, filters.exclude_types, include=False)

    # Apply metadata filters
    if filters.metadata_filters:
        filtered = _apply_metadata_filters(filtered, filters.metadata_filters)

    # Apply content filters
    if filters.must_contain:
        filtered = _apply_content_filter(filtered, filters.must_contain, must_contain=True)

    if filters.must_not_contain:
        filtered = _apply_content_filter(filtered, filters.must_not_contain, must_contain=False)

    # Apply content length filters
    if filters.min_content_length is not None or filters.max_content_length is not None:
        filtered = _apply_length_filter(
            filtered,
            filters.min_content_length,
            filters.max_content_length,
        )

    # Apply score threshold
    if filters.min_score is not None:
        filtered = _apply_score_filter(filtered, filters.min_score)

    logger.info(
        f"Filtered {len(results)} results down to {len(filtered)} "
        f"({len(filtered) / len(results) * 100:.1f}%)"
    )

    return filtered


def _apply_date_filter(
    results: List[Dict[str, Any]],
    date_from: Optional[datetime],
    date_to: Optional[datetime],
    date_field: str,
) -> List[Dict[str, Any]]:
    """Filter results by date range"""
    filtered = []

    for result in results:
        # Extract date field
        date_value = result.get("metadata", {}).get(date_field)

        if not date_value:
            continue

        # Parse date if string
        if isinstance(date_value, str):
            try:
                date_value = datetime.fromisoformat(date_value.replace('Z', '+00:00'))
            except ValueError:
                logger.debug(f"Failed to parse date: {date_value}")
                continue

        # Check date range
        if date_from and date_value < date_from:
            continue

        if date_to and date_value > date_to:
            continue

        filtered.append(result)

    return filtered


def _apply_document_type_filter(
    results: List[Dict[str, Any]],
    types: List[str],
    include: bool = True,
) -> List[Dict[str, Any]]:
    """Filter results by document type"""
    filtered = []

    for result in results:
        doc_type = result.get("metadata", {}).get("document_type")

        if not doc_type:
            # Try to infer from filename
            filename = result.get("metadata", {}).get("filename", "")
            if filename:
                doc_type = filename.rsplit(".", 1)[-1] if "." in filename else None

        if not doc_type:
            continue

        # Normalize type
        doc_type = doc_type.lower()

        # Check if type matches filter
        matches = doc_type in [t.lower() for t in types]

        if (include and matches) or (not include and not matches):
            filtered.append(result)

    return filtered


def _apply_metadata_filters(
    results: List[Dict[str, Any]],
    metadata_filters: Dict[str, Any],
) -> List[Dict[str, Any]]:
    """Filter results by metadata key-value pairs"""
    filtered = []

    for result in results:
        metadata = result.get("metadata", {})

        # Check if all filter conditions match
        matches = True
        for key, expected_value in metadata_filters.items():
            actual_value = metadata.get(key)

            if actual_value != expected_value:
                matches = False
                break

        if matches:
            filtered.append(result)

    return filtered


def _apply_content_filter(
    results: List[Dict[str, Any]],
    terms: List[str],
    must_contain: bool = True,
) -> List[Dict[str, Any]]:
    """Filter results by content terms"""
    filtered = []

    for result in results:
        content = result.get("content", "").lower()

        if must_contain:
            # All terms must be present
            if all(term.lower() in content for term in terms):
                filtered.append(result)
        else:
            # None of the terms should be present
            if not any(term.lower() in content for term in terms):
                filtered.append(result)

    return filtered


def _apply_length_filter(
    results: List[Dict[str, Any]],
    min_length: Optional[int],
    max_length: Optional[int],
) -> List[Dict[str, Any]]:
    """Filter results by content length"""
    filtered = []

    for result in results:
        content = result.get("content", "")
        length = len(content)

        if min_length is not None and length < min_length:
            continue

        if max_length is not None and length > max_length:
            continue

        filtered.append(result)

    return filtered


def _apply_score_filter(
    results: List[Dict[str, Any]],
    min_score: float,
) -> List[Dict[str, Any]]:
    """Filter results by minimum score threshold"""
    return [
        result
        for result in results
        if result.get("score", 0.0) >= min_score
    ]


def create_custom_filter(
    condition: Callable[[Dict[str, Any]], bool],
    description: str = "Custom filter",
) -> Callable:
    """
    Create a custom filter function.

    Args:
        condition: Function that takes a result dict and returns bool
        description: Description of the filter

    Returns:
        Filter function that can be applied to results

    Example:
        # Filter for results with high confidence
        high_confidence = create_custom_filter(
            lambda r: r.get("metadata", {}).get("confidence", 0) > 0.8,
            "High confidence results"
        )

        filtered = high_confidence(results)
    """

    def filter_func(results: List[Dict[str, Any]]) -> List[Dict[str, Any]]:
        filtered = [result for result in results if condition(result)]
        logger.info(
            f"{description}: {len(results)} → {len(filtered)} results "
            f"({len(filtered) / len(results) * 100:.1f}%)"
        )
        return filtered

    return filter_func


# Predefined filter shortcuts
def filter_by_type(doc_types: List[str]) -> SearchFilters:
    """Create filter for specific document types"""
    return SearchFilters(document_types=doc_types)


def filter_by_date_range(
    start: Optional[datetime] = None,
    end: Optional[datetime] = None,
) -> SearchFilters:
    """Create filter for date range"""
    return SearchFilters(date_from=start, date_to=end)


def filter_recent(days: int = 7) -> SearchFilters:
    """Create filter for recent documents"""
    from datetime import timedelta

    date_from = datetime.now() - timedelta(days=days)
    return SearchFilters(date_from=date_from)


def filter_by_score(min_score: float) -> SearchFilters:
    """Create filter for minimum score threshold"""
    return SearchFilters(min_score=min_score)
