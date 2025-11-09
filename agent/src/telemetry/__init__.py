"""OpenTelemetry telemetry initialization for distributed tracing."""

from .tracer import init_telemetry, shutdown_telemetry

__all__ = ["init_telemetry", "shutdown_telemetry"]
