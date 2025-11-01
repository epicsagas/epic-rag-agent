"""OpenAI LLM provider."""

import logging
from typing import Any, Dict

from langchain_core.language_models.chat_models import BaseChatModel
from langchain_openai import ChatOpenAI

from .base import BaseLLMProvider

logger = logging.getLogger(__name__)


class OpenAIProvider(BaseLLMProvider):
    """OpenAI LLM provider implementation."""

    def __init__(
        self,
        api_key: str,
        model: str = "gpt-4-turbo-preview",
        temperature: float = 0.7,
        **kwargs: Any,
    ) -> None:
        """Initialize OpenAI provider.

        Args:
            api_key: OpenAI API key
            model: Model name (default: gpt-4-turbo-preview)
            temperature: Sampling temperature
            **kwargs: Additional parameters for ChatOpenAI
        """
        super().__init__(model=model, temperature=temperature, **kwargs)
        self.api_key = api_key
        logger.info(f"Initializing OpenAI provider with model: {model}")

    def _create_client(self) -> BaseChatModel:
        """Create ChatOpenAI instance.

        Returns:
            ChatOpenAI instance
        """
        return ChatOpenAI(
            model=self.model,
            temperature=self.temperature,
            openai_api_key=self.api_key,
            **self.kwargs,
        )

    @property
    def provider_name(self) -> str:
        """Get provider name.

        Returns:
            "openai"
        """
        return "openai"

    def get_model_info(self) -> Dict[str, Any]:
        """Get OpenAI model information.

        Returns:
            Dictionary with model details
        """
        return {
            "provider": self.provider_name,
            "model": self.model,
            "temperature": self.temperature,
            "supports_streaming": True,
            "supports_functions": True,
        }

