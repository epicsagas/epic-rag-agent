"""Tool runtime abstractions.

A :class:`ToolRuntime` is a registry where tools (calculators, SQL lookups,
API clients, ...) are discovered and invoked through a uniform interface.
This is the foundation for agentic RAG: a runner can list available tools,
let the model decide which to call, and execute them in a controlled way.

The MCP (Model Context Protocol) adapter in :mod:`tools.mcp_adapter` exposes
external MCP servers as :class:`Tool` instances over the same interface.
"""

from __future__ import annotations

import logging
from abc import ABC, abstractmethod
from dataclasses import dataclass, field
from typing import Any, Dict, List, Optional

logger = logging.getLogger(__name__)


@dataclass
class ToolResult:
    """Outcome of a tool invocation."""

    ok: bool
    value: Any = None
    error: Optional[str] = None
    metadata: dict = field(default_factory=dict)

    def to_dict(self) -> dict:
        """Serialize for transport/logging."""
        return {"ok": self.ok, "value": self.value, "error": self.error, "metadata": self.metadata}


class Tool(ABC):
    """Abstract tool.

    A tool has a stable name/description (for the model) and an async
    ``run`` that maps a JSON-serializable argument dict to a
    :class:`ToolResult`.
    """

    @property
    @abstractmethod
    def name(self) -> str:
        """Stable tool identifier (snake_case)."""
        raise NotImplementedError

    @property
    @abstractmethod
    def description(self) -> str:
        """Human/model-readable description of what the tool does."""
        raise NotImplementedError

    @property
    def schema(self) -> dict:
        """Optional JSON-schema-like hint for the expected arguments."""
        return {}

    @abstractmethod
    async def run(self, args: Dict[str, Any]) -> ToolResult:
        """Execute the tool with the given arguments."""
        raise NotImplementedError

    def describe(self) -> dict:
        """Return a metadata dict suitable for exposing to a model."""
        return {
            "name": self.name,
            "description": self.description,
            "schema": self.schema,
        }


class ToolRuntimeError(Exception):
    """Raised on tool registration or invocation contract violations."""


class ToolRuntime:
    """Registry and dispatcher for :class:`Tool` instances.

    Tools are registered by name and invoked by name. Unknown tools and
    tool-raised errors are surfaced as failed :class:`ToolResult` rather
    than exceptions, so a caller (e.g. an agent loop) can react gracefully.
    """

    def __init__(self) -> None:
        self._tools: Dict[str, Tool] = {}

    # -- registration --

    def register(self, tool: Tool) -> None:
        """Register a tool. Names must be unique."""
        if not tool.name:
            raise ToolRuntimeError("Tool must have a non-empty name")
        if tool.name in self._tools:
            raise ToolRuntimeError(f"Tool already registered: {tool.name}")
        self._tools[tool.name] = tool
        logger.info("Registered tool: %s", tool.name)

    def unregister(self, name: str) -> None:
        """Remove a tool by name (no-op if absent)."""
        self._tools.pop(name, None)

    def register_many(self, tools: List[Tool]) -> None:
        """Register several tools at once."""
        for tool in tools:
            self.register(tool)

    # -- discovery --

    def list_tools(self) -> List[dict]:
        """Return ``describe()`` output for every registered tool."""
        return [tool.describe() for tool in self._tools.values()]

    def has(self, name: str) -> bool:
        """Whether a tool with ``name`` is registered."""
        return name in self._tools

    def get(self, name: str) -> Optional[Tool]:
        """Return a tool by name, or ``None`` if not registered."""
        return self._tools.get(name)

    # -- invocation --

    async def call(self, name: str, args: Optional[Dict[str, Any]] = None) -> ToolResult:
        """Invoke a registered tool by name.

        Returns a :class:`ToolResult` whose ``ok`` flag indicates success.
        Unknown tools and unexpected exceptions are captured, never raised.
        """
        tool = self._tools.get(name)
        if tool is None:
            return ToolResult(ok=False, error=f"Unknown tool: {name}")
        args = args or {}
        try:
            return await tool.run(args)
        except ToolRuntimeError as exc:
            return ToolResult(ok=False, error=str(exc))
        except Exception as exc:  # pragma: no cover - defensive
            logger.exception("Tool %s raised unexpectedly", name)
            return ToolResult(ok=False, error=f"{type(exc).__name__}: {exc}")
