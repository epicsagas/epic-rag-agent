// ============================================================================
// Phase 7.6: Document Versioning Models
// ============================================================================
// Module: Document Version Models & DTOs
// Description: Data structures for version tracking, diff generation, and audit trail

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

// ============================================================================
// Database Models
// ============================================================================

/// Complete document version record from database
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct DocumentVersion {
    pub id: Uuid,
    pub document_id: Uuid,
    pub version_number: i32,
    pub content: String,
    pub content_hash: String,
    pub author_id: Option<Uuid>,
    pub change_summary: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// Document version with author details (from view)
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct DocumentVersionWithAuthor {
    pub id: Uuid,
    pub document_id: Uuid,
    pub version_number: i32,
    pub content_hash: String,
    pub change_summary: Option<String>,
    pub created_at: DateTime<Utc>,
    pub author_id: Option<Uuid>,
    pub author_email: Option<String>,
    pub author_name: Option<String>,
    pub filename: String,
    pub title: Option<String>,
    pub content_size: i64,
}

/// Minimal version info for listings (without content)
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct DocumentVersionSummary {
    pub id: Uuid,
    pub document_id: Uuid,
    pub version_number: i32,
    pub content_hash: String,
    pub change_summary: Option<String>,
    pub created_at: DateTime<Utc>,
    pub author_email: Option<String>,
    pub content_size: i64,
}

// ============================================================================
// Request DTOs
// ============================================================================

/// Request to create a new document version
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateVersionRequest {
    pub content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub change_summary: Option<String>,
}

/// Request to compare two versions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionDiffRequest {
    pub from_version: i32,
    pub to_version: i32,
}

/// Request to rollback to a previous version
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionRollbackRequest {
    pub target_version: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub change_summary: Option<String>,
}

// ============================================================================
// Response DTOs
// ============================================================================

/// Response with version list
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionListResponse {
    pub document_id: Uuid,
    pub versions: Vec<DocumentVersionSummary>,
    pub total_count: usize,
}

/// Response with single version details
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionDetailResponse {
    pub version: DocumentVersion,
    pub author_email: Option<String>,
    pub filename: String,
}

/// Diff between two versions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionDiff {
    pub document_id: Uuid,
    pub from_version: i32,
    pub to_version: i32,
    pub diff_type: DiffType,
    pub changes: Vec<DiffChange>,
    pub summary: DiffSummary,
}

/// Type of diff format
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DiffType {
    Unified, // Traditional unified diff
    Split,   // Side-by-side comparison
    Inline,  // Inline with markup
}

/// Single change in diff
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiffChange {
    pub change_type: ChangeType,
    pub line_number: Option<usize>,
    pub content: String,
}

/// Type of change
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ChangeType {
    Addition,
    Deletion,
    Modification,
    Context, // Unchanged context lines
}

/// Summary statistics for diff
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiffSummary {
    pub additions: usize,
    pub deletions: usize,
    pub modifications: usize,
    pub total_changes: usize,
}

/// Response after creating or rolling back version
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionActionResponse {
    pub version: DocumentVersion,
    pub message: String,
}

// ============================================================================
// Utility Functions
// ============================================================================

impl DocumentVersion {
    /// Calculate SHA256 hash of content
    pub fn calculate_content_hash(content: &str) -> String {
        use sha2::{Digest, Sha256};
        let mut hasher = Sha256::new();
        hasher.update(content.as_bytes());
        format!("{:x}", hasher.finalize())
    }

    /// Check if content has changed from this version
    pub fn has_content_changed(&self, new_content: &str) -> bool {
        let new_hash = Self::calculate_content_hash(new_content);
        self.content_hash != new_hash
    }
}

impl DiffSummary {
    /// Create summary from changes
    pub fn from_changes(changes: &[DiffChange]) -> Self {
        let additions = changes
            .iter()
            .filter(|c| matches!(c.change_type, ChangeType::Addition))
            .count();
        let deletions = changes
            .iter()
            .filter(|c| matches!(c.change_type, ChangeType::Deletion))
            .count();
        let modifications = changes
            .iter()
            .filter(|c| matches!(c.change_type, ChangeType::Modification))
            .count();

        Self {
            additions,
            deletions,
            modifications,
            total_changes: additions + deletions + modifications,
        }
    }

    /// Check if there are any changes
    pub fn has_changes(&self) -> bool {
        self.total_changes > 0
    }
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_content_hash_calculation() {
        let content = "Hello, World!";
        let hash = DocumentVersion::calculate_content_hash(content);

        // SHA256 of "Hello, World!"
        assert_eq!(
            hash,
            "dffd6021bb2bd5b0af676290809ec3a53191dd81c7f70a4b28688a362182986f"
        );
    }

    #[test]
    fn test_content_hash_consistency() {
        let content = "Test content";
        let hash1 = DocumentVersion::calculate_content_hash(content);
        let hash2 = DocumentVersion::calculate_content_hash(content);

        assert_eq!(hash1, hash2);
    }

    #[test]
    fn test_diff_summary_from_changes() {
        let changes = vec![
            DiffChange {
                change_type: ChangeType::Addition,
                line_number: Some(1),
                content: "Added line".to_string(),
            },
            DiffChange {
                change_type: ChangeType::Deletion,
                line_number: Some(2),
                content: "Deleted line".to_string(),
            },
            DiffChange {
                change_type: ChangeType::Context,
                line_number: Some(3),
                content: "Context line".to_string(),
            },
        ];

        let summary = DiffSummary::from_changes(&changes);

        assert_eq!(summary.additions, 1);
        assert_eq!(summary.deletions, 1);
        assert_eq!(summary.modifications, 0);
        assert_eq!(summary.total_changes, 2);
        assert!(summary.has_changes());
    }
}
