// Integration tests for Phase 7.6 Document Versioning
// Tests require a running PostgreSQL database

#[cfg(test)]
mod version_integration_tests {
    use epic_rag_gateway::models::document_version::{
        CreateVersionRequest, DiffType, DocumentVersion, VersionDiffRequest,
        VersionRollbackRequest,
    };
    use epic_rag_gateway::services::diff::DiffService;
    use epic_rag_gateway::services::version_service::VersionService;
    use sqlx::PgPool;
    use uuid::Uuid;

    // Helper to set up test database
    async fn setup_test_db() -> PgPool {
        let database_url = std::env::var("DATABASE_URL")
            .unwrap_or_else(|_| "postgres://rag_user:rag_password@localhost:5432/epic_rag".to_string());

        PgPool::connect(&database_url)
            .await
            .expect("Failed to connect to test database")
    }

    // Helper to create a test document
    async fn create_test_document(pool: &PgPool) -> Uuid {
        sqlx::query_scalar(
            r#"
            INSERT INTO documents (file_name, file_path, file_size, mime_type, title, content, owner_id)
            VALUES ($1, $2, $3, $4, $5, $6,
                (SELECT id FROM users LIMIT 1)
            )
            RETURNING id
            "#,
        )
        .bind("test_doc.txt")
        .bind("/test/test_doc.txt")
        .bind(100_i64)
        .bind("text/plain")
        .bind("Test Document")
        .bind("Initial content")
        .fetch_one(pool)
        .await
        .expect("Failed to create test document")
    }

    // Helper to clean up test data
    async fn cleanup_test_document(pool: &PgPool, document_id: Uuid) {
        let _ = sqlx::query("DELETE FROM document_versions WHERE document_id = $1")
            .bind(document_id)
            .execute(pool)
            .await;

        let _ = sqlx::query("DELETE FROM documents WHERE id = $1")
            .bind(document_id)
            .execute(pool)
            .await;
    }

    #[tokio::test]
    #[ignore] // Requires database connection
    async fn test_create_version() {
        let pool = setup_test_db().await;
        let document_id = create_test_document(&pool).await;
        let service = VersionService::new(pool.clone());

        let request = CreateVersionRequest {
            content: "Version 1 content".to_string(),
            change_summary: Some("Initial version".to_string()),
        };

        let result = service
            .create_version(document_id, None, request)
            .await;

        assert!(result.is_ok());
        let response = result.unwrap();
        assert_eq!(response.version.version_number, 1);
        assert_eq!(response.version.content, "Version 1 content");

        cleanup_test_document(&pool, document_id).await;
    }

    #[tokio::test]
    #[ignore] // Requires database connection
    async fn test_create_multiple_versions() {
        let pool = setup_test_db().await;
        let document_id = create_test_document(&pool).await;
        let service = VersionService::new(pool.clone());

        // Create version 1
        let request1 = CreateVersionRequest {
            content: "Version 1 content".to_string(),
            change_summary: Some("First version".to_string()),
        };
        service
            .create_version(document_id, None, request1)
            .await
            .unwrap();

        // Create version 2
        let request2 = CreateVersionRequest {
            content: "Version 2 content - updated".to_string(),
            change_summary: Some("Second version".to_string()),
        };
        let result = service
            .create_version(document_id, None, request2)
            .await;

        assert!(result.is_ok());
        let response = result.unwrap();
        assert_eq!(response.version.version_number, 2);

        cleanup_test_document(&pool, document_id).await;
    }

    #[tokio::test]
    #[ignore] // Requires database connection
    async fn test_duplicate_content_detection() {
        let pool = setup_test_db().await;
        let document_id = create_test_document(&pool).await;
        let service = VersionService::new(pool.clone());

        let request1 = CreateVersionRequest {
            content: "Same content".to_string(),
            change_summary: Some("First".to_string()),
        };
        service
            .create_version(document_id, None, request1)
            .await
            .unwrap();

        // Try to create version with same content
        let request2 = CreateVersionRequest {
            content: "Same content".to_string(),
            change_summary: Some("Duplicate".to_string()),
        };
        let result = service.create_version(document_id, None, request2).await;

        assert!(result.is_err());

        cleanup_test_document(&pool, document_id).await;
    }

    #[tokio::test]
    #[ignore] // Requires database connection
    async fn test_get_version() {
        let pool = setup_test_db().await;
        let document_id = create_test_document(&pool).await;
        let service = VersionService::new(pool.clone());

        let request = CreateVersionRequest {
            content: "Test content".to_string(),
            change_summary: Some("Test version".to_string()),
        };
        service
            .create_version(document_id, None, request)
            .await
            .unwrap();

        let result = service.get_version(document_id, 1).await;

        assert!(result.is_ok());
        let response = result.unwrap();
        assert_eq!(response.version.version_number, 1);
        assert_eq!(response.version.content, "Test content");

        cleanup_test_document(&pool, document_id).await;
    }

    #[tokio::test]
    #[ignore] // Requires database connection
    async fn test_list_versions() {
        let pool = setup_test_db().await;
        let document_id = create_test_document(&pool).await;
        let service = VersionService::new(pool.clone());

        // Create 3 versions
        for i in 1..=3 {
            let request = CreateVersionRequest {
                content: format!("Version {} content", i),
                change_summary: Some(format!("Version {}", i)),
            };
            service
                .create_version(document_id, None, request)
                .await
                .unwrap();
        }

        let result = service.list_versions(document_id).await;

        assert!(result.is_ok());
        let response = result.unwrap();
        assert_eq!(response.versions.len(), 3);
        // Should be ordered by version_number DESC
        assert_eq!(response.versions[0].version_number, 3);
        assert_eq!(response.versions[1].version_number, 2);
        assert_eq!(response.versions[2].version_number, 1);

        cleanup_test_document(&pool, document_id).await;
    }

    #[tokio::test]
    #[ignore] // Requires database connection
    async fn test_generate_diff() {
        let pool = setup_test_db().await;
        let document_id = create_test_document(&pool).await;
        let service = VersionService::new(pool.clone());

        let request1 = CreateVersionRequest {
            content: "Hello World\nThis is line 2".to_string(),
            change_summary: Some("V1".to_string()),
        };
        service
            .create_version(document_id, None, request1)
            .await
            .unwrap();

        let request2 = CreateVersionRequest {
            content: "Hello World\nThis is line 2 modified\nNew line 3".to_string(),
            change_summary: Some("V2".to_string()),
        };
        service
            .create_version(document_id, None, request2)
            .await
            .unwrap();

        let diff_request = VersionDiffRequest {
            from_version: 1,
            to_version: 2,
        };
        let result = service
            .generate_diff(document_id, diff_request, DiffType::Unified)
            .await;

        assert!(result.is_ok());
        let diff = result.unwrap();
        assert_eq!(diff.from_version, 1);
        assert_eq!(diff.to_version, 2);
        assert!(!diff.changes.is_empty());
        assert!(diff.summary.additions > 0 || diff.summary.modifications > 0);

        cleanup_test_document(&pool, document_id).await;
    }

    #[tokio::test]
    #[ignore] // Requires database connection
    async fn test_rollback_version() {
        let pool = setup_test_db().await;
        let document_id = create_test_document(&pool).await;
        let service = VersionService::new(pool.clone());

        let request1 = CreateVersionRequest {
            content: "Original content".to_string(),
            change_summary: Some("V1".to_string()),
        };
        service
            .create_version(document_id, None, request1)
            .await
            .unwrap();

        let request2 = CreateVersionRequest {
            content: "Modified content".to_string(),
            change_summary: Some("V2".to_string()),
        };
        service
            .create_version(document_id, None, request2)
            .await
            .unwrap();

        // Rollback to version 1
        let rollback_request = VersionRollbackRequest {
            target_version: 1,
            change_summary: Some("Rollback test".to_string()),
        };
        let result = service
            .rollback_to_version(document_id, None, rollback_request)
            .await;

        assert!(result.is_ok());
        let response = result.unwrap();
        assert_eq!(response.version.version_number, 3);
        assert_eq!(response.version.content, "Original content");
        assert!(response.message.contains("Rolled back"));

        cleanup_test_document(&pool, document_id).await;
    }

    #[tokio::test]
    async fn test_diff_service_unified() {
        let from_content = "Line 1\nLine 2\nLine 3";
        let to_content = "Line 1\nLine 2 modified\nLine 3\nLine 4";

        let diff = DiffService::generate_diff(
            Uuid::new_v4(),
            1,
            2,
            from_content,
            to_content,
            DiffType::Unified,
        );

        assert_eq!(diff.from_version, 1);
        assert_eq!(diff.to_version, 2);
        assert!(!diff.changes.is_empty());
        assert!(diff.summary.modifications > 0 || diff.summary.additions > 0);
    }

    #[tokio::test]
    async fn test_diff_service_inline() {
        let from_content = "Hello World";
        let to_content = "Hello Beautiful World";

        let diff = DiffService::generate_diff(
            Uuid::new_v4(),
            1,
            2,
            from_content,
            to_content,
            DiffType::Inline,
        );

        assert_eq!(diff.from_version, 1);
        assert_eq!(diff.to_version, 2);
        assert!(!diff.changes.is_empty());
    }

    #[tokio::test]
    async fn test_content_hash_calculation() {
        let content1 = "Test content";
        let content2 = "Test content";
        let content3 = "Different content";

        let hash1 = DocumentVersion::calculate_content_hash(content1);
        let hash2 = DocumentVersion::calculate_content_hash(content2);
        let hash3 = DocumentVersion::calculate_content_hash(content3);

        // Same content should produce same hash
        assert_eq!(hash1, hash2);
        // Different content should produce different hash
        assert_ne!(hash1, hash3);
    }
}
