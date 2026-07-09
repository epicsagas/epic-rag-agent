"""Tests for the framework-agnostic workflow interface and runner."""

import asyncio
from unittest.mock import AsyncMock, MagicMock

import pytest

from src.memory import InMemoryStore, MessageRole
from src.workflows import (
    LangGraphRAGRunner,
    RAGWorkflow,
    WorkflowContext,
    WorkflowResult,
    build_default_context,
)


def _stub_llm_provider(response_text: str = "stub answer with retrieval context"):
    """Build a mock LLM provider whose client returns ``response_text``."""
    provider = MagicMock()
    provider.provider_name = "stub"
    provider.model = "stub-model"
    response = MagicMock()
    response.content = response_text
    provider.client = MagicMock()
    provider.client.ainvoke = AsyncMock(return_value=response)
    return provider


class TestWorkflowResult:
    def test_ok_without_error(self):
        r = WorkflowResult(query="q", answer="a")
        assert r.ok is True

    def test_ok_with_error(self):
        r = WorkflowResult(query="q", answer="a", error="boom")
        assert r.ok is False

    def test_to_state_legacy_contract(self):
        r = WorkflowResult(query="q", answer="hello", error=None)
        state = r.to_state()
        # Legacy keys preserved for callers/tests.
        assert state["query"] == "q"
        assert state["llm_response"] == "hello"
        assert state["error"] == ""
        assert state["merged_results"] == []


class TestWorkflowContext:
    def test_build_default_context(self):
        ctx = build_default_context(session_id="s1", foo="bar")
        assert ctx.session_id == "s1"
        assert ctx.extra == {"foo": "bar"}


class TestLangGraphRAGRunner:
    @pytest.fixture
    def runner(self, mock_es_connector, mock_qdrant_connector):
        return LangGraphRAGRunner(
            es_connector=mock_es_connector,
            qdrant_connector=mock_qdrant_connector,
            llm_provider=_stub_llm_provider(),
            top_k=10,
        )

    async def test_stateless_run_returns_result(
        self, runner, mock_es_connector, mock_qdrant_connector, sample_documents
    ):
        mock_es_connector.search.return_value = sample_documents[:2]
        mock_qdrant_connector.search.return_value = sample_documents[1:]
        result = await runner.run("test query")
        assert isinstance(result, WorkflowResult)
        assert result.ok
        assert result.answer == "stub answer with retrieval context"
        assert len(result.merged_results) > 0

    async def test_run_with_memory_records_turn(
        self, runner, mock_es_connector, mock_qdrant_connector, sample_documents
    ):
        mock_es_connector.search.return_value = sample_documents[:2]
        mock_qdrant_connector.search.return_value = sample_documents[1:]
        memory = InMemoryStore()
        ctx = WorkflowContext(session_id="s1", memory=memory)

        await runner.run("first question", ctx)

        history = await memory.get_history("s1")
        # One user + one assistant message recorded.
        roles = [m.role for m in history]
        assert MessageRole.USER in roles
        assert MessageRole.ASSISTANT in roles

    async def test_stateless_run_does_not_touch_memory(
        self, runner, mock_es_connector, mock_qdrant_connector, sample_documents
    ):
        mock_es_connector.search.return_value = sample_documents
        mock_qdrant_connector.search.return_value = sample_documents
        memory = InMemoryStore()
        # No session_id -> memory should be ignored entirely.
        ctx = WorkflowContext(session_id=None, memory=memory)
        await runner.run("q", ctx)
        assert await memory.get_history("any") == []

    async def test_top_k_override_via_context(
        self, runner, mock_es_connector, mock_qdrant_connector, sample_documents
    ):
        mock_es_connector.search.return_value = sample_documents
        mock_qdrant_connector.search.return_value = sample_documents
        ctx = WorkflowContext(top_k=2)
        result = await runner.run("q", ctx)
        # top_k=2 caps the merged list.
        assert len(result.merged_results) <= 2
        # The instance-level top_k is never mutated by a per-run override.
        assert runner.top_k == 10

    async def test_concurrent_runs_do_not_leak_top_k(
        self, runner, mock_es_connector, mock_qdrant_connector, sample_documents
    ):
        """Interleaved runs with different top_k must not corrupt each other.

        The runner is a shared singleton under FastAPI. Two overlapping runs
        (one with top_k=1, one with the default 3-doc set) are executed with
        ``asyncio.gather`` and a search side-effect that yields the event loop,
        forcing interleaving at the ``await`` boundary. Each run must see only
        its own top_k.
        """

        async def search(query, top_k):
            await asyncio.sleep(0)  # yield so the two runs interleave
            return sample_documents[:top_k]

        mock_es_connector.search.side_effect = search
        mock_qdrant_connector.search.side_effect = search

        capped, full = await asyncio.gather(
            runner.run("q1", WorkflowContext(top_k=1)),
            runner.run("q2", WorkflowContext(top_k=3)),
        )

        assert len(capped.merged_results) == 1
        assert len(full.merged_results) == 3
        assert runner.top_k == 10


class TestRAGWorkflowFacadeBackwardCompat:
    async def test_run_returns_legacy_state_dict(
        self, mock_es_connector, mock_qdrant_connector, sample_documents
    ):
        mock_es_connector.search.return_value = sample_documents[:2]
        mock_qdrant_connector.search.return_value = sample_documents[1:]
        workflow = RAGWorkflow(
            es_connector=mock_es_connector,
            qdrant_connector=mock_qdrant_connector,
            llm_provider=_stub_llm_provider(),
        )
        state = await workflow.run("legacy query")
        # Legacy callers read dict keys directly.
        assert state["query"] == "legacy query"
        assert state["llm_response"] == "stub answer with retrieval context"
        assert "merged_results" in state
        assert "error" in state

    async def test_node_delegates_to_runner(
        self, mock_es_connector, mock_qdrant_connector, sample_documents
    ):
        mock_es_connector.search.return_value = sample_documents[:2]
        workflow = RAGWorkflow(
            es_connector=mock_es_connector,
            qdrant_connector=mock_qdrant_connector,
            llm_provider=_stub_llm_provider(),
        )
        # Old tests called workflow._search_node / _merge_node directly.
        out = await workflow._search_node({"query": "q"})
        assert "bm25_results" in out
