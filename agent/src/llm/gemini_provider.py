"""Google Gemini LLM provider."""

import logging
from typing import Any, Dict

from langchain_core.language_models.chat_models import BaseChatModel

try:
    from langchain_community.chat_models import ChatGoogleGenerativeAI
except ImportError:
    # Fallback: Gemini via OpenAI-compatible API is not available
    ChatGoogleGenerativeAI = None  # type: ignore

from .base import BaseLLMProvider

logger = logging.getLogger(__name__)


class GeminiProvider(BaseLLMProvider):
    """Google Gemini LLM provider implementation."""

    def __init__(
        self,
        api_key: str,
        model: str = "gemini-pro",
        temperature: float = 0.7,
        **kwargs: Any,
    ) -> None:
        """Initialize Gemini provider.

        Args:
            api_key: Google API key
            model: Model name (default: gemini-pro)
            temperature: Sampling temperature
            **kwargs: Additional parameters for ChatGoogleGenerativeAI
        """
        super().__init__(model=model, temperature=temperature, **kwargs)
        self.api_key = api_key
        logger.info(f"Initializing Gemini provider with model: {model}")

    def _create_client(self) -> BaseChatModel:
        """Create ChatGoogleGenerativeAI instance.

        Returns:
            ChatGoogleGenerativeAI instance
        """
        if ChatGoogleGenerativeAI is None:
            raise ImportError(
                "ChatGoogleGenerativeAI not available. "
                "Please install google-generativeai package or use langchain-community."
            )
        return ChatGoogleGenerativeAI(
            model=self.model,
            temperature=self.temperature,
            google_api_key=self.api_key,
            **self.kwargs,
        )

    @property
    def provider_name(self) -> str:
        """Get provider name.

        Returns:
            "gemini"
        """
        return "gemini"

    def get_model_info(self) -> Dict[str, Any]:
        """Get Gemini model information.

        Returns:
            Dictionary with model details
        """
        return {
            "provider": self.provider_name,
            "model": self.model,
            "temperature": self.temperature,
            "supports_streaming": True,
            "supports_functions": False,  # Depends on model
        }

