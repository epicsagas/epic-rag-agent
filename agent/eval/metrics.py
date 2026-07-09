"""Lightweight RAG evaluation metrics.

These metrics are intentionally LLM-free so the eval pipeline can run in CI
without external API calls (see ``--dry-run`` in ``run_eval.py``). They
measure surface signals that correlate with RAG quality:

- :func:`keyword_hit_rate` — fraction of expected keywords present in the
  answer (answer relevance / coverage proxy).
- :func:`context_relevance` — fraction of retrieved sources whose content
  overlaps the query's key terms (retrieval precision proxy).
- :func:`length_score` — penalizes empty or overly terse answers.

Swap these for model-judge metrics (RAGAS faithfulness, etc.) in a richer
offline eval; the runner interface stays the same.
"""

from __future__ import annotations

import re
from typing import Iterable, List, Sequence

_WORD_RE = re.compile(r"[a-z0-9]+")


def _tokens(text: str) -> List[str]:
    return _WORD_RE.findall((text or "").lower())


def keyword_hit_rate(answer: str, expected_keywords: Iterable[str]) -> float:
    """Fraction of ``expected_keywords`` present (as substrings) in ``answer``.

    Case-insensitive substring match so morphological variants count.
    Returns 0.0 for an empty keyword set.
    """
    keywords = [k for k in expected_keywords if k]
    if not keywords:
        return 0.0
    haystack = (answer or "").lower()
    hits = sum(1 for kw in keywords if kw.lower() in haystack)
    return hits / len(keywords)


def context_relevance(query: str, sources: Sequence[str]) -> float:
    """Fraction of retrieved sources sharing a query content token.

    Stopword-free token overlap between the query and each source's text.
    Returns 0.0 when there are no sources or no query content tokens.
    """
    stopwords = {
        "the",
        "a",
        "an",
        "is",
        "are",
        "of",
        "to",
        "in",
        "and",
        "or",
        "for",
        "what",
        "how",
        "why",
        "does",
        "do",
        "with",
        "that",
        "this",
        "it",
        "on",
        "as",
        "be",
        "by",
        "at",
    }
    query_tokens = {t for t in _tokens(query) if t not in stopwords}
    if not query_tokens or not sources:
        return 0.0
    relevant = 0
    for src in sources:
        src_tokens = set(_tokens(src))
        if query_tokens & src_tokens:
            relevant += 1
    return relevant / len(sources)


def length_score(answer: str, min_chars: int = 20) -> float:
    """1.0 when the answer is non-trivially long, scaled down otherwise."""
    n = len((answer or "").strip())
    if n == 0:
        return 0.0
    return min(1.0, n / min_chars)
