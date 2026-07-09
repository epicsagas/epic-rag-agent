#!/usr/bin/env python3
"""Run the RAG golden-set evaluation.

For each golden case, we run the query through the RAG workflow (or a
deterministic stub in ``--dry-run`` mode) and score the answer with the
LLM-free metrics in :mod:`metrics`. Results are written as a JSON report.

Usage (from the ``agent/`` directory):

    # CI-safe: no services, no LLM
    python eval/run_eval.py --dry-run

    # Live: requires ES + Qdrant + an LLM provider configured via env
    python eval/run_eval.py --report eval/reports/latest.json

The script exits non-zero when the overall pass rate is below
``--threshold`` (default 0.6), so it can gate CI.
"""

from __future__ import annotations

import argparse
import asyncio
import json
import sys
from datetime import datetime, timezone
from pathlib import Path
from typing import Any, Dict, List, Optional

# Make ``src`` importable when running as a script.
HERE = Path(__file__).resolve().parent
AGENT_ROOT = HERE.parent
sys.path.insert(0, str(AGENT_ROOT))

from eval.metrics import context_relevance, keyword_hit_rate, length_score  # noqa: E402

GOLDEN_PATH = HERE / "golden_set.json"
DEFAULT_REPORT_DIR = HERE / "reports"


def _now_iso() -> str:
    return datetime.now(timezone.utc).isoformat()


def load_golden(path: Path = GOLDEN_PATH) -> List[dict]:
    """Load the golden set JSON file."""
    with path.open("r", encoding="utf-8") as fh:
        data = json.load(fh)
    if not isinstance(data, list):
        raise ValueError(f"Golden set must be a list, got {type(data).__name__}")
    return data


async def _stub_answer(case: dict) -> Dict[str, Any]:
    """Deterministic stub answer for dry-run mode.

    Echoes the reference so the metrics exercise realistic paths without
    requiring services or an LLM. Keeps CI green and offline.
    """
    return {
        "answer": case.get("reference", ""),
        "sources": [case.get("reference", "")],
    }


async def _live_answer(case: dict) -> Dict[str, Any]:
    """Run the case through the real RAG workflow.

    Imported lazily so ``--dry-run`` never needs the heavy dependencies or
    running services.
    """
    from src.config.settings import settings
    from src.connectors import ElasticsearchConnector, QdrantConnector  # noqa: WPS433
    from src.llm import LLMFactory
    from src.workflows import RAGWorkflow

    es = ElasticsearchConnector(
        url=settings.elasticsearch_url, index_name=settings.elasticsearch_index
    )
    qdrant = QdrantConnector(
        url=settings.qdrant_url,
        collection_name=settings.qdrant_collection,
        # Qdrant uses the OpenAI key for embedding generation, mirroring the
        # server wiring in main.py — this is not a Qdrant Cloud API key.
        api_key=settings.openai_api_key,
    )
    await es.connect()
    await qdrant.connect()
    try:
        llm_provider = LLMFactory.create(
            provider=settings.llm_provider, **settings.get_llm_config()
        )
        workflow = RAGWorkflow(es, qdrant, llm_provider)
        state = await workflow.run(case["query"])
        sources = [d.content for d in state.get("merged_results", [])[:5]]
        return {"answer": state.get("llm_response", ""), "sources": sources}
    finally:
        await es.disconnect()
        await qdrant.disconnect()


def score_case(case: dict, answer: str, sources: List[str]) -> Dict[str, Any]:
    """Compute per-case metrics and pass/fail against the case threshold."""
    khr = keyword_hit_rate(answer, case.get("expected_keywords", []))
    cr = context_relevance(case["query"], sources)
    ls = length_score(answer)
    min_khr = case.get("min_keyword_hit_rate", 0.34)
    passed = khr >= min_khr and ls > 0.0
    return {
        "id": case.get("id"),
        "query": case["query"],
        "keyword_hit_rate": round(khr, 4),
        "context_relevance": round(cr, 4),
        "length_score": round(ls, 4),
        "min_keyword_hit_rate": min_khr,
        "passed": passed,
        "answer_preview": (answer or "")[:160],
    }


async def run_eval(
    golden: List[dict],
    dry_run: bool,
) -> Dict[str, Any]:
    """Run every golden case and aggregate results."""
    resolver = _stub_answer if dry_run else _live_answer
    case_results: List[Dict[str, Any]] = []
    for case in golden:
        outcome = await resolver(case)
        scored = score_case(case, outcome["answer"], outcome.get("sources", []))
        case_results.append(scored)

    total = len(case_results)
    passed = sum(1 for c in case_results if c["passed"])
    pass_rate = (passed / total) if total else 0.0
    avg_khr = sum(c["keyword_hit_rate"] for c in case_results) / total if total else 0.0
    avg_cr = sum(c["context_relevance"] for c in case_results) / total if total else 0.0
    return {
        "generated_at": _now_iso(),
        "mode": "dry-run" if dry_run else "live",
        "total": total,
        "passed": passed,
        "pass_rate": round(pass_rate, 4),
        "avg_keyword_hit_rate": round(avg_khr, 4),
        "avg_context_relevance": round(avg_cr, 4),
        "cases": case_results,
    }


def _write_report(report: Dict[str, Any], out: Optional[Path]) -> Path:
    """Write the report JSON, defaulting to ``eval/reports/latest.json``."""
    out_dir = out.parent if out else DEFAULT_REPORT_DIR
    out_dir.mkdir(parents=True, exist_ok=True)
    target = out or (out_dir / "latest.json")
    with target.open("w", encoding="utf-8") as fh:
        json.dump(report, fh, indent=2, ensure_ascii=False)
    return target


async def _main(argv: List[str]) -> int:
    parser = argparse.ArgumentParser(description="Run RAG golden-set evaluation.")
    parser.add_argument(
        "--golden",
        type=Path,
        default=GOLDEN_PATH,
        help="Path to the golden set JSON (default: eval/golden_set.json).",
    )
    parser.add_argument(
        "--dry-run",
        action="store_true",
        help="Use a deterministic stub answerer (no services/LLM). CI-safe.",
    )
    parser.add_argument(
        "--report",
        type=Path,
        default=None,
        help="Output report path (default: eval/reports/latest.json).",
    )
    parser.add_argument(
        "--threshold",
        type=float,
        default=0.6,
        help="Minimum pass rate to exit 0 (default: 0.6).",
    )
    args = parser.parse_args(argv)

    golden = load_golden(args.golden)
    report = await run_eval(golden, dry_run=args.dry_run)
    target = _write_report(report, args.report)

    print(f"Eval mode: {report['mode']}")
    print(f"Passed: {report['passed']}/{report['total']} (pass_rate={report['pass_rate']})")
    print(
        f"avg keyword_hit_rate={report['avg_keyword_hit_rate']} "
        f"avg context_relevance={report['avg_context_relevance']}"
    )
    print(f"Report written to: {target}")

    if report["pass_rate"] < args.threshold:
        print(
            f"FAIL: pass_rate {report['pass_rate']} < threshold {args.threshold}", file=sys.stderr
        )
        return 1
    print("PASS")
    return 0


def main() -> None:
    rc = asyncio.run(_main(sys.argv[1:]))
    sys.exit(rc)


if __name__ == "__main__":
    # Ensure the local ``eval`` package is importable.
    sys.path.insert(0, str(HERE.parent))
    main()
