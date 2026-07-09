use crate::models::{Document, FileType, ProcessorError, Result};
use crate::parser::FileParser;
use async_trait::async_trait;
use encoding_rs::{Encoding, UTF_8};
use std::path::Path;
use tokio::fs;

pub struct TextParser;

impl Default for TextParser {
    fn default() -> Self {
        Self::new()
    }
}

impl TextParser {
    pub fn new() -> Self {
        Self
    }

    /// Detect encoding and convert to UTF-8
    fn decode_content(&self, bytes: &[u8]) -> Result<String> {
        // Try UTF-8 first
        if let Ok(text) = std::str::from_utf8(bytes) {
            return Ok(text.to_string());
        }

        // Detect encoding
        let (encoding, _bom_length) = Encoding::for_bom(bytes).unwrap_or((UTF_8, 0));

        let (decoded, _, had_errors) = encoding.decode(bytes);

        if had_errors {
            tracing::warn!("Encoding errors detected during text parsing");
        }

        Ok(decoded.into_owned())
    }

    /// Determine file type from extension
    fn detect_file_type(&self, filename: &str) -> FileType {
        if filename.ends_with(".md") || filename.ends_with(".markdown") {
            FileType::Markdown
        } else {
            FileType::Text
        }
    }
}

#[async_trait]
impl FileParser for TextParser {
    async fn parse(&self, file_path: &Path) -> Result<Document> {
        // Read file contents
        let bytes = fs::read(file_path)
            .await
            .map_err(|e| ProcessorError::ParsingError(format!("Failed to read file: {}", e)))?;

        // Decode content
        let content = self.decode_content(&bytes)?;

        // Get filename
        let filename = file_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown.txt")
            .to_string();

        // Detect file type
        let file_type = self.detect_file_type(&filename);

        // Create document
        let mut doc = Document::new(filename, content, file_type);

        // Extract title from first line if Markdown
        if file_type == FileType::Markdown {
            if let Some(first_line) = doc.content.lines().next() {
                if first_line.starts_with('#') {
                    doc.metadata.title =
                        Some(first_line.trim_start_matches('#').trim().to_string());
                }
            }
        }

        Ok(doc)
    }

    fn supported_formats(&self) -> Vec<&str> {
        vec!["txt", "md", "markdown"]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[tokio::test]
    async fn test_parse_simple_text() {
        let parser = TextParser::new();

        // Create temp file
        let mut temp_file = NamedTempFile::new().unwrap();
        writeln!(temp_file, "Hello, world!").unwrap();
        writeln!(temp_file, "This is a test.").unwrap();

        let result = parser.parse(temp_file.path()).await;
        assert!(result.is_ok());

        let doc = result.unwrap();
        assert!(doc.content.contains("Hello, world!"));
        assert!(doc.content.contains("This is a test."));
        assert_eq!(doc.file_type, FileType::Text);
    }

    #[tokio::test]
    async fn test_parse_markdown() {
        let parser = TextParser::new();

        // Create temp markdown file
        let mut temp_file = NamedTempFile::new().unwrap();
        let temp_path = temp_file.path().with_extension("md");

        writeln!(temp_file, "# Test Document").unwrap();
        writeln!(temp_file, "This is **markdown** content.").unwrap();

        // Rename to .md extension
        std::fs::rename(temp_file.path(), &temp_path).unwrap();

        let result = parser.parse(&temp_path).await;
        assert!(result.is_ok());

        let doc = result.unwrap();
        assert_eq!(doc.file_type, FileType::Markdown);
        assert_eq!(doc.metadata.title, Some("Test Document".to_string()));
        assert!(doc.content.contains("markdown"));

        // Cleanup
        std::fs::remove_file(&temp_path).ok();
    }

    #[test]
    fn test_supported_formats() {
        let parser = TextParser::new();
        let formats = parser.supported_formats();
        assert!(formats.contains(&"txt"));
        assert!(formats.contains(&"md"));
        assert!(formats.contains(&"markdown"));
    }

    #[test]
    fn test_decode_utf8() {
        let parser = TextParser::new();
        let text = "Hello, world!";
        let bytes = text.as_bytes();

        let result = parser.decode_content(bytes);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), text);
    }
}
