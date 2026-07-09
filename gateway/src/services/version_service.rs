// ============================================================================
// Phase 7.6: Document Version Service
// ============================================================================
// Module: Version Management Service
// Description: CRUD operations for document versions with PostgreSQL

use crate::models::{
    AppError, CreateVersionRequest, DiffType, DocumentVersion, DocumentVersionSummary,
    DocumentVersionWithAuthor, Result, VersionActionResponse, VersionDetailResponse, VersionDiff,
    VersionDiffRequest, VersionListResponse, VersionRollbackRequest,
};
use crate::services::diff::DiffService;
use sqlx::PgPool;
use uuid::Uuid;

// ============================================================================
// Version Service
// ============================================================================

pub struct VersionService {
    pool: PgPool,
}

impl VersionService {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    // ========================================================================
    // Version CRUD Operations
    // ========================================================================

    /// Create a new version for a document
    pub async fn create_version(
        &self,
        document_id: Uuid,
        author_id: Option<Uuid>,
        request: CreateVersionRequest,
    ) -> Result<VersionActionResponse> {
        // Calculate content hash
        let content_hash = DocumentVersion::calculate_content_hash(&request.content);

        // Check if document exists
        let document_exists =
            sqlx::query_scalar::<_, bool>("SELECT EXISTS(SELECT 1 FROM documents WHERE id = $1)")
                .bind(document_id)
                .fetch_one(&self.pool)
                .await?;

        if !document_exists {
            return Err(AppError::NotFound(format!(
                "Document with id {} not found",
                document_id
            )));
        }

        // Check for duplicate content
        let latest_version = self.get_latest_version(document_id).await.ok();
        if let Some(latest) = latest_version {
            if latest.content_hash == content_hash {
                return Err(AppError::ValidationError(
                    "Content is identical to the latest version".to_string(),
                ));
            }
        }

        // Insert new version (version_number auto-increments via trigger)
        let version = sqlx::query_as::<_, DocumentVersion>(
            r#"
            INSERT INTO document_versions (document_id, content, content_hash, author_id, change_summary)
            VALUES ($1, $2, $3, $4, $5)
            RETURNING *
            "#
        )
        .bind(document_id)
        .bind(&request.content)
        .bind(&content_hash)
        .bind(author_id)
        .bind(&request.change_summary)
        .fetch_one(&self.pool)
        .await?;

        let version_number = version.version_number;
        Ok(VersionActionResponse {
            version,
            message: format!("Version {} created successfully", version_number),
        })
    }

    /// Get a specific version by document_id and version_number
    pub async fn get_version(
        &self,
        document_id: Uuid,
        version_number: i32,
    ) -> Result<VersionDetailResponse> {
        let version = sqlx::query_as::<_, DocumentVersion>(
            r#"
            SELECT * FROM document_versions
            WHERE document_id = $1 AND version_number = $2
            "#,
        )
        .bind(document_id)
        .bind(version_number)
        .fetch_optional(&self.pool)
        .await?
        .ok_or_else(|| {
            AppError::NotFound(format!(
                "Version {} not found for document {}",
                version_number, document_id
            ))
        })?;

        // Get author and document info
        let (author_email, filename): (Option<String>, String) = sqlx::query_as(
            r#"
            SELECT u.email, d.filename
            FROM documents d
            LEFT JOIN users u ON u.id = $1
            WHERE d.id = $2
            "#,
        )
        .bind(version.author_id)
        .bind(document_id)
        .fetch_one(&self.pool)
        .await?;

        Ok(VersionDetailResponse {
            version,
            author_email,
            filename,
        })
    }

    /// Get the latest version for a document
    pub async fn get_latest_version(&self, document_id: Uuid) -> Result<DocumentVersion> {
        sqlx::query_as::<_, DocumentVersion>(
            r#"
            SELECT * FROM document_versions
            WHERE document_id = $1
            ORDER BY version_number DESC
            LIMIT 1
            "#,
        )
        .bind(document_id)
        .fetch_optional(&self.pool)
        .await?
        .ok_or_else(|| {
            AppError::NotFound(format!("No versions found for document {}", document_id))
        })
    }

    /// List all versions for a document
    pub async fn list_versions(&self, document_id: Uuid) -> Result<VersionListResponse> {
        let versions = sqlx::query_as::<_, DocumentVersionSummary>(
            r#"
            SELECT
                dv.id,
                dv.document_id,
                dv.version_number,
                dv.content_hash,
                dv.change_summary,
                dv.created_at,
                u.email as author_email,
                LENGTH(dv.content) as content_size
            FROM document_versions dv
            LEFT JOIN users u ON dv.author_id = u.id
            WHERE dv.document_id = $1
            ORDER BY dv.version_number DESC
            "#,
        )
        .bind(document_id)
        .fetch_all(&self.pool)
        .await?;

        let total_count = versions.len();

        Ok(VersionListResponse {
            document_id,
            versions,
            total_count,
        })
    }

    /// List all versions with full details (from view)
    pub async fn list_versions_with_details(
        &self,
        document_id: Uuid,
    ) -> Result<Vec<DocumentVersionWithAuthor>> {
        let versions = sqlx::query_as::<_, DocumentVersionWithAuthor>(
            r#"
            SELECT * FROM document_version_history
            WHERE document_id = $1
            ORDER BY version_number DESC
            "#,
        )
        .bind(document_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(versions)
    }

    // ========================================================================
    // Diff Operations
    // ========================================================================

    /// Generate diff between two versions
    pub async fn generate_diff(
        &self,
        document_id: Uuid,
        request: VersionDiffRequest,
        diff_type: DiffType,
    ) -> Result<VersionDiff> {
        // Validate version numbers
        if request.from_version == request.to_version {
            return Err(AppError::ValidationError(
                "Cannot diff a version with itself".to_string(),
            ));
        }

        // Fetch both versions
        let from_version = self.get_version(document_id, request.from_version).await?;
        let to_version = self.get_version(document_id, request.to_version).await?;

        // Generate diff
        let diff = DiffService::generate_diff(
            document_id,
            request.from_version,
            request.to_version,
            &from_version.version.content,
            &to_version.version.content,
            diff_type,
        );

        Ok(diff)
    }

    /// Compare latest version with specific version
    pub async fn diff_with_latest(
        &self,
        document_id: Uuid,
        version_number: i32,
        diff_type: DiffType,
    ) -> Result<VersionDiff> {
        let latest = self.get_latest_version(document_id).await?;

        if latest.version_number == version_number {
            return Err(AppError::ValidationError(
                "Specified version is already the latest".to_string(),
            ));
        }

        self.generate_diff(
            document_id,
            VersionDiffRequest {
                from_version: version_number,
                to_version: latest.version_number,
            },
            diff_type,
        )
        .await
    }

    // ========================================================================
    // Rollback Operations
    // ========================================================================

    /// Rollback to a previous version (creates new version with old content)
    pub async fn rollback_to_version(
        &self,
        document_id: Uuid,
        author_id: Option<Uuid>,
        request: VersionRollbackRequest,
    ) -> Result<VersionActionResponse> {
        // Get the target version
        let target_version = self
            .get_version(document_id, request.target_version)
            .await?;

        // Create change summary
        let change_summary = request
            .change_summary
            .unwrap_or_else(|| format!("Rolled back to version {}", request.target_version));

        // Create new version with target content
        let create_request = CreateVersionRequest {
            content: target_version.version.content,
            change_summary: Some(change_summary),
        };

        self.create_version(document_id, author_id, create_request)
            .await
    }

    // ========================================================================
    // Utility Operations
    // ========================================================================

    /// Delete a specific version (careful: affects history)
    pub async fn delete_version(&self, document_id: Uuid, version_number: i32) -> Result<()> {
        // Prevent deletion of the only version
        let version_count: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM document_versions WHERE document_id = $1")
                .bind(document_id)
                .fetch_one(&self.pool)
                .await?;

        if version_count <= 1 {
            return Err(AppError::ValidationError(
                "Cannot delete the only version of a document".to_string(),
            ));
        }

        let result = sqlx::query(
            "DELETE FROM document_versions WHERE document_id = $1 AND version_number = $2",
        )
        .bind(document_id)
        .bind(version_number)
        .execute(&self.pool)
        .await?;

        if result.rows_affected() == 0 {
            return Err(AppError::NotFound(format!(
                "Version {} not found for document {}",
                version_number, document_id
            )));
        }

        Ok(())
    }

    /// Get version count for a document
    pub async fn get_version_count(&self, document_id: Uuid) -> Result<i64> {
        let count =
            sqlx::query_scalar("SELECT COUNT(*) FROM document_versions WHERE document_id = $1")
                .bind(document_id)
                .fetch_one(&self.pool)
                .await?;

        Ok(count)
    }

    /// Check if a version exists
    pub async fn version_exists(&self, document_id: Uuid, version_number: i32) -> Result<bool> {
        let exists = sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS(SELECT 1 FROM document_versions WHERE document_id = $1 AND version_number = $2)"
        )
        .bind(document_id)
        .bind(version_number)
        .fetch_one(&self.pool)
        .await?;

        Ok(exists)
    }
}
