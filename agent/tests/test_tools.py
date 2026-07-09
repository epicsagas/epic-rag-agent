"""Tests for the tool runtime, built-in tools, and MCP adapter."""

import pytest

from src.tools import (
    CalculatorTool,
    StaticMCPTool,
    ToolRuntime,
    ToolRuntimeError,
    build_default_runtime,
    register_mcp_tools,
)


class TestCalculatorTool:
    @pytest.fixture
    def calc(self) -> CalculatorTool:
        return CalculatorTool()

    async def test_basic_arithmetic(self, calc: CalculatorTool):
        result = await calc.run({"expression": "2 + 3"})
        assert result.ok and result.value == 5

    async def test_precedence(self, calc: CalculatorTool):
        result = await calc.run({"expression": "12 * (3 + 4)"})
        assert result.ok and result.value == 84

    async def test_power_and_mod(self, calc: CalculatorTool):
        result = await calc.run({"expression": "2 ** 10"})
        assert result.ok and result.value == 1024
        result = await calc.run({"expression": "17 % 5"})
        assert result.ok and result.value == 2

    async def test_negative_unary(self, calc: CalculatorTool):
        result = await calc.run({"expression": "-5 + 2"})
        assert result.ok and result.value == -3

    async def test_empty_expression(self, calc: CalculatorTool):
        result = await calc.run({"expression": "  "})
        assert not result.ok
        assert result.error is not None

    async def test_division_by_zero(self, calc: CalculatorTool):
        result = await calc.run({"expression": "1 / 0"})
        assert not result.ok

    async def test_rejects_arbitrary_code(self, calc: CalculatorTool):
        # No function calls, attribute access, or names allowed.
        result = await calc.run({"expression": "__import__('os').system('ls')"})
        assert not result.ok

    async def test_rejects_runaway_exponent(self, calc: CalculatorTool):
        # Guard against a cheap CPU/memory DoS from stacked exponentiation.
        result = await calc.run({"expression": "9 ** 9 ** 9"})
        assert not result.ok
        assert result.error is not None

    async def test_missing_arg(self, calc: CalculatorTool):
        result = await calc.run({})
        assert not result.ok


class TestToolRuntime:
    @pytest.fixture
    def runtime(self) -> ToolRuntime:
        return ToolRuntime()

    async def test_register_and_call(self, runtime: ToolRuntime):
        runtime.register(CalculatorTool())
        assert runtime.has("calculator")
        result = await runtime.call("calculator", {"expression": "1 + 1"})
        assert result.ok and result.value == 2

    async def test_call_unknown(self, runtime: ToolRuntime):
        result = await runtime.call("nope", {})
        assert not result.ok
        assert "Unknown tool" in (result.error or "")

    async def test_duplicate_register_raises(self, runtime: ToolRuntime):
        runtime.register(CalculatorTool())
        with pytest.raises(ToolRuntimeError):
            runtime.register(CalculatorTool())

    async def test_empty_name_rejected(self):
        from src.tools import Tool, ToolResult

        class _EmptyName(Tool):
            @property
            def name(self):
                return ""

            @property
            def description(self):
                return "x"

            async def run(self, args):
                return ToolResult(ok=True)

        rt = ToolRuntime()
        with pytest.raises(ToolRuntimeError):
            rt.register(_EmptyName())

    async def test_tool_exception_is_captured(self, runtime: ToolRuntime):
        from src.tools import Tool

        class _Boom(Tool):
            @property
            def name(self):
                return "boom"

            @property
            def description(self):
                return "explodes"

            async def run(self, args):
                raise RuntimeError("kapow")

        runtime.register(_Boom())
        result = await runtime.call("boom", {})
        assert not result.ok
        assert "kapow" in (result.error or "")

    def test_list_tools_describes(self, runtime: ToolRuntime):
        runtime.register(CalculatorTool())
        desc = runtime.list_tools()[0]
        assert desc["name"] == "calculator"
        assert "expression" in desc["schema"]

    def test_unregister(self, runtime: ToolRuntime):
        runtime.register(CalculatorTool())
        runtime.unregister("calculator")
        assert not runtime.has("calculator")


class TestBuildDefaultRuntime:
    def test_preloaded_calculator(self):
        rt = build_default_runtime()
        assert rt.has("calculator")


class TestMCPAdapter:
    class _FakeMCPClient:
        def __init__(self, tools):
            self._tools = tools

        async def list_tools(self):
            return self._tools

        async def call_tool(self, name, args):
            return {"echo": name, "args": args}

    async def test_register_mcp_tools(self):
        runtime = ToolRuntime()
        client = self._FakeMCPClient(
            [
                {"name": "search_web", "description": "search the web", "schema": {"q": {}}},
                {"name": "noop", "description": "", "schema": {}},
            ]
        )
        registered = await register_mcp_tools(runtime, client)
        assert len(registered) == 2
        assert runtime.has("search_web")
        result = await runtime.call("search_web", {"q": "rag"})
        assert result.ok
        assert result.value["echo"] == "search_web"

    async def test_register_mcp_tools_with_prefix(self):
        runtime = ToolRuntime()
        client = self._FakeMCPClient([{"name": "echo", "description": "", "schema": {}}])
        await register_mcp_tools(runtime, client, prefix="mcp_")
        assert runtime.has("mcp_echo")

    async def test_register_mcp_tools_skips_nameless(self):
        runtime = ToolRuntime()
        client = self._FakeMCPClient([{"description": "no name", "schema": {}}])
        registered = await register_mcp_tools(runtime, client)
        assert registered == []

    async def test_static_mcp_tool(self):
        async def invoker(args):
            return args["x"] * 2

        tool = StaticMCPTool("doubler", "doubles a number", invoker)
        runtime = ToolRuntime()
        runtime.register(tool)
        result = await runtime.call("doubler", {"x": 21})
        assert result.ok and result.value == 42
