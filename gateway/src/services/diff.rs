// ============================================================================
// Phase 7.6: Diff Generation Service
// ============================================================================
// Module: Text Diff Generation
// Description: Generates unified, split, and inline diffs between document versions

use crate::models::{ChangeType, DiffChange, DiffSummary, DiffType, VersionDiff};
use similar::{ChangeTag, TextDiff};
use uuid::Uuid;

// ============================================================================
// Diff Service
// ============================================================================

pub struct DiffService;

impl DiffService {
    /// Generate diff between two text versions
    pub fn generate_diff(
        document_id: Uuid,
        from_version: i32,
        to_version: i32,
        from_content: &str,
        to_content: &str,
        diff_type: DiffType,
    ) -> VersionDiff {
        let changes = match diff_type {
            DiffType::Unified => Self::generate_unified_diff(from_content, to_content),
            DiffType::Split => Self::generate_split_diff(from_content, to_content),
            DiffType::Inline => Self::generate_inline_diff(from_content, to_content),
        };

        let summary = DiffSummary::from_changes(&changes);

        VersionDiff {
            document_id,
            from_version,
            to_version,
            diff_type,
            changes,
            summary,
        }
    }

    /// Generate unified diff (traditional diff format)
    fn generate_unified_diff(from_content: &str, to_content: &str) -> Vec<DiffChange> {
        let diff = TextDiff::from_lines(from_content, to_content);
        let mut changes = Vec::new();
        let mut line_number = 0;

        for change in diff.iter_all_changes() {
            line_number += 1;

            let change_type = match change.tag() {
                ChangeTag::Insert => ChangeType::Addition,
                ChangeTag::Delete => ChangeType::Deletion,
                ChangeTag::Equal => ChangeType::Context,
            };

            let content = change.value().to_string();

            changes.push(DiffChange {
                change_type,
                line_number: Some(line_number),
                content,
            });
        }

        changes
    }

    /// Generate split diff (side-by-side comparison)
    /// Using unified diff format with context for now
    fn generate_split_diff(from_content: &str, to_content: &str) -> Vec<DiffChange> {
        // For now, use unified diff as split diff
        // TODO: Implement proper split diff with side-by-side layout
        Self::generate_unified_diff(from_content, to_content)
    }

    /// Generate inline diff (inline markup)
    fn generate_inline_diff(from_content: &str, to_content: &str) -> Vec<DiffChange> {
        let diff = TextDiff::from_words(from_content, to_content);
        let mut changes = Vec::new();

        for change in diff.iter_all_changes() {
            let change_type = match change.tag() {
                ChangeTag::Insert => ChangeType::Addition,
                ChangeTag::Delete => ChangeType::Deletion,
                ChangeTag::Equal => ChangeType::Context,
            };

            changes.push(DiffChange {
                change_type,
                line_number: None, // Word-level diff doesn't have line numbers
                content: change.value().to_string(),
            });
        }

        changes
    }

    /// Generate a human-readable summary
    pub fn generate_summary_text(summary: &DiffSummary) -> String {
        if !summary.has_changes() {
            return "No changes detected".to_string();
        }

        let mut parts = Vec::new();

        if summary.additions > 0 {
            parts.push(format!("{} additions", summary.additions));
        }
        if summary.deletions > 0 {
            parts.push(format!("{} deletions", summary.deletions));
        }
        if summary.modifications > 0 {
            parts.push(format!("{} modifications", summary.modifications));
        }

        format!(
            "{} (total: {} changes)",
            parts.join(", "),
            summary.total_changes
        )
    }

    /// Check if two contents are identical
    pub fn are_identical(content1: &str, content2: &str) -> bool {
        content1 == content2
    }

    /// Calculate similarity percentage (0.0 to 1.0)
    pub fn calculate_similarity(content1: &str, content2: &str) -> f32 {
        let diff = TextDiff::from_lines(content1, content2);
        let total_lines = content1.lines().count().max(content2.lines().count());

        if total_lines == 0 {
            return 1.0; // Both empty
        }

        let mut unchanged_lines = 0;
        for change in diff.iter_all_changes() {
            if change.tag() == ChangeTag::Equal {
                unchanged_lines += 1;
            }
        }

        unchanged_lines as f32 / total_lines as f32
    }
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_unified_diff() {
        let from = "Line 1\nLine 2\nLine 3\n";
        let to = "Line 1\nLine 2 Modified\nLine 3\n";

        let changes = DiffService::generate_unified_diff(from, to);

        assert!(!changes.is_empty());
        assert!(changes
            .iter()
            .any(|c| matches!(c.change_type, ChangeType::Deletion)));
        assert!(changes
            .iter()
            .any(|c| matches!(c.change_type, ChangeType::Addition)));
    }

    #[test]
    fn test_identical_content() {
        let content = "Same content";
        assert!(DiffService::are_identical(content, content));
    }

    #[test]
    fn test_different_content() {
        let content1 = "Content A";
        let content2 = "Content B";
        assert!(!DiffService::are_identical(content1, content2));
    }

    #[test]
    fn test_similarity_identical() {
        let content = "Same content\nAnother line\n";
        let similarity = DiffService::calculate_similarity(content, content);
        assert_eq!(similarity, 1.0);
    }

    #[test]
    fn test_similarity_different() {
        let content1 = "Line 1\nLine 2\nLine 3\n";
        let content2 = "Line 1\nModified Line\nLine 3\n";
        let similarity = DiffService::calculate_similarity(content1, content2);

        // Should be between 0 and 1, and not perfect
        assert!(similarity > 0.0 && similarity < 1.0);
    }

    #[test]
    fn test_summary_text() {
        let summary = DiffSummary {
            additions: 5,
            deletions: 3,
            modifications: 2,
            total_changes: 10,
        };

        let text = DiffService::generate_summary_text(&summary);
        assert!(text.contains("5 additions"));
        assert!(text.contains("3 deletions"));
        assert!(text.contains("2 modifications"));
        assert!(text.contains("10 changes"));
    }

    #[test]
    fn test_summary_text_no_changes() {
        let summary = DiffSummary {
            additions: 0,
            deletions: 0,
            modifications: 0,
            total_changes: 0,
        };

        let text = DiffService::generate_summary_text(&summary);
        assert_eq!(text, "No changes detected");
    }
}
