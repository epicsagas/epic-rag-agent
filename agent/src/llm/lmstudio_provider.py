"""LMStudio LLM provider."""

import logging
from typing import Any, Dict

from langchain_community.chat_models import ChatOpenAI
from langchain_core.language_models.chat_models import BaseChatModel

from .base import BaseLLMProvider

logger = logging.getLogger(__name__)


class LMStudioProvider(BaseLLMProvider):
    """LMStudio LLM provider implementation.

    LMStudio provides an OpenAI-compatible API, so we use ChatOpenAI
    with a custom base_url.
    """

    def __init__(
        self,
        model: str = "local-model",
        base_url: str = "http://localhost:1234/v1",
        temperature: float = 0.7,
        **kwargs: Any,
    ) -> None:
        """Initialize LMStudio provider.

        Args:
            model: Model name/identifier in LMStudio
            base_url: LMStudio server URL (default: http://localhost:1234/v1)
            temperature: Sampling temperature
            **kwargs: Additional parameters for ChatOpenAI
        """
        super().__init__(model=model, temperature=temperature, **kwargs)
        self.base_url = base_url
        logger.info(f"Initializing LMStudio provider with model: {model} at {base_url}")

    def _create_client(self) -> BaseChatModel:
        """Create ChatOpenAI instance configured for LMStudio.

        Returns:
            ChatOpenAI instance pointing to LMStudio
        """
        return ChatOpenAI(
            model=self.model,
            temperature=self.temperature,
            openai_api_base=self.base_url,
            openai_api_key="not-needed",  # LMStudio doesn't require API key
            **self.kwargs,
        )

    @property
    def provider_name(self) -> str:
        """Get provider name.

        Returns:
            "lmstudio"
        """
        return "lmstudio"

    def get_model_info(self) -> Dict[str, Any]:
        """Get LMStudio model information.

        Returns:
            Dictionary with model details
        """
        return {
            "provider": self.provider_name,
            "model": self.model,
            "temperature": self.temperature,
            "base_url": self.base_url,
            "supports_streaming": True,
            "supports_functions": False,  # Depends on model
        }

