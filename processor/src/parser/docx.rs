use crate::models::{Document, FileType, ProcessorError, Result};
use crate::parser::FileParser;
use async_trait::async_trait;
use docx_rs::*;
use std::path::Path;
use tokio::fs;

pub struct DocxParser;

impl DocxParser {
    pub fn new() -> Self {
        Self
    }

    /// Extract text from DOCX document elements
    fn extract_text_from_docx(&self, docx: &Docx) -> String {
        let mut text = String::new();

        for child in &docx.document.children {
            match child {
                DocumentChild::Paragraph(para) => {
                    let para_text = self.extract_paragraph_text(para);
                    if !para_text.is_empty() {
                        text.push_str(&para_text);
                        text.push('\n');
                    }
                }
                DocumentChild::Table(table) => {
                    let table_text = self.extract_table_text(table);
                    if !table_text.is_empty() {
                        text.push_str(&table_text);
                        text.push('\n');
                    }
                }
                _ => {}
            }
        }

        text
    }

    /// Extract text from paragraph
    fn extract_paragraph_text(&self, para: &Paragraph) -> String {
        let mut text = String::new();

        for child in &para.children {
            match child {
                ParagraphChild::Run(run) => {
                    for run_child in &run.children {
                        if let RunChild::Text(t) = run_child {
                            text.push_str(&t.text);
                        }
                    }
                }
                _ => {}
            }
        }

        text
    }

    /// Extract text from table
    fn extract_table_text(&self, table: &Table) -> String {
        let mut text = String::new();

        for row in &table.rows {
            for cell in &row.cells {
                for child in &cell.children {
                    if let TableCellContent::Paragraph(para) = child {
                        let cell_text = self.extract_paragraph_text(para);
                        if !cell_text.is_empty() {
                            text.push_str(&cell_text);
                            text.push('\t');
                        }
                    }
                }
            }
            text.push('\n');
        }

        text
    }

    /// Extract metadata from DOCX
    fn extract_metadata(&self, _docx: &Docx) -> (Option<String>, Option<String>) {
        // Note: docx-rs doesn't provide easy access to core properties yet
        // This would require parsing the core.xml file directly
        (None, None)
    }
}

#[async_trait]
impl FileParser for DocxParser {
    async fn parse(&self, file_path: &Path) -> Result<Document> {
        // Read file contents
        let bytes = fs::read(file_path)
            .await
            .map_err(|e| ProcessorError::ParsingError(format!("Failed to read DOCX: {}", e)))?;

        // Parse DOCX
        let docx = read_docx(&bytes).map_err(|e| {
            ProcessorError::ParsingError(format!("Failed to parse DOCX: {}", e))
        })?;

        // Extract text content
        let content = self.extract_text_from_docx(&docx);

        if content.trim().is_empty() {
            return Err(ProcessorError::ParsingError(
                "No text content found in DOCX".to_string(),
            ));
        }

        // Extract metadata
        let (title, author) = self.extract_metadata(&docx);

        // Get filename
        let filename = file_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown.docx")
            .to_string();

        // Create document
        let mut doc = Document::new(filename, content, FileType::Docx);
        doc.metadata.title = title;
        doc.metadata.author = author;

        Ok(doc)
    }

    fn supported_formats(&self) -> Vec<&str> {
        vec!["docx"]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_supported_formats() {
        let parser = DocxParser::new();
        let formats = parser.supported_formats();
        assert_eq!(formats, vec!["docx"]);
    }

    // Note: DOCX parsing tests require actual DOCX files
    // Integration tests with sample documents should be added separately
}
