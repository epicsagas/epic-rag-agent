"""Text chunking implementations."""

from __future__ import annotations

import re
from dataclasses import dataclass, field
from typing import List


@dataclass
class Chunk:
    """A contiguous slice of a source document."""

    content: str
    index: int = 0
    start: int = 0
    end: int = 0
    metadata: dict = field(default_factory=dict)


class FixedSizeChunker:
    """Split text into fixed-size character windows with optional overlap.

    Guarantees:
    - With ``overlap == 0`` the concatenation of chunk contents reproduces
      the original text exactly (no data loss, order preserved).
    - Always yields at least one chunk for non-empty input.
    - Never yields more chunks than there are characters.
    """

    def __init__(self, chunk_size: int, overlap: int = 0) -> None:
        if chunk_size <= 0:
            raise ValueError("chunk_size must be positive")
        if overlap < 0:
            raise ValueError("overlap must be non-negative")
        if overlap >= chunk_size:
            raise ValueError("overlap must be smaller than chunk_size")
        self.chunk_size = chunk_size
        self.overlap = overlap

    def chunk(self, text: str) -> List[Chunk]:
        """Chunk ``text`` into overlapping windows."""
        if not text:
            return []

        chunks: List[Chunk] = []
        step = self.chunk_size - self.overlap
        start = 0
        index = 0
        n = len(text)
        while start < n:
            end = min(start + self.chunk_size, n)
            chunks.append(
                Chunk(
                    content=text[start:end],
                    index=index,
                    start=start,
                    end=end,
                )
            )
            index += 1
            if end >= n:
                break
            start += step
        return chunks


class SemanticChunker:
    """Sentence-aware chunker.

    Groups whole sentences into chunks up to ``chunk_size`` characters,
    keeping sentence boundaries intact. A single sentence longer than
    ``chunk_size`` is hard-split with :class:`FixedSizeChunker` so the
    contract (at least one chunk, no unbounded growth) always holds.
    """

    _SENTENCE_RE = re.compile(r"[^.!?]*[.!?]|[^.!?]+$")

    def __init__(self, chunk_size: int, overlap: int = 0) -> None:
        if chunk_size <= 0:
            raise ValueError("chunk_size must be positive")
        if overlap < 0:
            raise ValueError("overlap must be non-negative")
        if overlap >= chunk_size:
            raise ValueError("overlap must be smaller than chunk_size")
        self.chunk_size = chunk_size
        self.overlap = overlap
        self._fallback = FixedSizeChunker(chunk_size, overlap)

    def _sentences(self, text: str) -> List[str]:
        parts = [m.group(0) for m in self._SENTENCE_RE.finditer(text)]
        return [p for p in parts if p]

    def chunk(self, text: str) -> List[Chunk]:
        """Chunk ``text`` along sentence boundaries."""
        if not text:
            return []

        sentences = self._sentences(text)
        if not sentences:
            return self._fallback.chunk(text)

        chunks: List[Chunk] = []
        buf = ""
        buf_start = 0
        cursor = 0
        index = 0

        def flush(content: str, start: int) -> None:
            nonlocal index
            if not content:
                return
            chunks.append(
                Chunk(content=content, index=index, start=start, end=start + len(content))
            )
            index += 1

        for sentence in sentences:
            if len(sentence) > self.chunk_size:
                # Flush the pending buffer, then hard-split the long sentence.
                flush(buf, buf_start)
                buf = ""
                for sub in self._fallback.chunk(sentence):
                    flush(sub.content, cursor + sub.start)
                cursor += len(sentence)
                buf_start = cursor
                continue

            if len(buf) + len(sentence) > self.chunk_size and buf:
                flush(buf, buf_start)
                buf = ""
                buf_start = cursor

            if not buf:
                buf_start = cursor
            buf += sentence
            cursor += len(sentence)

        flush(buf, buf_start)
        return chunks
