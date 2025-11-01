"""Ollama LLM provider."""

import logging
from typing import Any, Dict, Optional

from langchain_community.chat_models import ChatOllama
from langchain_core.language_models.chat_models import BaseChatModel

from .base import BaseLLMProvider

logger = logging.getLogger(__name__)


class OllamaProvider(BaseLLMProvider):
    """Ollama LLM provider implementation."""

    def __init__(
        self,
        model: str = "llama2",
        base_url: str = "http://localhost:11434",
        temperature: float = 0.7,
        **kwargs: Any,
    ) -> None:
        """Initialize Ollama provider.

        Args:
            model: Model name (default: llama2)
            base_url: Ollama server URL
            temperature: Sampling temperature
            **kwargs: Additional parameters for ChatOllama
        """
        super().__init__(model=model, temperature=temperature, **kwargs)
        self.base_url = base_url
        logger.info(f"Initializing Ollama provider with model: {model} at {base_url}")

    def _create_client(self) -> BaseChatModel:
        """Create ChatOllama instance.

        Returns:
            ChatOllama instance
        """
        return ChatOllama(
            model=self.model,
            temperature=self.temperature,
            base_url=self.base_url,
            **self.kwargs,
        )

    @property
    def provider_name(self) -> str:
        """Get provider name.

        Returns:
            "ollama"
        """
        return "ollama"

    def get_model_info(self) -> Dict[str, Any]:
        """Get Ollama model information.

        Returns:
            Dictionary with model details
        """
        return {
            "provider": self.provider_name,
            "model": self.model,
            "temperature": self.temperature,
            "base_url": self.base_url,
            "supports_streaming": True,
            "supports_functions": False,
        }

