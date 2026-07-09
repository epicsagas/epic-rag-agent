"""LLM provider factory."""

import logging
from enum import Enum
from typing import Any, Dict, Optional

from .base import BaseLLMProvider
from .claude_provider import ClaudeProvider
from .gemini_provider import GeminiProvider
from .lmstudio_provider import LMStudioProvider
from .ollama_provider import OllamaProvider
from .openai_provider import OpenAIProvider

logger = logging.getLogger(__name__)


class LLMProvider(str, Enum):
    """Available LLM providers."""

    OPENAI = "openai"
    CLAUDE = "claude"
    GEMINI = "gemini"
    OLLAMA = "ollama"
    LMSTUDIO = "lmstudio"


class LLMFactory:
    """Factory for creating LLM provider instances."""

    @staticmethod
    def create(
        provider: str,
        model: Optional[str] = None,
        temperature: float = 0.7,
        **kwargs: Any,
    ) -> BaseLLMProvider:
        """Create an LLM provider instance.

        Args:
            provider: Provider name (openai, claude, gemini, ollama, lmstudio)
            model: Model name (optional, uses provider defaults)
            temperature: Sampling temperature
            **kwargs: Provider-specific parameters

        Returns:
            Configured LLM provider instance

        Raises:
            ValueError: If provider is not supported

        Examples:
            >>> factory = LLMFactory()
            >>> # OpenAI
            >>> openai = factory.create("openai", api_key="sk-...", model="gpt-4")
            >>> # Claude
            >>> claude = factory.create(
            ...     "claude", api_key="sk-ant-...", model="claude-3-5-sonnet-20241022"
            ... )
            >>> # Gemini
            >>> gemini = factory.create("gemini", api_key="...", model="gemini-pro")
            >>> # Ollama
            >>> ollama = factory.create("ollama", model="llama2", base_url="http://localhost:11434")
            >>> # LMStudio
            >>> lmstudio = factory.create("lmstudio", model="local-model")
        """
        provider = provider.lower()

        if provider == LLMProvider.OPENAI:
            return LLMFactory._create_openai(model, temperature, **kwargs)
        elif provider == LLMProvider.CLAUDE:
            return LLMFactory._create_claude(model, temperature, **kwargs)
        elif provider == LLMProvider.GEMINI:
            return LLMFactory._create_gemini(model, temperature, **kwargs)
        elif provider == LLMProvider.OLLAMA:
            return LLMFactory._create_ollama(model, temperature, **kwargs)
        elif provider == LLMProvider.LMSTUDIO:
            return LLMFactory._create_lmstudio(model, temperature, **kwargs)
        else:
            raise ValueError(
                f"Unsupported LLM provider: {provider}. "
                f"Supported providers: {[p.value for p in LLMProvider]}"
            )

    @staticmethod
    def _create_openai(
        model: Optional[str],
        temperature: float,
        **kwargs: Any,
    ) -> OpenAIProvider:
        """Create OpenAI provider.

        Args:
            model: Model name
            temperature: Sampling temperature
            **kwargs: Must include 'api_key'

        Returns:
            OpenAI provider instance

        Raises:
            ValueError: If api_key is not provided
        """
        api_key = kwargs.pop("api_key", None)
        if not api_key:
            raise ValueError("OpenAI provider requires 'api_key' parameter")

        model = model or "gpt-4-turbo-preview"
        logger.info(f"Creating OpenAI provider with model: {model}")

        return OpenAIProvider(
            api_key=api_key,
            model=model,
            temperature=temperature,
            **kwargs,
        )

    @staticmethod
    def _create_claude(
        model: Optional[str],
        temperature: float,
        **kwargs: Any,
    ) -> ClaudeProvider:
        """Create Claude provider.

        Args:
            model: Model name
            temperature: Sampling temperature
            **kwargs: Must include 'api_key'

        Returns:
            Claude provider instance

        Raises:
            ValueError: If api_key is not provided
        """
        api_key = kwargs.pop("api_key", None)
        if not api_key:
            raise ValueError("Claude provider requires 'api_key' parameter")

        model = model or "claude-3-5-sonnet-20241022"
        logger.info(f"Creating Claude provider with model: {model}")

        return ClaudeProvider(
            api_key=api_key,
            model=model,
            temperature=temperature,
            **kwargs,
        )

    @staticmethod
    def _create_gemini(
        model: Optional[str],
        temperature: float,
        **kwargs: Any,
    ) -> GeminiProvider:
        """Create Gemini provider.

        Args:
            model: Model name
            temperature: Sampling temperature
            **kwargs: Must include 'api_key'

        Returns:
            Gemini provider instance

        Raises:
            ValueError: If api_key is not provided
        """
        api_key = kwargs.pop("api_key", None)
        if not api_key:
            raise ValueError("Gemini provider requires 'api_key' parameter")

        model = model or "gemini-pro"
        logger.info(f"Creating Gemini provider with model: {model}")

        return GeminiProvider(
            api_key=api_key,
            model=model,
            temperature=temperature,
            **kwargs,
        )

    @staticmethod
    def _create_ollama(
        model: Optional[str],
        temperature: float,
        **kwargs: Any,
    ) -> OllamaProvider:
        """Create Ollama provider.

        Args:
            model: Model name
            temperature: Sampling temperature
            **kwargs: May include 'base_url'

        Returns:
            Ollama provider instance
        """
        model = model or "llama2"
        base_url = kwargs.pop("base_url", "http://localhost:11434")
        logger.info(f"Creating Ollama provider with model: {model} at {base_url}")

        return OllamaProvider(
            model=model,
            base_url=base_url,
            temperature=temperature,
            **kwargs,
        )

    @staticmethod
    def _create_lmstudio(
        model: Optional[str],
        temperature: float,
        **kwargs: Any,
    ) -> LMStudioProvider:
        """Create LMStudio provider.

        Args:
            model: Model name
            temperature: Sampling temperature
            **kwargs: May include 'base_url'

        Returns:
            LMStudio provider instance
        """
        model = model or "local-model"
        base_url = kwargs.pop("base_url", "http://localhost:1234/v1")
        logger.info(f"Creating LMStudio provider with model: {model} at {base_url}")

        return LMStudioProvider(
            model=model,
            base_url=base_url,
            temperature=temperature,
            **kwargs,
        )

    @staticmethod
    def list_providers() -> Dict[str, Dict[str, Any]]:
        """List all available providers with their information.

        Returns:
            Dictionary of provider information
        """
        return {
            LLMProvider.OPENAI: {
                "name": "OpenAI",
                "models": ["gpt-4-turbo-preview", "gpt-4", "gpt-3.5-turbo"],
                "requires_api_key": True,
                "supports_streaming": True,
                "supports_functions": True,
            },
            LLMProvider.CLAUDE: {
                "name": "Claude (Anthropic)",
                "models": [
                    "claude-3-5-sonnet-20241022",
                    "claude-3-opus-20240229",
                    "claude-3-sonnet-20240229",
                    "claude-3-haiku-20240307",
                ],
                "requires_api_key": True,
                "supports_streaming": True,
                "supports_functions": True,
                "supports_vision": True,
            },
            LLMProvider.GEMINI: {
                "name": "Google Gemini",
                "models": ["gemini-pro", "gemini-pro-vision"],
                "requires_api_key": True,
                "supports_streaming": True,
                "supports_functions": False,
            },
            LLMProvider.OLLAMA: {
                "name": "Ollama",
                "models": ["llama2", "mistral", "codellama", "phi"],
                "requires_api_key": False,
                "supports_streaming": True,
                "supports_functions": False,
                "notes": "Requires Ollama server running locally",
            },
            LLMProvider.LMSTUDIO: {
                "name": "LMStudio",
                "models": ["local-model"],
                "requires_api_key": False,
                "supports_streaming": True,
                "supports_functions": False,
                "notes": "Requires LMStudio server running locally",
            },
        }
