"""Base LLM provider interface."""

from abc import ABC, abstractmethod
from typing import Any, Dict, List, Optional

from langchain_core.language_models.chat_models import BaseChatModel
from langchain_core.messages import BaseMessage


class BaseLLMProvider(ABC):
    """Abstract base class for LLM providers."""

    def __init__(
        self,
        model: str,
        temperature: float = 0.7,
        **kwargs: Any,
    ) -> None:
        """Initialize LLM provider.

        Args:
            model: Model name/identifier
            temperature: Sampling temperature
            **kwargs: Additional provider-specific parameters
        """
        self.model = model
        self.temperature = temperature
        self.kwargs = kwargs
        self._client: Optional[BaseChatModel] = None

    @abstractmethod
    def _create_client(self) -> BaseChatModel:
        """Create and return the LangChain chat model.

        Returns:
            Initialized chat model instance
        """
        pass

    @property
    def client(self) -> BaseChatModel:
        """Get or create the LLM client.

        Returns:
            Chat model instance
        """
        if self._client is None:
            self._client = self._create_client()
        return self._client

    @property
    @abstractmethod
    def provider_name(self) -> str:
        """Get the provider name for metrics.

        Returns:
            Provider name string
        """
        pass

    @abstractmethod
    def get_model_info(self) -> Dict[str, Any]:
        """Get model information.

        Returns:
            Dictionary with model details
        """
        pass

    def __repr__(self) -> str:
        """String representation."""
        return f"{self.__class__.__name__}(model={self.model}, temperature={self.temperature})"

