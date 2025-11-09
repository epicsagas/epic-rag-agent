"""Tests for Claude LLM provider."""

import os
from unittest.mock import Mock, patch

import pytest
from langchain_core.messages import AIMessage

from src.llm.claude_provider import ClaudeProvider


class TestClaudeProvider:
    """Test suite for ClaudeProvider."""

    def test_initialization(self):
        """Test provider initialization with default values."""
        provider = ClaudeProvider(
            api_key="test-key",
        )

        assert provider.api_key == "test-key"
        assert provider.model == "claude-3-5-sonnet-20241022"
        assert provider.temperature == 0.7
        assert provider.max_tokens == 4096

    def test_initialization_custom_values(self):
        """Test provider initialization with custom values."""
        provider = ClaudeProvider(
            api_key="test-key",
            model="claude-3-opus-20240229",
            temperature=0.5,
            max_tokens=8192,
        )

        assert provider.model == "claude-3-opus-20240229"
        assert provider.temperature == 0.5
        assert provider.max_tokens == 8192

    def test_provider_name(self):
        """Test provider name property."""
        provider = ClaudeProvider(api_key="test-key")
        assert provider.provider_name == "claude"

    @patch("src.llm.claude_provider.ChatAnthropic")
    def test_create_client(self, mock_chat_anthropic):
        """Test client creation."""
        provider = ClaudeProvider(
            api_key="test-key",
            model="claude-3-5-sonnet-20241022",
            temperature=0.7,
        )

        # Trigger client creation
        _ = provider.client

        # Verify ChatAnthropic was called with correct parameters
        mock_chat_anthropic.assert_called_once()
        call_kwargs = mock_chat_anthropic.call_args.kwargs
        assert call_kwargs["anthropic_api_key"] == "test-key"
        assert call_kwargs["model"] == "claude-3-5-sonnet-20241022"
        assert call_kwargs["temperature"] == 0.7
        assert call_kwargs["max_tokens"] == 4096

    def test_get_model_info_sonnet(self):
        """Test model info for Claude 3.5 Sonnet."""
        provider = ClaudeProvider(
            api_key="test-key",
            model="claude-3-5-sonnet-20241022",
        )

        info = provider.get_model_info()

        assert info["provider"] == "claude"
        assert info["model"] == "claude-3-5-sonnet-20241022"
        assert info["temperature"] == 0.7
        assert info["max_tokens"] == 4096

        caps = info["capabilities"]
        assert caps["context_window"] == 200000
        assert caps["output_tokens"] == 8192
        assert caps["vision"] is True
        assert caps["function_calling"] is True
        assert caps["streaming"] is True
        assert "Most intelligent Claude model" in caps["description"]

    def test_get_model_info_opus(self):
        """Test model info for Claude 3 Opus."""
        provider = ClaudeProvider(
            api_key="test-key",
            model="claude-3-opus-20240229",
        )

        info = provider.get_model_info()
        caps = info["capabilities"]

        assert caps["context_window"] == 200000
        assert caps["output_tokens"] == 4096
        assert caps["vision"] is True
        assert "Most capable Claude 3 model" in caps["description"]

    def test_get_model_info_haiku(self):
        """Test model info for Claude 3 Haiku."""
        provider = ClaudeProvider(
            api_key="test-key",
            model="claude-3-haiku-20240307",
        )

        info = provider.get_model_info()
        caps = info["capabilities"]

        assert caps["context_window"] == 200000
        assert caps["output_tokens"] == 4096
        assert "Fastest, most compact" in caps["description"]

    def test_get_model_info_unknown(self):
        """Test model info for unknown model."""
        provider = ClaudeProvider(
            api_key="test-key",
            model="unknown-model",
        )

        info = provider.get_model_info()
        caps = info["capabilities"]

        # Should return default capabilities
        assert caps["context_window"] == 200000
        assert caps["output_tokens"] == 4096
        assert caps["vision"] is False
        assert caps["function_calling"] is False

    @patch("src.llm.claude_provider.ChatAnthropic")
    def test_invoke(self, mock_chat_anthropic):
        """Test invoke method through client."""
        # Setup mock
        mock_client = Mock()
        mock_response = AIMessage(content="Test response")
        mock_client.invoke.return_value = mock_response
        mock_chat_anthropic.return_value = mock_client

        provider = ClaudeProvider(api_key="test-key")
        response = provider.client.invoke("Test query")

        assert response.content == "Test response"
        mock_client.invoke.assert_called_once_with("Test query")

    def test_repr(self):
        """Test string representation."""
        provider = ClaudeProvider(
            api_key="test-key",
            model="claude-3-5-sonnet-20241022",
            temperature=0.8,
        )

        repr_str = repr(provider)
        assert "ClaudeProvider" in repr_str
        assert "claude-3-5-sonnet-20241022" in repr_str
        assert "0.8" in repr_str

    def test_missing_langchain_anthropic(self):
        """Test error when langchain-anthropic is not installed."""
        with patch("src.llm.claude_provider.ChatAnthropic") as mock:
            mock.side_effect = ImportError("No module named 'langchain_anthropic'")

            provider = ClaudeProvider(api_key="test-key")

            with pytest.raises(ImportError) as exc_info:
                _ = provider.client

            assert "langchain-anthropic" in str(exc_info.value)
            assert "pip install langchain-anthropic" in str(exc_info.value)


@pytest.mark.integration
@pytest.mark.skipif(
    not os.getenv("CLAUDE_API_KEY"),
    reason="CLAUDE_API_KEY not set"
)
class TestClaudeProviderIntegration:
    """Integration tests for ClaudeProvider (requires API key)."""

    def test_real_api_call(self):
        """Test real API call to Claude."""
        provider = ClaudeProvider(
            api_key=os.getenv("CLAUDE_API_KEY"),
            model="claude-3-haiku-20240307",  # Use fastest model for testing
            temperature=0.7,
        )

        response = provider.client.invoke("Say 'Hello, world!' and nothing else.")

        assert response is not None
        assert "hello" in response.content.lower()

    def test_streaming(self):
        """Test streaming response."""
        provider = ClaudeProvider(
            api_key=os.getenv("CLAUDE_API_KEY"),
            model="claude-3-haiku-20240307",
        )

        chunks = list(provider.client.stream("Count from 1 to 3."))

        assert len(chunks) > 0
        full_response = "".join(chunk.content for chunk in chunks)
        assert len(full_response) > 0
