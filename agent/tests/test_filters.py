"""
Unit tests for Advanced Filters module (Phase 7.5)
"""

from datetime import datetime, timedelta

import pytest

from src.search.filters import (
    FilterOperator,
    SearchFilters,
    apply_filters,
    create_custom_filter,
    filter_by_date_range,
    filter_by_score,
    filter_by_type,
    filter_recent,
)


class TestSearchFilters:
    """Test suite for SearchFilters"""

    @pytest.fixture
    def sample_results(self):
        """Sample search results for testing"""
        now = datetime.now()
        return [
            {
                "content": "Python programming guide for beginners",
                "score": 0.85,
                "metadata": {
                    "document_type": "pdf",
                    "created_at": now - timedelta(days=5),
                    "author": "john_doe",
                    "category": "technical",
                },
            },
            {
                "content": "JavaScript tutorial",
                "score": 0.75,
                "metadata": {
                    "document_type": "md",
                    "created_at": now - timedelta(days=15),
                    "author": "jane_smith",
                    "category": "technical",
                },
            },
            {
                "content": "Deprecated API documentation",
                "score": 0.60,
                "metadata": {
                    "document_type": "txt",
                    "created_at": now - timedelta(days=100),
                    "author": "john_doe",
                    "category": "reference",
                },
            },
            {
                "content": "Short note",
                "score": 0.90,
                "metadata": {
                    "document_type": "md",
                    "created_at": now - timedelta(days=2),
                    "author": "admin",
                    "category": "notes",
                },
            },
        ]

    def test_date_range_filter(self, sample_results):
        """Test date range filtering"""
        now = datetime.now()
        filters = SearchFilters(
            date_from=now - timedelta(days=10),
            date_to=now,
        )

        filtered = apply_filters(sample_results, filters)

        # Should only include results from last 10 days
        assert len(filtered) == 2
        for result in filtered:
            created_at = result["metadata"]["created_at"]
            assert created_at >= now - timedelta(days=10)

    def test_document_type_filter_include(self, sample_results):
        """Test document type inclusion filter"""
        filters = SearchFilters(document_types=["pdf", "md"])

        filtered = apply_filters(sample_results, filters)

        # Should only include pdf and md files
        assert len(filtered) == 3
        for result in filtered:
            assert result["metadata"]["document_type"] in ["pdf", "md"]

    def test_document_type_filter_exclude(self, sample_results):
        """Test document type exclusion filter"""
        filters = SearchFilters(exclude_types=["txt"])

        filtered = apply_filters(sample_results, filters)

        # Should exclude txt files
        for result in filtered:
            assert result["metadata"]["document_type"] != "txt"

    def test_metadata_filter(self, sample_results):
        """Test metadata-based filtering"""
        filters = SearchFilters(
            metadata_filters={
                "author": "john_doe",
                "category": "technical",
            }
        )

        filtered = apply_filters(sample_results, filters)

        # Should only match results with both author and category
        assert len(filtered) == 1
        assert filtered[0]["metadata"]["author"] == "john_doe"
        assert filtered[0]["metadata"]["category"] == "technical"

    def test_must_contain_filter(self, sample_results):
        """Test must contain content filter"""
        filters = SearchFilters(must_contain=["python", "guide"])

        filtered = apply_filters(sample_results, filters)

        # Should only include results with both "python" and "guide"
        assert len(filtered) == 1
        assert "python" in filtered[0]["content"].lower()
        assert "guide" in filtered[0]["content"].lower()

    def test_must_not_contain_filter(self, sample_results):
        """Test must not contain content filter"""
        filters = SearchFilters(must_not_contain=["deprecated"])

        filtered = apply_filters(sample_results, filters)

        # Should exclude results with "deprecated"
        for result in filtered:
            assert "deprecated" not in result["content"].lower()

    def test_content_length_filter(self, sample_results):
        """Test content length filtering"""
        filters = SearchFilters(
            min_content_length=20,
            max_content_length=100,
        )

        filtered = apply_filters(sample_results, filters)

        for result in filtered:
            content_length = len(result["content"])
            assert 20 <= content_length <= 100

    def test_score_threshold_filter(self, sample_results):
        """Test score threshold filtering"""
        filters = SearchFilters(min_score=0.8)

        filtered = apply_filters(sample_results, filters)

        # Should only include results with score >= 0.8
        assert len(filtered) == 2
        for result in filtered:
            assert result["score"] >= 0.8

    def test_combined_filters(self, sample_results):
        """Test combining multiple filters"""
        now = datetime.now()
        filters = SearchFilters(
            date_from=now - timedelta(days=10),
            document_types=["md"],
            min_score=0.7,
        )

        filtered = apply_filters(sample_results, filters)

        # Should apply all filters
        for result in filtered:
            assert result["metadata"]["document_type"] == "md"
            assert result["score"] >= 0.7
            assert result["metadata"]["created_at"] >= now - timedelta(days=10)

    def test_empty_results(self):
        """Test filtering with empty results"""
        filters = SearchFilters(min_score=0.5)
        filtered = apply_filters([], filters)

        assert filtered == []

    def test_no_filters(self, sample_results):
        """Test with no filters applied"""
        filters = SearchFilters()
        filtered = apply_filters(sample_results, filters)

        assert len(filtered) == len(sample_results)

    def test_filters_to_dict(self):
        """Test converting filters to dictionary"""
        now = datetime.now()
        filters = SearchFilters(
            date_from=now,
            document_types=["pdf"],
            min_score=0.8,
        )

        filter_dict = filters.to_dict()

        assert "date_from" in filter_dict
        assert "document_types" in filter_dict
        assert "min_score" in filter_dict
        assert filter_dict["min_score"] == 0.8


class TestCustomFilter:
    """Test custom filter creation"""

    def test_create_custom_filter(self):
        """Test creating a custom filter function"""
        high_confidence = create_custom_filter(
            lambda r: r.get("metadata", {}).get("confidence", 0) > 0.8,
            "High confidence results",
        )

        results = [
            {"content": "test1", "metadata": {"confidence": 0.9}},
            {"content": "test2", "metadata": {"confidence": 0.7}},
            {"content": "test3", "metadata": {"confidence": 0.85}},
        ]

        filtered = high_confidence(results)

        assert len(filtered) == 2
        for result in filtered:
            assert result["metadata"]["confidence"] > 0.8


class TestFilterShortcuts:
    """Test filter shortcut functions"""

    def test_filter_by_type(self):
        """Test filter_by_type shortcut"""
        filters = filter_by_type(["pdf", "md"])

        assert filters.document_types == ["pdf", "md"]

    def test_filter_by_date_range(self):
        """Test filter_by_date_range shortcut"""
        start = datetime(2025, 1, 1)
        end = datetime(2025, 12, 31)

        filters = filter_by_date_range(start=start, end=end)

        assert filters.date_from == start
        assert filters.date_to == end

    def test_filter_recent(self):
        """Test filter_recent shortcut"""
        filters = filter_recent(days=7)

        assert filters.date_from is not None
        # Should be approximately 7 days ago
        diff = datetime.now() - filters.date_from
        assert 6.9 <= diff.days <= 7.1

    def test_filter_by_score(self):
        """Test filter_by_score shortcut"""
        filters = filter_by_score(min_score=0.75)

        assert filters.min_score == 0.75


class TestFilterOperator:
    """Test FilterOperator enum"""

    def test_filter_operators_defined(self):
        """Test that filter operators are properly defined"""
        assert FilterOperator.EQUALS.value == "eq"
        assert FilterOperator.NOT_EQUALS.value == "ne"
        assert FilterOperator.GREATER_THAN.value == "gt"
        assert FilterOperator.LESS_THAN.value == "lt"
        assert FilterOperator.IN.value == "in"
        assert FilterOperator.CONTAINS.value == "contains"


class TestDateFiltering:
    """Test date filtering edge cases"""

    def test_date_string_parsing(self):
        """Test that ISO date strings are parsed correctly"""
        from datetime import timezone

        results = [
            {
                "content": "test",
                "metadata": {
                    "created_at": "2025-01-01T10:00:00Z",
                },
            }
        ]

        filters = SearchFilters(
            date_from=datetime(2025, 1, 1, tzinfo=timezone.utc),
            date_to=datetime(2025, 12, 31, tzinfo=timezone.utc),
        )

        filtered = apply_filters(results, filters)
        assert len(filtered) == 1

    def test_date_filter_missing_field(self):
        """Test date filtering with missing date field"""
        results = [
            {
                "content": "test",
                "metadata": {},  # No created_at
            }
        ]

        filters = SearchFilters(date_from=datetime.now())
        filtered = apply_filters(results, filters)

        # Should exclude results without date field
        assert len(filtered) == 0


class TestDocumentTypeInference:
    """Test document type inference from filename"""

    def test_infer_type_from_filename(self):
        """Test that document type is inferred from filename if not present"""
        results = [
            {
                "content": "test",
                "metadata": {
                    "filename": "document.pdf",
                    # No document_type field
                },
            }
        ]

        filters = SearchFilters(document_types=["pdf"])
        filtered = apply_filters(results, filters)

        # Should infer type from filename
        assert len(filtered) == 1


if __name__ == "__main__":
    pytest.main([__file__, "-v"])
