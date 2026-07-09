"""Tests for the conversation memory layer."""

import pytest

from src.memory import BaseMemory, InMemoryStore, Message, MessageRole


class TestMessage:
    def test_message_roundtrip(self):
        msg = Message(role=MessageRole.USER, content="hello")
        restored = Message.from_dict(msg.to_dict())
        assert restored.role == MessageRole.USER
        assert restored.content == "hello"

    def test_message_from_dict_defaults(self):
        msg = Message.from_dict({})
        assert msg.role == MessageRole.USER
        assert msg.content == ""


class TestInMemoryStore:
    @pytest.fixture
    def store(self) -> InMemoryStore:
        return InMemoryStore()

    async def test_empty_history(self, store: BaseMemory):
        assert await store.get_history("s1") == []

    async def test_add_and_get(self, store: BaseMemory):
        await store.add_user_message("s1", "hi")
        await store.add_assistant_message("s1", "hello")
        history = await store.get_history("s1")
        assert len(history) == 2
        assert history[0].role == MessageRole.USER
        assert history[1].role == MessageRole.ASSISTANT

    async def test_clear(self, store: BaseMemory):
        await store.add_user_message("s1", "hi")
        await store.clear("s1")
        assert await store.get_history("s1") == []

    async def test_sessions_isolated(self, store: BaseMemory):
        await store.add_user_message("s1", "a")
        await store.add_user_message("s2", "b")
        assert len(await store.get_history("s1")) == 1
        assert len(await store.get_history("s2")) == 1

    async def test_get_history_returns_copy(self, store: InMemoryStore):
        await store.add_user_message("s1", "hi")
        history = await store.get_history("s1")
        history.clear()
        # Mutating the returned list must not affect the store.
        assert len(await store.get_history("s1")) == 1

    async def test_render_history_empty(self, store: BaseMemory):
        assert await store.render_history("s1") == ""

    async def test_render_history_formats(self, store: BaseMemory):
        await store.add_user_message("s1", "what is RAG?")
        await store.add_assistant_message("s1", "retrieval-augmented generation")
        transcript = await store.render_history("s1")
        assert "User: what is RAG?" in transcript
        assert "Assistant: retrieval-augmented generation" in transcript

    async def test_render_history_respects_max_turns(self, store: BaseMemory):
        for i in range(5):
            await store.add_user_message("s1", f"q{i}")
        transcript = await store.render_history("s1", max_turns=2)
        assert "q3" in transcript
        assert "q0" not in transcript

    async def test_cap_drops_oldest(self):
        store = InMemoryStore(max_messages_per_session=3)
        for i in range(5):
            await store.add_user_message("s1", f"q{i}")
        history = await store.get_history("s1")
        assert len(history) == 3
        contents = [m.content for m in history]
        assert contents == ["q2", "q3", "q4"]

    def test_name(self, store: InMemoryStore):
        assert store.name == "in_memory"
