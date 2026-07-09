"""RAG workflow abstractions and runners.

Public domain API:
    - :class:`WorkflowRunner` — framework-agnostic runner interface
    - :class:`WorkflowResult` / :class:`WorkflowContext` — domain types
    - :class:`LangGraphRAGRunner` — concrete LangGraph-backed runner

Legacy compatibility:
    - :class:`RAGWorkflow` — thin facade preserving the original API
"""

from .base import WorkflowContext, WorkflowResult, WorkflowRunner, build_default_context
from .langgraph_runner import LangGraphRAGRunner
from .rag_workflow import RAGWorkflow

__all__ = [
    "WorkflowRunner",
    "WorkflowResult",
    "WorkflowContext",
    "build_default_context",
    "LangGraphRAGRunner",
    "RAGWorkflow",
]
