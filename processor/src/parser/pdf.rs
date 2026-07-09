use crate::models::{Document, FileType, ProcessorError, Result};
use crate::parser::FileParser;
use async_trait::async_trait;
use lopdf::Document as PdfDocument;
use std::path::Path;

pub struct PdfParser;

impl Default for PdfParser {
    fn default() -> Self {
        Self::new()
    }
}

impl PdfParser {
    pub fn new() -> Self {
        Self
    }

    /// Extract text from PDF document
    fn extract_text(&self, pdf: &PdfDocument) -> Result<String> {
        let mut text = String::new();

        // Iterate through pages
        let pages = pdf.get_pages();
        for (page_num, _) in pages.iter() {
            match pdf.extract_text(&[*page_num]) {
                Ok(page_text) => {
                    text.push_str(&page_text);
                    text.push('\n');
                }
                Err(e) => {
                    tracing::warn!("Failed to extract text from page {}: {}", page_num, e);
                }
            }
        }

        if text.trim().is_empty() {
            return Err(ProcessorError::ParsingError(
                "No text content found in PDF".to_string(),
            ));
        }

        Ok(text)
    }

    /// Extract metadata from PDF
    fn extract_metadata(&self, pdf: &PdfDocument) -> (Option<String>, Option<String>) {
        let mut title = None;
        let mut author = None;

        if let Ok(info) = pdf.trailer.get(b"Info") {
            if let Ok(info_dict) = info.as_dict() {
                // Extract title
                if let Ok(title_obj) = info_dict.get(b"Title") {
                    if let Ok(title_str) = title_obj.as_str() {
                        title = Some(String::from_utf8_lossy(title_str).to_string());
                    }
                }

                // Extract author
                if let Ok(author_obj) = info_dict.get(b"Author") {
                    if let Ok(author_str) = author_obj.as_str() {
                        author = Some(String::from_utf8_lossy(author_str).to_string());
                    }
                }
            }
        }

        (title, author)
    }
}

#[async_trait]
impl FileParser for PdfParser {
    async fn parse(&self, file_path: &Path) -> Result<Document> {
        // Load PDF document
        let pdf = PdfDocument::load(file_path)
            .map_err(|e| ProcessorError::ParsingError(format!("Failed to load PDF: {}", e)))?;

        // Extract text content
        let content = self.extract_text(&pdf)?;

        // Extract metadata
        let (title, author) = self.extract_metadata(&pdf);

        // Get filename
        let filename = file_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown.pdf")
            .to_string();

        // Create document
        let mut doc = Document::new(filename, content, FileType::Pdf);
        doc.metadata.title = title;
        doc.metadata.author = author;

        Ok(doc)
    }

    fn supported_formats(&self) -> Vec<&str> {
        vec!["pdf"]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_supported_formats() {
        let parser = PdfParser::new();
        let formats = parser.supported_formats();
        assert_eq!(formats, vec!["pdf"]);
    }

    // Note: PDF parsing tests require actual PDF files
    // Integration tests with sample PDFs should be added separately
}
