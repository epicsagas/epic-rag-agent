// REST API module

pub mod handlers;
pub mod routes;
pub mod schemas;

pub use handlers::AppState;
pub use routes::create_router;
pub use schemas::{
    DeleteResponse, ErrorResponse, HealthResponse, IngestRequest, IngestResponse,
    JobStatusResponse,
};
