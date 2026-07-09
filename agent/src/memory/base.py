"""Memory abstractions for multi-turn conversation context.

The memory layer decouples conversation history from the workflow engine.
A runner consults a :class:`BaseMemory` to load prior turns and to record
new ones, enabling session-scoped context without baking storage details
into the workflow graph.
"""

from __future__ import annotations

from abc import ABC, abstractmethod
from dataclasses import dataclass, field
from enum import Enum
from typing import Dict, List


class MessageRole(str, Enum):
    """Conversation message role."""

    USER = "user"
    ASSISTANT = "assistant"
    SYSTEM = "system"


@dataclass
class Message:
    """A single conversation message."""

    role: MessageRole
    content: str
    metadata: dict = field(default_factory=dict)

    def to_dict(self) -> dict:
        """Serialize to a plain dict."""
        return {"role": self.role.value, "content": self.content, "metadata": self.metadata}

    @classmethod
    def from_dict(cls, data: dict) -> "Message":
        """Deserialize from a plain dict."""
        return cls(
            role=MessageRole(data.get("role", "user")),
            content=data.get("content", ""),
            metadata=data.get("metadata", {}),
        )


class BaseMemory(ABC):
    """Abstract conversation memory store.

    Implementations may keep history in-process (``InMemoryStore``), in a
    cache (Redis), or in a database. The interface is intentionally minimal
    so the workflow runner stays storage-agnostic.
    """

    @abstractmethod
    async def get_history(self, session_id: str) -> List[Message]:
        """Return the ordered message history for a session."""
        raise NotImplementedError

    @abstractmethod
    async def add_message(self, session_id: str, message: Message) -> None:
        """Append a message to a session's history."""
        raise NotImplementedError

    @abstractmethod
    async def clear(self, session_id: str) -> None:
        """Forget all messages for a session."""
        raise NotImplementedError

    @property
    @abstractmethod
    def name(self) -> str:
        """Backend name, for metrics/logging."""
        raise NotImplementedError

    # -- convenience helpers (shared by all backends) --

    async def add_user_message(self, session_id: str, content: str) -> None:
        """Record a user turn."""
        await self.add_message(session_id, Message(role=MessageRole.USER, content=content))

    async def add_assistant_message(self, session_id: str, content: str) -> None:
        """Record an assistant turn."""
        await self.add_message(session_id, Message(role=MessageRole.ASSISTANT, content=content))

    async def render_history(self, session_id: str, max_turns: int = 10) -> str:
        """Render recent history as a plain-text transcript.

        Args:
            session_id: Session to render.
            max_turns: Maximum number of most-recent messages to include.

        Returns:
            Newline-joined transcript suitable for prompt injection.
        """
        history = await self.get_history(session_id)
        recent = history[-max_turns:] if max_turns > 0 else history
        if not recent:
            return ""
        lines: List[str] = []
        for msg in recent:
            label = "User" if msg.role == MessageRole.USER else "Assistant"
            lines.append(f"{label}: {msg.content}")
        return "\n".join(lines)


class InMemoryStore(BaseMemory):
    """In-process conversation memory.

    Default backend. Keeps per-session message lists in a dict. Suitable for
    single-instance deployments and tests; swap for a distributed backend in
    production.
    """

    def __init__(self, max_messages_per_session: int = 1000) -> None:
        self._store: Dict[str, List[Message]] = {}
        self._max = max_messages_per_session

    @property
    def name(self) -> str:
        return "in_memory"

    async def get_history(self, session_id: str) -> List[Message]:
        """Return (a copy of) the message history for a session."""
        return list(self._store.get(session_id, []))

    async def add_message(self, session_id: str, message: Message) -> None:
        """Append a message, honoring the per-session cap."""
        bucket = self._store.setdefault(session_id, [])
        bucket.append(message)
        if len(bucket) > self._max:
            # Drop oldest messages beyond the cap.
            self._store[session_id] = bucket[-self._max :]

    async def clear(self, session_id: str) -> None:
        """Remove the session's history entirely."""
        self._store.pop(session_id, None)
