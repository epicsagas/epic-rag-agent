"""OpenTelemetry tracer initialization and configuration."""

import logging
import os
from typing import Optional

from opentelemetry import trace
from opentelemetry.exporter.otlp.proto.grpc.trace_exporter import OTLPSpanExporter
from opentelemetry.instrumentation.fastapi import FastAPIInstrumentor
from opentelemetry.instrumentation.httpx import HTTPXClientInstrumentor
from opentelemetry.sdk.resources import Resource
from opentelemetry.sdk.trace import TracerProvider
from opentelemetry.sdk.trace.export import BatchSpanProcessor

logger = logging.getLogger(__name__)


def init_telemetry(app: Optional[any] = None) -> None:
    """
    Initialize OpenTelemetry tracing with OTLP exporter.

    Reads configuration from environment variables:
    - OTEL_SERVICE_NAME: Service name (default: "epic-rag-agent")
    - OTEL_EXPORTER_OTLP_ENDPOINT: OTLP endpoint (default: "http://localhost:4317")
    - OTEL_TRACES_SAMPLER: Sampling strategy (default: "always_on")

    Args:
        app: Optional FastAPI app instance for automatic instrumentation
    """
    service_name = os.getenv("OTEL_SERVICE_NAME", "epic-rag-agent")
    otlp_endpoint = os.getenv("OTEL_EXPORTER_OTLP_ENDPOINT", "http://localhost:4317")

    logger.info(f"Initializing OpenTelemetry: service={service_name}, endpoint={otlp_endpoint}")

    # Create resource with service information
    resource = Resource.create(
        {
            "service.name": service_name,
            "service.version": "0.1.0",
            "deployment.environment": os.getenv("ENVIRONMENT", "development"),
        }
    )

    # Create OTLP exporter
    otlp_exporter = OTLPSpanExporter(endpoint=otlp_endpoint, insecure=True)

    # Create tracer provider with batch span processor
    tracer_provider = TracerProvider(resource=resource)
    span_processor = BatchSpanProcessor(otlp_exporter)
    tracer_provider.add_span_processor(span_processor)

    # Set global tracer provider
    trace.set_tracer_provider(tracer_provider)

    # Auto-instrument FastAPI if app provided
    if app is not None:
        FastAPIInstrumentor.instrument_app(app)
        logger.info("FastAPI instrumentation enabled")

    # Auto-instrument HTTPX client
    HTTPXClientInstrumentor().instrument()
    logger.info("HTTPX client instrumentation enabled")

    logger.info("OpenTelemetry initialized successfully")


def shutdown_telemetry() -> None:
    """Shutdown telemetry and flush remaining spans."""
    logger.info("Shutting down OpenTelemetry")

    # Get tracer provider and shutdown
    tracer_provider = trace.get_tracer_provider()
    if hasattr(tracer_provider, "shutdown"):
        tracer_provider.shutdown()

    logger.info("OpenTelemetry shutdown complete")


def get_tracer(name: str = __name__) -> trace.Tracer:
    """
    Get a tracer instance.

    Args:
        name: Tracer name (default: current module)

    Returns:
        Tracer instance
    """
    return trace.get_tracer(name)
