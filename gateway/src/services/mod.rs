// ============================================================================
// Services Module
// ============================================================================
// Module: Business Logic Services
// Description: Service layer for application logic

pub mod diff;
pub mod version_service;

pub use diff::DiffService;
pub use version_service::VersionService;
