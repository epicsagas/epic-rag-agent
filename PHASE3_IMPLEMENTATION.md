# Phase 3 Implementation Plan: Rust Document Processor

## Overview

**Phase**: 3 of 4
**Status**: 🔄 In Progress
**Started**: 2025-10-30
**Estimated Duration**: 2-4 weeks

---

## 📋 Objectives

Build a high-performance Rust-based document processing service that:
- Parses multiple file formats (PDF, DOCX, TXT, MD)
- Implements intelligent chunking strategies
- Generates embeddings via OpenAI API
- Stores documents in Elasticsearch (BM25) and Qdrant (vectors)
- Provides async queue-based processing for scalability

---

## 🏗️ Architecture

```
┌─────────────────────────────────────────────────────┐
│              Client / Gateway                       │
└─────────────────┬───────────────────────────────────┘
                  │ POST /ingest
                  ▼
┌─────────────────────────────────────────────────────┐
│         Rust Document Processor (Port 8081)         │
│                                                     │
│  ┌──────────────────────────────────────────────┐  │
│  │  1. File Parser                              │  │
│  │     - PDF (lopdf, pdf-extract)               │  │
│  │     - DOCX (docx-rs)                         │  │
│  │     - TXT/MD (String)                        │  │
│  └──────────────────────────────────────────────┘  │
│                     │                               │
│                     ▼                               │
│  ┌──────────────────────────────────────────────┐  │
│  │  2. Text Chunker                             │  │
│  │     - Semantic (sentence-based)              │  │
│  │     - Fixed-size (token-based)               │  │
│  │     - Sliding window (overlap)               │  │
│  └──────────────────────────────────────────────┘  │
│                     │                               │
│                     ▼                               │
│  ┌──────────────────────────────────────────────┐  │
│  │  3. Embedding Generator                      │  │
│  │     - OpenAI API (text-embedding-3-small)    │  │
│  │     - Batch processing                       │  │
│  │     - Connection pooling                     │  │
│  └──────────────────────────────────────────────┘  │
│                     │                               │
│                     ▼                               │
│  ┌──────────────────────────────────────────────┐  │
│  │  4. Storage Manager                          │  │
│  │     - Elasticsearch client                   │  │
│  │     - Qdrant client                          │  │
│  │     - Async storage                          │  │
│  └──────────────────────────────────────────────┘  │
│                                                     │
└─────────────────────────────────────────────────────┘
                     │
                     ▼
        ┌────────────────────────┐
        │   Elasticsearch        │
        │   (BM25 + Metadata)    │
        └────────────────────────┘
                     │
                     ▼
        ┌────────────────────────┐
        │      Qdrant            │
        │   (Vector Search)      │
        └────────────────────────┘
```

---

## 📦 Component Specifications

### 1. File Parser Module

**Location**: `processor/src/parser/`

**Responsibilities**:
- Parse PDF files (extract text, preserve structure)
- Parse DOCX files (handle formatting, tables)
- Parse TXT/MD files (handle UTF-8, line endings)
- Extract metadata (title, author, timestamps)
- Handle encoding issues and malformed files

**Dependencies**:
```toml
lopdf = "0.32"           # PDF parsing
pdf-extract = "0.7"      # PDF text extraction
docx-rs = "0.4"          # DOCX parsing
encoding_rs = "0.8"      # Character encoding detection
```

**API**:
```rust
pub trait FileParser {
    async fn parse(&self, file_path: &Path) -> Result<Document>;
    fn supported_formats(&self) -> Vec<&str>;
}

pub struct PdfParser;
pub struct DocxParser;
pub struct TextParser;
```

---

### 2. Text Chunking Module

**Location**: `processor/src/chunker/`

**Strategies**:

1. **Semantic Chunking** (Default)
   - Split by sentences/paragraphs
   - Preserve semantic meaning
   - 500-1000 tokens per chunk

2. **Fixed-size Chunking**
   - Fixed token count (e.g., 512 tokens)
   - Simple and predictable
   - Good for uniform processing

3. **Sliding Window Chunking**
   - Overlapping chunks (e.g., 50% overlap)
   - Better context preservation
   - Useful for cross-boundary queries

**Dependencies**:
```toml
tiktoken-rs = "0.5"      # OpenAI tokenizer
unicode-segmentation = "1.10"  # Text segmentation
```

**API**:
```rust
pub trait Chunker {
    fn chunk(&self, text: &str, config: &ChunkConfig) -> Vec<TextChunk>;
}

pub struct SemanticChunker;
pub struct FixedSizeChunker;
pub struct SlidingWindowChunker;

pub struct ChunkConfig {
    pub max_tokens: usize,
    pub overlap: usize,
    pub preserve_sentences: bool,
}
```

---

### 3. Embedding Generator Module

**Location**: `processor/src/embedder/`

**Features**:
- OpenAI API integration (text-embedding-3-small)
- Batch processing (up to 100 texts per request)
- Rate limiting and retry logic
- Connection pooling
- Cost tracking

**Dependencies**:
```toml
reqwest = { version = "0.11", features = ["json"] }
async-trait = "0.1"
```

**API**:
```rust
#[async_trait]
pub trait Embedder {
    async fn embed(&self, texts: Vec<String>) -> Result<Vec<Vec<f32>>>;
    async fn embed_single(&self, text: &str) -> Result<Vec<f32>>;
}

pub struct OpenAIEmbedder {
    client: reqwest::Client,
    api_key: String,
    model: String,
    batch_size: usize,
}
```

---

### 4. Storage Manager Module

**Location**: `processor/src/storage/`

**Components**:

#### Elasticsearch Client
- Index document text and metadata
- Support full-text search (BM25)
- Metadata filtering
- Bulk indexing

#### Qdrant Client
- Store vector embeddings
- Create/manage collections
- Batch upload vectors
- Handle points with payloads

**Dependencies**:
```toml
elasticsearch = "8.5.0-alpha.1"
qdrant-client = "1.7"
```

**API**:
```rust
#[async_trait]
pub trait Storage {
    async fn store_document(&self, doc: &ProcessedDocument) -> Result<String>;
    async fn batch_store(&self, docs: Vec<ProcessedDocument>) -> Result<Vec<String>>;
}

pub struct ElasticsearchStorage {
    client: Elasticsearch,
    index_name: String,
}

pub struct QdrantStorage {
    client: QdrantClient,
    collection_name: String,
}
```

---

### 5. REST API Module

**Location**: `processor/src/api/`

**Endpoints**:

#### POST `/ingest`
Upload and process a document

**Request**:
```json
{
  "file": "<base64_encoded_content>",
  "filename": "document.pdf",
  "metadata": {
    "title": "Technical Manual",
    "author": "John Doe",
    "tags": ["technical", "manual"]
  },
  "chunking_strategy": "semantic",
  "chunk_config": {
    "max_tokens": 512,
    "overlap": 50
  }
}
```

**Response**:
```json
{
  "document_id": "doc_123abc",
  "status": "processing",
  "chunks_created": 0,
  "estimated_time_seconds": 30
}
```

#### GET `/ingest/{document_id}/status`
Check processing status

**Response**:
```json
{
  "document_id": "doc_123abc",
  "status": "completed",
  "chunks_created": 15,
  "chunks_indexed": 15,
  "processing_time_ms": 2450,
  "errors": []
}
```

#### POST `/ingest/batch`
Process multiple documents

#### DELETE `/documents/{document_id}`
Delete document and all chunks

#### GET `/health`
Health check endpoint

---

## 📊 Data Models

```rust
// Core document structure
pub struct Document {
    pub id: String,
    pub filename: String,
    pub content: String,
    pub metadata: DocumentMetadata,
    pub file_type: FileType,
}

pub struct DocumentMetadata {
    pub title: Option<String>,
    pub author: Option<String>,
    pub created_at: Option<DateTime<Utc>>,
    pub tags: Vec<String>,
    pub custom: HashMap<String, String>,
}

pub enum FileType {
    Pdf,
    Docx,
    Text,
    Markdown,
}

// Chunked text with metadata
pub struct TextChunk {
    pub id: String,
    pub document_id: String,
    pub content: String,
    pub chunk_index: usize,
    pub token_count: usize,
    pub metadata: ChunkMetadata,
}

pub struct ChunkMetadata {
    pub start_char: usize,
    pub end_char: usize,
    pub page_number: Option<usize>,
}

// Processed document ready for storage
pub struct ProcessedDocument {
    pub document_id: String,
    pub chunks: Vec<ProcessedChunk>,
    pub metadata: DocumentMetadata,
}

pub struct ProcessedChunk {
    pub chunk_id: String,
    pub text: String,
    pub embedding: Vec<f32>,
    pub metadata: ChunkMetadata,
}

// Processing job status
pub struct ProcessingJob {
    pub job_id: String,
    pub document_id: String,
    pub status: JobStatus,
    pub progress: ProcessingProgress,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub enum JobStatus {
    Queued,
    Processing,
    Completed,
    Failed,
}

pub struct ProcessingProgress {
    pub chunks_created: usize,
    pub chunks_embedded: usize,
    pub chunks_indexed: usize,
    pub total_chunks: usize,
}
```

---

## 🔧 Configuration

**Location**: `processor/.env`

```bash
# Server Configuration
PROCESSOR_HOST=0.0.0.0
PROCESSOR_PORT=8081

# OpenAI Configuration
OPENAI_API_KEY=sk-...
OPENAI_EMBEDDING_MODEL=text-embedding-3-small
OPENAI_MAX_BATCH_SIZE=100

# Elasticsearch Configuration
ELASTICSEARCH_URL=http://localhost:9200
ELASTICSEARCH_INDEX=rag_documents
ELASTICSEARCH_BULK_SIZE=500

# Qdrant Configuration
QDRANT_URL=http://localhost:6333
QDRANT_COLLECTION=rag_embeddings
QDRANT_VECTOR_SIZE=1536

# Chunking Defaults
DEFAULT_CHUNKING_STRATEGY=semantic
DEFAULT_MAX_TOKENS=512
DEFAULT_OVERLAP=50

# Processing Configuration
MAX_CONCURRENT_JOBS=10
JOB_TIMEOUT_SECONDS=300
TEMP_UPLOAD_DIR=/tmp/processor_uploads

# Logging
RUST_LOG=info,epic_rag_processor=debug
```

---

## 📁 Project Structure

```
processor/
├── Cargo.toml
├── Dockerfile
├── .env.example
├── README.md
├── src/
│   ├── main.rs                 # Server entry point
│   ├── lib.rs                  # Library exports
│   ├── config/
│   │   ├── mod.rs
│   │   └── settings.rs         # Configuration management
│   ├── parser/
│   │   ├── mod.rs
│   │   ├── pdf.rs              # PDF parser
│   │   ├── docx.rs             # DOCX parser
│   │   ├── text.rs             # TXT/MD parser
│   │   └── factory.rs          # Parser factory
│   ├── chunker/
│   │   ├── mod.rs
│   │   ├── semantic.rs         # Semantic chunker
│   │   ├── fixed_size.rs       # Fixed-size chunker
│   │   ├── sliding_window.rs   # Sliding window chunker
│   │   └── tokenizer.rs        # Token counter
│   ├── embedder/
│   │   ├── mod.rs
│   │   ├── openai.rs           # OpenAI embedder
│   │   └── batch.rs            # Batch processing
│   ├── storage/
│   │   ├── mod.rs
│   │   ├── elasticsearch.rs    # ES client
│   │   ├── qdrant.rs           # Qdrant client
│   │   └── manager.rs          # Storage manager
│   ├── api/
│   │   ├── mod.rs
│   │   ├── routes.rs           # API routes
│   │   ├── handlers.rs         # Request handlers
│   │   └── schemas.rs          # Request/response models
│   ├── queue/
│   │   ├── mod.rs
│   │   ├── job.rs              # Job definition
│   │   └── worker.rs           # Job processor
│   ├── models/
│   │   ├── mod.rs
│   │   ├── document.rs         # Document models
│   │   └── error.rs            # Error types
│   └── middleware/
│       ├── mod.rs
│       ├── logging.rs          # Request logging
│       └── error_handler.rs    # Error handling
├── tests/
│   ├── integration_test.rs     # Integration tests
│   ├── parser_test.rs          # Parser tests
│   └── chunker_test.rs         # Chunker tests
└── examples/
    └── process_document.rs     # Usage examples
```

---

## 🚀 Implementation Phases

### Phase 3.1: Foundation (Week 1)
**Goal**: Set up project structure and basic parsing

- [ ] Create processor directory and Cargo.toml
- [ ] Set up configuration management
- [ ] Implement PDF parser
- [ ] Implement DOCX parser
- [ ] Implement TXT/MD parser
- [ ] Create parser factory pattern
- [ ] Write parser unit tests

### Phase 3.2: Chunking (Week 1-2)
**Goal**: Implement intelligent text chunking

- [ ] Implement tokenizer integration (tiktoken-rs)
- [ ] Create semantic chunker
- [ ] Create fixed-size chunker
- [ ] Create sliding window chunker
- [ ] Add chunking configuration
- [ ] Write chunking tests

### Phase 3.3: Embedding & Storage (Week 2-3)
**Goal**: Generate embeddings and store data

- [ ] Implement OpenAI embedder
- [ ] Add batch processing logic
- [ ] Create Elasticsearch storage client
- [ ] Create Qdrant storage client
- [ ] Implement storage manager
- [ ] Add retry and error handling
- [ ] Write storage integration tests

### Phase 3.4: API & Queue (Week 3-4)
**Goal**: Build REST API and async processing

- [ ] Create REST API endpoints
- [ ] Implement async job queue
- [ ] Add job status tracking
- [ ] Create worker pool
- [ ] Add request validation
- [ ] Implement rate limiting
- [ ] Write API integration tests

### Phase 3.5: Integration & Polish (Week 4)
**Goal**: Docker integration and documentation

- [ ] Create Dockerfile
- [ ] Update docker-compose.yml
- [ ] Write comprehensive README
- [ ] Create API documentation
- [ ] Add performance benchmarks
- [ ] Create usage examples
- [ ] Final testing and validation

---

## 🧪 Testing Strategy

### Unit Tests
- Parser tests for each file type
- Chunker tests with various strategies
- Embedder tests (mocked API)
- Storage tests (with test containers)

### Integration Tests
- End-to-end document processing
- Multi-format processing
- Batch processing
- Error scenarios

### Performance Tests
- Large document processing (>100MB)
- Concurrent processing (10+ jobs)
- Bulk indexing performance
- Memory usage profiling

---

## 📈 Success Criteria

| Metric | Target |
|--------|--------|
| Document parsing success rate | >99% |
| Chunking accuracy | 100% (deterministic) |
| Embedding generation latency | <500ms per batch |
| Storage write latency | <200ms per chunk |
| Concurrent job capacity | 10+ jobs |
| Memory usage per job | <500MB |
| Test coverage | >85% |

---

## 🔐 Security Considerations

- Validate file uploads (size, type)
- Sanitize user inputs
- Secure OpenAI API key storage
- Rate limiting on API endpoints
- File system isolation (temp directories)
- Audit logging for document operations

---

## 🔗 Integration Points

### With Gateway (Phase 2)
- Gateway routes document uploads to processor
- Gateway authenticates requests with JWT
- Processor returns job IDs to gateway

### With Agent (Phase 1)
- Agent retrieves chunks from Elasticsearch/Qdrant
- Processor ensures consistent document IDs
- Metadata compatible with agent queries

### With Search Infrastructure
- Elasticsearch index schema matches agent expectations
- Qdrant collection configuration aligned
- Embedding dimensions consistent (1536D)

---

## 📚 Dependencies

**Core Dependencies**:
```toml
[dependencies]
# Web Framework
axum = { version = "0.7", features = ["macros", "multipart"] }
tokio = { version = "1.35", features = ["full"] }
tower = { version = "0.4", features = ["util"] }
tower-http = { version = "0.5", features = ["fs", "trace", "cors", "limit"] }

# Serialization
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"

# File Parsing
lopdf = "0.32"
pdf-extract = "0.7"
docx-rs = "0.4"
encoding_rs = "0.8"

# Text Processing
tiktoken-rs = "0.5"
unicode-segmentation = "1.10"

# HTTP Client & Embeddings
reqwest = { version = "0.11", features = ["json", "multipart"] }
async-trait = "0.1"

# Storage
elasticsearch = "8.5.0-alpha.1"
qdrant-client = "1.7"

# Configuration
config = "0.14"
dotenvy = "0.15"

# Logging & Tracing
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter", "json"] }

# Error Handling
anyhow = "1.0"
thiserror = "1.0"

# Utilities
uuid = { version = "1.6", features = ["v4", "serde"] }
chrono = { version = "0.4", features = ["serde"] }
base64 = "0.21"

[dev-dependencies]
tower = { version = "0.4", features = ["util"] }
hyper = { version = "1.1", features = ["full"] }
http-body-util = "0.1"
mockito = "1.2"
testcontainers = "0.15"
```

---

## 🎯 Next Steps

1. **Immediate**: Create processor directory structure
2. **Week 1**: Implement file parsers and basic API
3. **Week 2**: Add chunking and embedding generation
4. **Week 3**: Integrate storage and async processing
5. **Week 4**: Testing, documentation, and Docker integration

---

**Document Version**: 1.0.0
**Created**: 2025-10-30
**Status**: Implementation in progress
**Previous Phase**: Rust API Gateway (Phase 2)
**Next Phase**: Integration & Enhancement (Phase 4)
