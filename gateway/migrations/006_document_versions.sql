-- ============================================================================
-- Phase 7.6: Document Versioning System
-- ============================================================================
-- Migration: 006_document_versions
-- Description: Add version tracking, diff generation, and audit trail for documents
-- Author: Epic RAG Agent Team
-- Date: 2025-11-07

-- ============================================================================
-- Table: document_versions
-- ============================================================================
-- Stores complete version history for every document with content snapshots
CREATE TABLE IF NOT EXISTS document_versions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    document_id UUID NOT NULL REFERENCES documents(id) ON DELETE CASCADE,
    version_number INTEGER NOT NULL,
    content TEXT NOT NULL,
    content_hash VARCHAR(64) NOT NULL,
    author_id UUID REFERENCES users(id) ON DELETE SET NULL,
    change_summary TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    -- Ensure unique version numbers per document
    CONSTRAINT unique_document_version UNIQUE (document_id, version_number),

    -- Ensure version numbers are positive
    CONSTRAINT positive_version_number CHECK (version_number > 0)
);

-- ============================================================================
-- Indexes for Performance
-- ============================================================================

-- Primary lookup: Get versions for a document
CREATE INDEX IF NOT EXISTS idx_document_versions_document_id
ON document_versions(document_id);

-- Version ordering: Get specific version
CREATE INDEX IF NOT EXISTS idx_document_versions_document_version
ON document_versions(document_id, version_number DESC);

-- Content deduplication: Find identical content across versions
CREATE INDEX IF NOT EXISTS idx_document_versions_content_hash
ON document_versions(content_hash);

-- Author audit trail: Find all versions by author
CREATE INDEX IF NOT EXISTS idx_document_versions_author
ON document_versions(author_id);

-- Temporal queries: Find versions by date range
CREATE INDEX IF NOT EXISTS idx_document_versions_created_at
ON document_versions(created_at DESC);

-- ============================================================================
-- Triggers: Auto-increment version numbers
-- ============================================================================

-- Function to automatically set the next version number
CREATE OR REPLACE FUNCTION set_next_version_number()
RETURNS TRIGGER AS $$
BEGIN
    -- If version_number is not provided, calculate it
    IF NEW.version_number IS NULL THEN
        SELECT COALESCE(MAX(version_number), 0) + 1
        INTO NEW.version_number
        FROM document_versions
        WHERE document_id = NEW.document_id;
    END IF;

    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

-- Trigger: Auto-increment version number on insert
DROP TRIGGER IF EXISTS trigger_set_next_version_number ON document_versions;
CREATE TRIGGER trigger_set_next_version_number
BEFORE INSERT ON document_versions
FOR EACH ROW
EXECUTE FUNCTION set_next_version_number();

-- ============================================================================
-- Add version tracking columns to documents table
-- ============================================================================

-- Add current_version_id to track the active version
ALTER TABLE documents
ADD COLUMN IF NOT EXISTS current_version_id UUID REFERENCES document_versions(id);

-- Add version_count for quick lookup
ALTER TABLE documents
ADD COLUMN IF NOT EXISTS version_count INTEGER NOT NULL DEFAULT 0;

-- ============================================================================
-- Function: Update version count after insert
-- ============================================================================

CREATE OR REPLACE FUNCTION update_document_version_count()
RETURNS TRIGGER AS $$
BEGIN
    UPDATE documents
    SET version_count = version_count + 1,
        current_version_id = NEW.id,
        updated_at = NOW()
    WHERE id = NEW.document_id;

    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

-- Trigger: Update version count on new version
DROP TRIGGER IF EXISTS trigger_update_version_count ON document_versions;
CREATE TRIGGER trigger_update_version_count
AFTER INSERT ON document_versions
FOR EACH ROW
EXECUTE FUNCTION update_document_version_count();

-- ============================================================================
-- Views: Convenient queries for version management
-- ============================================================================

-- View: Latest versions for all documents
CREATE OR REPLACE VIEW latest_document_versions AS
SELECT
    dv.id,
    dv.document_id,
    dv.version_number,
    dv.content,
    dv.content_hash,
    dv.author_id,
    dv.change_summary,
    dv.created_at,
    d.file_name,
    d.title,
    u.email as author_email
FROM document_versions dv
INNER JOIN documents d ON dv.document_id = d.id
LEFT JOIN users u ON dv.author_id = u.id
WHERE dv.version_number = (
    SELECT MAX(version_number)
    FROM document_versions
    WHERE document_id = dv.document_id
);

-- View: Version history with author details
CREATE OR REPLACE VIEW document_version_history AS
SELECT
    dv.id,
    dv.document_id,
    dv.version_number,
    dv.content_hash,
    dv.change_summary,
    dv.created_at,
    dv.author_id,
    u.email as author_email,
    u.full_name as author_name,
    d.file_name,
    d.title,
    LENGTH(dv.content) as content_size
FROM document_versions dv
INNER JOIN documents d ON dv.document_id = d.id
LEFT JOIN users u ON dv.author_id = u.id
ORDER BY dv.document_id, dv.version_number DESC;

-- ============================================================================
-- Indexes on views for materialized performance
-- ============================================================================

-- Note: PostgreSQL doesn't support indexes on regular views
-- If performance becomes critical, convert to MATERIALIZED VIEW and add:
-- CREATE INDEX idx_latest_versions_document_id ON latest_document_versions(document_id);
-- REFRESH MATERIALIZED VIEW latest_document_versions; (periodic refresh needed)

-- ============================================================================
-- Comments for documentation
-- ============================================================================

COMMENT ON TABLE document_versions IS
'Complete version history with content snapshots, SHA256 hashing, and audit trail';

COMMENT ON COLUMN document_versions.version_number IS
'Auto-incremented version number per document (1, 2, 3, ...)';

COMMENT ON COLUMN document_versions.content_hash IS
'SHA256 hash of content for deduplication and integrity verification';

COMMENT ON COLUMN document_versions.change_summary IS
'Optional description of changes in this version';

COMMENT ON VIEW latest_document_versions IS
'Convenient view of the most recent version for each document';

COMMENT ON VIEW document_version_history IS
'Complete version history with author details and metadata';
