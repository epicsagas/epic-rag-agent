// File parsing module
// TODO: Implement parsers for PDF, DOCX, TXT, MD

pub mod factory;

use crate::models::{Document, Result};
use async_trait::async_trait;
use std::path::Path;

#[async_trait]
pub trait FileParser: Send + Sync {
    async fn parse(&self, file_path: &Path) -> Result<Document>;
    fn supported_formats(&self) -> Vec<&str>;
}
