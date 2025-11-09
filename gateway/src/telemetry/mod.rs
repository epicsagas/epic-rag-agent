/// OpenTelemetry telemetry module for distributed tracing
pub mod tracer;

pub use tracer::{init_tracer, shutdown_tracer};
