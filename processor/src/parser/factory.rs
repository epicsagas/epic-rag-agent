use crate::models::{FileType, ProcessorError, Result};
use crate::parser::{DocxParser, FileParser, PdfParser, TextParser};
use std::path::Path;
use std::sync::Arc;

pub struct ParserFactory;

impl ParserFactory {
    /// Get appropriate parser for the given file
    pub fn get_parser(file_path: &Path) -> Result<Arc<dyn FileParser>> {
        let file_type = FileType::from_filename(
            file_path
                .file_name()
                .and_then(|n| n.to_str())
                .ok_or_else(|| ProcessorError::InvalidRequest("Invalid filename".to_string()))?,
        )
        .ok_or_else(|| {
            ProcessorError::UnsupportedFileType(format!(
                "Unsupported file type: {}",
                file_path.display()
            ))
        })?;

        Ok(Self::get_parser_for_type(file_type))
    }

    /// Get parser for specific file type
    pub fn get_parser_for_type(file_type: FileType) -> Arc<dyn FileParser> {
        match file_type {
            FileType::Pdf => Arc::new(PdfParser::new()),
            FileType::Docx => Arc::new(DocxParser::new()),
            FileType::Text | FileType::Markdown => Arc::new(TextParser::new()),
        }
    }

    /// Check if file type is supported
    pub fn is_supported(file_path: &Path) -> bool {
        file_path
            .file_name()
            .and_then(|n| n.to_str())
            .and_then(FileType::from_filename)
            .is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_get_parser_pdf() {
        let path = PathBuf::from("document.pdf");
        let result = ParserFactory::get_parser(&path);
        assert!(result.is_ok());
        let parser = result.unwrap();
        assert!(parser.supported_formats().contains(&"pdf"));
    }

    #[test]
    fn test_get_parser_docx() {
        let path = PathBuf::from("document.docx");
        let result = ParserFactory::get_parser(&path);
        assert!(result.is_ok());
        let parser = result.unwrap();
        assert!(parser.supported_formats().contains(&"docx"));
    }

    #[test]
    fn test_get_parser_text() {
        let path = PathBuf::from("document.txt");
        let result = ParserFactory::get_parser(&path);
        assert!(result.is_ok());
        let parser = result.unwrap();
        assert!(parser.supported_formats().contains(&"txt"));
    }

    #[test]
    fn test_get_parser_markdown() {
        let path = PathBuf::from("readme.md");
        let result = ParserFactory::get_parser(&path);
        assert!(result.is_ok());
        let parser = result.unwrap();
        assert!(parser.supported_formats().contains(&"md"));
    }

    #[test]
    fn test_unsupported_file() {
        let path = PathBuf::from("image.jpg");
        let result = ParserFactory::get_parser(&path);
        assert!(result.is_err());
    }

    #[test]
    fn test_is_supported() {
        assert!(ParserFactory::is_supported(&PathBuf::from("doc.pdf")));
        assert!(ParserFactory::is_supported(&PathBuf::from("doc.docx")));
        assert!(ParserFactory::is_supported(&PathBuf::from("doc.txt")));
        assert!(ParserFactory::is_supported(&PathBuf::from("doc.md")));
        assert!(!ParserFactory::is_supported(&PathBuf::from("image.jpg")));
    }
}
