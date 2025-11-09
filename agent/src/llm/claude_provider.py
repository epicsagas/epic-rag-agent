"""Claude (Anthropic) LLM provider."""

import logging
from typing import Any, Dict

from langchain_anthropic import ChatAnthropic
from langchain_core.language_models.chat_models import BaseChatModel

from .base import BaseLLMProvider

logger = logging.getLogger(__name__)


class ClaudeProvider(BaseLLMProvider):
    """Claude (Anthropic) LLM provider implementation."""

    def __init__(
        self,
        api_key: str,
        model: str = "claude-3-5-sonnet-20241022",
        temperature: float = 0.7,
        max_tokens: int = 4096,
        **kwargs: Any,
    ) -> None:
        """Initialize Claude provider.

        Args:
            api_key: Anthropic API key
            model: Model name (claude-3-5-sonnet, claude-3-opus, claude-3-haiku, etc.)
            temperature: Sampling temperature (0.0-1.0)
            max_tokens: Maximum tokens to generate
            **kwargs: Additional parameters

        Supported Models:
            - claude-3-5-sonnet-20241022 (Latest, recommended)
            - claude-3-opus-20240229 (Most capable)
            - claude-3-sonnet-20240229 (Balanced)
            - claude-3-haiku-20240307 (Fastest, cheapest)

        Examples:
            >>> provider = ClaudeProvider(
            ...     api_key="sk-ant-...",
            ...     model="claude-3-5-sonnet-20241022",
            ...     temperature=0.7
            ... )
            >>> client = provider.client
            >>> response = client.invoke("What is RAG?")
        """
        super().__init__(model=model, temperature=temperature, **kwargs)
        self.api_key = api_key
        self.max_tokens = max_tokens

        logger.info(f"Initialized Claude provider with model: {model}")

    def _create_client(self) -> BaseChatModel:
        """Create and return the LangChain ChatAnthropic instance.

        Returns:
            Initialized ChatAnthropic instance

        Raises:
            ImportError: If langchain-anthropic is not installed
        """
        try:
            client = ChatAnthropic(
                anthropic_api_key=self.api_key,
                model=self.model,
                temperature=self.temperature,
                max_tokens=self.max_tokens,
                **self.kwargs,
            )
            logger.debug(f"Created ChatAnthropic client for model: {self.model}")
            return client
        except ImportError as e:
            logger.error("langchain-anthropic package not installed")
            raise ImportError(
                "Claude provider requires 'langchain-anthropic'. "
                "Install with: pip install langchain-anthropic"
            ) from e

    @property
    def provider_name(self) -> str:
        """Get the provider name for metrics.

        Returns:
            Provider name string
        """
        return "claude"

    def get_model_info(self) -> Dict[str, Any]:
        """Get model information.

        Returns:
            Dictionary with model details including:
                - provider: Provider name
                - model: Model identifier
                - temperature: Sampling temperature
                - max_tokens: Maximum tokens
                - capabilities: Model capabilities
        """
        # Model capabilities mapping
        capabilities = {
            "claude-3-5-sonnet-20241022": {
                "context_window": 200000,
                "output_tokens": 8192,
                "vision": True,
                "function_calling": True,
                "streaming": True,
                "description": "Most intelligent Claude model (Oct 2024)",
            },
            "claude-3-opus-20240229": {
                "context_window": 200000,
                "output_tokens": 4096,
                "vision": True,
                "function_calling": True,
                "streaming": True,
                "description": "Most capable Claude 3 model",
            },
            "claude-3-sonnet-20240229": {
                "context_window": 200000,
                "output_tokens": 4096,
                "vision": True,
                "function_calling": True,
                "streaming": True,
                "description": "Balanced Claude 3 model",
            },
            "claude-3-haiku-20240307": {
                "context_window": 200000,
                "output_tokens": 4096,
                "vision": True,
                "function_calling": True,
                "streaming": True,
                "description": "Fastest, most compact Claude 3 model",
            },
        }

        model_caps = capabilities.get(
            self.model,
            {
                "context_window": 200000,
                "output_tokens": 4096,
                "vision": False,
                "function_calling": False,
                "streaming": True,
                "description": "Claude model",
            },
        )

        return {
            "provider": self.provider_name,
            "model": self.model,
            "temperature": self.temperature,
            "max_tokens": self.max_tokens,
            "capabilities": model_caps,
        }

    def __repr__(self) -> str:
        """String representation."""
        return f"ClaudeProvider(model={self.model}, temperature={self.temperature})"
