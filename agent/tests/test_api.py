"""Tests for FastAPI endpoints."""

import pytest
from fastapi.testclient import TestClient
from unittest.mock import AsyncMock, patch

from src.main import app
from src.models.schemas import Document


@pytest.fixture
def client():
    """Create test client."""
    return TestClient(app)


def test_root_endpoint(client):
    """Test root endpoint returns API information."""
    response = client.get("/")
    assert response.status_code == 200
    data = response.json()
    assert "name" in data
    assert "version" in data
    assert data["name"] == "Epic RAG Agent"


def test_health_endpoint_structure(client):
    """Test health endpoint returns expected structure."""
    # Note: This test demonstrates the expected structure
    # Actual health checks require services to be running
    # For unit tests, we'd need more complex mocking
    pass  # Placeholder - requires integration test environment


def test_ask_endpoint_validation():
    """Test that ask endpoint validates input."""
    client = TestClient(app)

    # Empty query should fail validation
    response = client.post("/ask", json={"query": ""})
    assert response.status_code == 422  # Validation error


def test_ask_endpoint_response_structure():
    """Test ask endpoint response structure."""
    # This would require mocking the entire workflow
    # Demonstrating expected response structure
    expected_keys = ["query", "answer", "sources", "metadata"]
    # Actual test would verify these keys exist in response
