"""Built-in tools shipped with the agent.

These are dependency-free reference tools that validate the
:class:`ToolRuntime` end-to-end and serve as templates for custom tools.
"""

from __future__ import annotations

import ast
import operator
from typing import Any, Callable, Dict, Type

from .base import Tool, ToolResult

# Cap exponentiation so a tiny expression like ``9 ** 9 ** 9`` cannot pin a
# CPU or exhaust memory building an enormous number (a cheap DoS vector).
_MAX_POW_EXPONENT = 1000.0
_MAX_POW_BASE = 1e6


def _guarded_pow(base: float, exponent: float) -> float:
    """``base ** exponent`` with bounds that reject runaway magnitudes."""
    if abs(exponent) > _MAX_POW_EXPONENT or abs(base) > _MAX_POW_BASE:
        raise ValueError("exponentiation operands too large")
    return float(base**exponent)


# A small, safe subset of Python operators for arithmetic evaluation.
# We intentionally avoid ``eval``: parsing to an AST and walking only the
# allowed node types keeps the calculator from executing arbitrary code.
_BIN_OPS: Dict[Type[ast.operator], Callable[[float, float], float]] = {
    ast.Add: operator.add,
    ast.Sub: operator.sub,
    ast.Mult: operator.mul,
    ast.Div: operator.truediv,
    ast.FloorDiv: operator.floordiv,
    ast.Mod: operator.mod,
    ast.Pow: _guarded_pow,
}
_UNARY_OPS: Dict[Type[ast.unaryop], Callable[[float], float]] = {
    ast.UAdd: operator.pos,
    ast.USub: operator.neg,
}


def _eval(node: ast.AST) -> float:
    """Recursively evaluate a restricted arithmetic AST."""
    if isinstance(node, ast.Expression):
        return _eval(node.body)
    if isinstance(node, ast.Constant):  # Python 3.8+ number/constant
        if isinstance(node.value, (int, float)):
            return float(node.value)
        raise ValueError(f"Unsupported constant: {node.value!r}")
    if isinstance(node, ast.BinOp):
        bin_fn = _BIN_OPS.get(type(node.op))
        if bin_fn is None:
            raise ValueError(f"Unsupported operator: {type(node.op).__name__}")
        return bin_fn(_eval(node.left), _eval(node.right))
    if isinstance(node, ast.UnaryOp):
        unary_fn = _UNARY_OPS.get(type(node.op))
        if unary_fn is None:
            raise ValueError(f"Unsupported unary operator: {type(node.op).__name__}")
        return unary_fn(_eval(node.operand))
    raise ValueError(f"Unsupported expression node: {type(node).__name__}")


class CalculatorTool(Tool):
    """Safe arithmetic calculator.

    Evaluates a string arithmetic expression (``+ - * / // % **`` and unary
    ``+ -``) without ever calling ``eval``. Used to validate the tool
    runtime and as a fallback tool for numeric questions.
    """

    @property
    def name(self) -> str:
        return "calculator"

    @property
    def description(self) -> str:
        return "Evaluate a basic arithmetic expression (e.g. '12 * (3 + 4)')."

    @property
    def schema(self) -> dict:
        return {"expression": {"type": "string", "required": True}}

    async def run(self, args: Dict[str, Any]) -> ToolResult:
        expression = args.get("expression")
        if not isinstance(expression, str) or not expression.strip():
            return ToolResult(ok=False, error="'expression' must be a non-empty string")
        try:
            tree = ast.parse(expression.strip(), mode="eval")
            value = _eval(tree)
            return ToolResult(ok=True, value=value, metadata={"expression": expression})
        except (ValueError, SyntaxError, ZeroDivisionError, TypeError) as exc:
            return ToolResult(ok=False, error=f"{type(exc).__name__}: {exc}")
