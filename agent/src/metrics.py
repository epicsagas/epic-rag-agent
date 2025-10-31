"""Prometheus metrics for the RAG Agent."""

from prometheus_client import Counter, Histogram

# LLM API Metrics
llm_api_calls_total = Counter(
    "llm_api_calls_total",
    "Total number of LLM API calls",
    ["provider", "model"],
)

llm_api_duration_seconds = Histogram(
    "llm_api_duration_seconds",
    "Time taken for LLM API calls",
    ["provider", "model"],
    buckets=[0.1, 0.25, 0.5, 1.0, 2.5, 5.0, 10.0, 30.0],
)

llm_api_errors_total = Counter(
    "llm_api_errors_total",
    "Total number of LLM API errors",
    ["provider", "error_type"],
)

llm_tokens_used_total = Counter(
    "llm_tokens_used_total",
    "Total number of tokens used in LLM calls",
    ["provider", "model", "token_type"],
)

# Search Metrics
search_operations_total = Counter(
    "search_operations_total",
    "Total number of search operations",
    ["search_type", "backend"],
)

search_duration_seconds = Histogram(
    "search_duration_seconds",
    "Time taken for search operations",
    ["search_type", "backend"],
    buckets=[0.01, 0.05, 0.1, 0.25, 0.5, 1.0, 2.5, 5.0],
)

search_results_count = Histogram(
    "search_results_count",
    "Number of search results returned",
    ["search_type", "backend"],
    buckets=[1, 5, 10, 20, 50, 100],
)

# Query Processing Metrics
query_processing_duration_seconds = Histogram(
    "query_processing_duration_seconds",
    "Total time taken to process a query end-to-end",
    buckets=[0.5, 1.0, 2.5, 5.0, 10.0, 30.0, 60.0],
)

query_success_total = Counter(
    "query_success_total",
    "Total number of successful queries",
)

query_errors_total = Counter(
    "query_errors_total",
    "Total number of failed queries",
    ["error_type"],
)

# Workflow Metrics
workflow_step_duration_seconds = Histogram(
    "workflow_step_duration_seconds",
    "Time taken for each workflow step",
    ["step_name"],
    buckets=[0.1, 0.25, 0.5, 1.0, 2.5, 5.0, 10.0],
)

workflow_step_errors_total = Counter(
    "workflow_step_errors_total",
    "Total number of workflow step errors",
    ["step_name", "error_type"],
)

# Connector Health Metrics
connector_operations_total = Counter(
    "connector_operations_total",
    "Total number of connector operations",
    ["connector", "operation"],
)

connector_errors_total = Counter(
    "connector_errors_total",
    "Total number of connector errors",
    ["connector", "error_type"],
)

connector_duration_seconds = Histogram(
    "connector_duration_seconds",
    "Time taken for connector operations",
    ["connector", "operation"],
    buckets=[0.001, 0.005, 0.01, 0.05, 0.1, 0.5, 1.0, 5.0],
)

