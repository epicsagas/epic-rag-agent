// File parsing module

pub mod docx;
pub mod factory;
pub mod pdf;
pub mod text;

use crate::models::{Document, Result};
use async_trait::async_trait;
use std::path::Path;

pub use docx::DocxParser;
pub use factory::ParserFactory;
pub use pdf::PdfParser;
pub use text::TextParser;

#[async_trait]
pub trait FileParser: Send + Sync {
    async fn parse(&self, file_path: &Path) -> Result<Document>;
    fn supported_formats(&self) -> Vec<&str>;
}
