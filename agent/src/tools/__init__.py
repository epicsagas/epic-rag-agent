"""Tool runtime and MCP tool adapter.

Provides a uniform registry for tools that an agent can discover and invoke,
plus an MCP (Model Context Protocol) adapter so external MCP servers
participate through the same interface.
"""

from .base import Tool, ToolResult, ToolRuntime, ToolRuntimeError
from .builtins import CalculatorTool
from .mcp_adapter import (
    MCPClient,
    MCPClientTool,
    StaticMCPTool,
    register_mcp_tools,
)


def build_default_runtime() -> ToolRuntime:
    """Build a :class:`ToolRuntime` preloaded with the built-in tools."""
    runtime = ToolRuntime()
    runtime.register(CalculatorTool())
    return runtime


__all__ = [
    "Tool",
    "ToolResult",
    "ToolRuntime",
    "ToolRuntimeError",
    "CalculatorTool",
    "MCPClient",
    "MCPClientTool",
    "StaticMCPTool",
    "register_mcp_tools",
    "build_default_runtime",
]
