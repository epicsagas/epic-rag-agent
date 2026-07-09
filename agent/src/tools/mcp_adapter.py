"""Model Context Protocol (MCP) tool adapter.

MCP servers expose tools over a standard protocol. This module adapts an
MCP-sourced tool descriptor into the local :class:`Tool` interface so that
external MCP tools participate in :class:`ToolRuntime` exactly like
built-in tools.

This is an integration skeleton: it defines the adapter contract and a
``StaticMCPTool`` (useful for tests and offline wiring) plus an async
``discover`` helper that, given an MCP client, can register every tool the
server advertises. A live MCP client transport is intentionally not bundled
here — wire your own (stdio/SSE) and pass it to :func:`register_mcp_tools`.
"""

from __future__ import annotations

import logging
from typing import Any, Awaitable, Callable, Dict, List, Optional, Protocol

from .base import Tool, ToolResult, ToolRuntime

logger = logging.getLogger(__name__)


class MCPClient(Protocol):
    """Minimal protocol an MCP client must satisfy.

    A real client (e.g. from the ``mcp`` SDK) implements these async
    methods. Declaring it as a Protocol keeps this module dependency-free:
    callers pass any client that quacks like this.
    """

    async def list_tools(self) -> List[dict]:  # pragma: no cover - protocol
        ...

    async def call_tool(self, name: str, args: Dict[str, Any]) -> Any:  # pragma: no cover
        ...


class StaticMCPTool(Tool):
    """An MCP tool descriptor with a locally-supplied async callable.

    Useful for tests and for wiring MCP-discovered tools whose transport is
    managed elsewhere. The ``invoker`` callable receives the args dict and
    returns the tool result value (or raises).
    """

    def __init__(
        self,
        name: str,
        description: str,
        invoker: Callable[[Dict[str, Any]], Awaitable[Any]],
        schema: Optional[dict] = None,
    ) -> None:
        self._name = name
        self._description = description
        self._invoker = invoker
        self._schema = schema or {}

    @property
    def name(self) -> str:
        return self._name

    @property
    def description(self) -> str:
        return self._description

    @property
    def schema(self) -> dict:
        return self._schema

    async def run(self, args: Dict[str, Any]) -> ToolResult:
        value = await self._invoker(args)
        return ToolResult(ok=True, value=value)


class MCPClientTool(Tool):
    """A :class:`Tool` backed by a live MCP client."""

    def __init__(
        self,
        client: "MCPClient",
        name: str,
        description: str,
        schema: Optional[dict] = None,
    ) -> None:
        self._client = client
        self._name = name
        self._description = description
        self._schema = schema or {}

    @property
    def name(self) -> str:
        return self._name

    @property
    def description(self) -> str:
        return self._description

    @property
    def schema(self) -> dict:
        return self._schema

    async def run(self, args: Dict[str, Any]) -> ToolResult:
        value = await self._client.call_tool(self._name, args)
        return ToolResult(ok=True, value=value)


async def register_mcp_tools(
    runtime: ToolRuntime,
    client: "MCPClient",
    prefix: str = "",
) -> List[Tool]:
    """Discover tools from an MCP client and register them on ``runtime``.

    Args:
        runtime: The local tool runtime to populate.
        client: An MCP client implementing :class:`MCPClient`.
        prefix: Optional name prefix to namespace discovered tools.

    Returns:
        The list of newly registered tools.
    """
    discovered = await client.list_tools()
    registered: List[Tool] = []
    for descriptor in discovered:
        raw_name = descriptor.get("name", "")
        if not raw_name:
            logger.warning("Skipping MCP tool without a name: %s", descriptor)
            continue
        name = f"{prefix}{raw_name}" if prefix else raw_name
        tool = MCPClientTool(
            client=client,
            name=name,
            description=descriptor.get("description", ""),
            schema=descriptor.get("schema") or descriptor.get("inputSchema") or {},
        )
        if runtime.has(name):
            logger.warning("MCP tool already registered, skipping: %s", name)
            continue
        runtime.register(tool)
        registered.append(tool)
    logger.info("Registered %d MCP tool(s) from client", len(registered))
    return registered
