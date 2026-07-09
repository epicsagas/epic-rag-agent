"""Text chunking utilities for document ingestion.

Chunkers split long documents into overlapping windows suitable for
embedding and retrieval. Two strategies are provided:

- :class:`FixedSizeChunker` — character-window chunking with overlap.
- :class:`SemanticChunker` — sentence-aware chunking that avoids splitting
  mid-sentence where possible, falling back to fixed windows for long runs.
"""

from .base import Chunk, FixedSizeChunker, SemanticChunker

__all__ = ["Chunk", "FixedSizeChunker", "SemanticChunker"]
