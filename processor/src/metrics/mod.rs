use lazy_static::lazy_static;
use prometheus::{
    register_counter_vec, register_gauge, register_gauge_vec, register_histogram_vec, CounterVec,
    Gauge, GaugeVec, HistogramVec,
};

lazy_static! {
    // Document Processing Metrics
    pub static ref DOCUMENTS_PROCESSED_TOTAL: CounterVec = register_counter_vec!(
        "documents_processed_total",
        "Total number of documents processed successfully",
        &["file_type"]
    )
    .expect("Failed to create documents_processed_total metric");

    pub static ref DOCUMENTS_FAILED_TOTAL: CounterVec = register_counter_vec!(
        "documents_failed_total",
        "Total number of documents that failed processing",
        &["file_type", "error_type"]
    )
    .expect("Failed to create documents_failed_total metric");

    pub static ref DOCUMENT_PROCESSING_DURATION_SECONDS: HistogramVec = register_histogram_vec!(
        "document_processing_duration_seconds",
        "Time taken to process a document",
        &["file_type"],
        vec![0.1, 0.5, 1.0, 2.5, 5.0, 10.0, 30.0, 60.0, 120.0, 300.0]
    )
    .expect("Failed to create document_processing_duration_seconds metric");

    // Chunking Metrics
    pub static ref CHUNKS_GENERATED_TOTAL: CounterVec = register_counter_vec!(
        "chunks_generated_total",
        "Total number of chunks generated",
        &["strategy"]
    )
    .expect("Failed to create chunks_generated_total metric");

    pub static ref CHUNKS_PER_DOCUMENT: GaugeVec = register_gauge_vec!(
        "chunks_per_document",
        "Number of chunks per document",
        &["file_type"]
    )
    .expect("Failed to create chunks_per_document metric");

    // Embedding Metrics
    pub static ref EMBEDDINGS_GENERATED_TOTAL: CounterVec = register_counter_vec!(
        "embeddings_generated_total",
        "Total number of embeddings generated",
        &["model"]
    )
    .expect("Failed to create embeddings_generated_total metric");

    pub static ref EMBEDDING_GENERATION_DURATION_SECONDS: HistogramVec = register_histogram_vec!(
        "embedding_generation_duration_seconds",
        "Time taken to generate embeddings",
        &["model"],
        vec![0.01, 0.05, 0.1, 0.25, 0.5, 1.0, 2.5, 5.0, 10.0]
    )
    .expect("Failed to create embedding_generation_duration_seconds metric");

    // Queue Metrics
    pub static ref PROCESSING_JOBS_ACTIVE: Gauge = register_gauge!(
        "processing_jobs_active",
        "Number of active processing jobs"
    )
    .expect("Failed to create processing_jobs_active metric");

    pub static ref DOCUMENTS_PENDING: Gauge = register_gauge!(
        "documents_pending",
        "Number of documents pending in queue"
    )
    .expect("Failed to create documents_pending metric");

    // Storage Metrics
    pub static ref STORAGE_OPERATIONS_TOTAL: CounterVec = register_counter_vec!(
        "storage_operations_total",
        "Total number of storage operations",
        &["backend", "operation"]
    )
    .expect("Failed to create storage_operations_total metric");

    pub static ref STORAGE_OPERATION_DURATION_SECONDS: HistogramVec = register_histogram_vec!(
        "storage_operation_duration_seconds",
        "Time taken for storage operations",
        &["backend", "operation"],
        vec![0.001, 0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1.0, 2.5, 5.0]
    )
    .expect("Failed to create storage_operation_duration_seconds metric");

    pub static ref STORAGE_ERRORS_TOTAL: CounterVec = register_counter_vec!(
        "storage_errors_total",
        "Total number of storage errors",
        &["backend", "operation", "error_type"]
    )
    .expect("Failed to create storage_errors_total metric");

    // OpenAI API Metrics
    pub static ref OPENAI_API_CALLS_TOTAL: CounterVec = register_counter_vec!(
        "openai_api_calls_total",
        "Total number of OpenAI API calls",
        &["endpoint", "model"]
    )
    .expect("Failed to create openai_api_calls_total metric");

    pub static ref OPENAI_API_ERRORS_TOTAL: CounterVec = register_counter_vec!(
        "openai_api_errors_total",
        "Total number of OpenAI API errors",
        &["endpoint", "error_type"]
    )
    .expect("Failed to create openai_api_errors_total metric");

    pub static ref OPENAI_API_DURATION_SECONDS: HistogramVec = register_histogram_vec!(
        "openai_api_duration_seconds",
        "Time taken for OpenAI API calls",
        &["endpoint", "model"],
        vec![0.1, 0.25, 0.5, 1.0, 2.5, 5.0, 10.0, 30.0]
    )
    .expect("Failed to create openai_api_duration_seconds metric");

    // Token Usage Metrics
    pub static ref TOKENS_PROCESSED_TOTAL: CounterVec = register_counter_vec!(
        "tokens_processed_total",
        "Total number of tokens processed",
        &["operation"]
    )
    .expect("Failed to create tokens_processed_total metric");
}

/// Helper struct for timing operations and recording metrics
pub struct MetricsTimer {
    start: std::time::Instant,
}

impl MetricsTimer {
    pub fn new() -> Self {
        Self {
            start: std::time::Instant::now(),
        }
    }

    pub fn observe_duration(&self) -> f64 {
        self.start.elapsed().as_secs_f64()
    }
}

impl Default for MetricsTimer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_metrics_timer() {
        let timer = MetricsTimer::new();
        std::thread::sleep(std::time::Duration::from_millis(100));
        let duration = timer.observe_duration();
        assert!(duration >= 0.1);
    }
}

