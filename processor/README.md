# Epic RAG Document Processor

> **Phase 3**: High-performance Rust document processing service for the Epic RAG Agent

## Overview

The Document Processor is a Rust-based microservice responsible for:
- Parsing multiple file formats (PDF, DOCX, TXT, MD)
- Intelligent text chunking with multiple strategies
- Embedding generation via OpenAI API
- Async storage in Elasticsearch and Qdrant

## Features

### File Parsing
- **PDF**: Extract text with structure preservation (lopdf, pdf-extract)
- **DOCX**: Handle formatting and tables (docx-rs)
- **TXT/MD**: UTF-8 support with encoding detection

### Chunking Strategies
- **Semantic**: Sentence/paragraph-based chunking (500-1000 tokens)
- **Fixed-size**: Predictable token-count chunks (512 tokens)
- **Sliding window**: Overlapping chunks for context preservation

### Embedding Generation
- OpenAI API integration (text-embedding-3-small)
- Batch processing (up to 100 texts per request)
- Rate limiting and retry logic
- Connection pooling

### Storage
- **Elasticsearch**: BM25 keyword search + metadata
- **Qdrant**: Vector similarity search (1536D embeddings)
- Async bulk indexing

## Quick Start

### Prerequisites
- Rust 1.75+
- OpenAI API key
- Elasticsearch 8.11+ running on port 9200
- Qdrant 1.7+ running on port 6333

### Installation

```bash
# Clone repository
cd processor

# Copy environment template
cp .env.example .env

# Edit .env and add your OPENAI_API_KEY
nano .env

# Build project
cargo build --release

# Run tests
cargo test

# Start server
cargo run --release
```

### Docker

```bash
# Build image
docker build -t epic-rag-processor .

# Run container
docker run -p 8081:8081 --env-file .env epic-rag-processor
```

## API Endpoints

### POST `/ingest`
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

### GET `/ingest/{document_id}/status`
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

### DELETE `/documents/{document_id}`
Delete document and all chunks

### GET `/health`
Health check endpoint

## Configuration

Environment variables (`.env`):

| Variable | Description | Default |
|----------|-------------|---------|
| `PROCESSOR_SERVER_HOST` | Server host | `0.0.0.0` |
| `PROCESSOR_SERVER_PORT` | Server port | `8081` |
| `PROCESSOR_OPENAI_API_KEY` | OpenAI API key | (required) |
| `PROCESSOR_OPENAI_EMBEDDING_MODEL` | Embedding model | `text-embedding-3-small` |
| `PROCESSOR_ELASTICSEARCH_URL` | Elasticsearch URL | `http://localhost:9200` |
| `PROCESSOR_ELASTICSEARCH_INDEX` | ES index name | `rag_documents` |
| `PROCESSOR_QDRANT_URL` | Qdrant URL | `http://localhost:6333` |
| `PROCESSOR_QDRANT_COLLECTION` | Qdrant collection | `rag_embeddings` |
| `PROCESSOR_CHUNKING_DEFAULT_STRATEGY` | Chunking strategy | `semantic` |
| `PROCESSOR_CHUNKING_DEFAULT_MAX_TOKENS` | Max tokens per chunk | `512` |

## Development

### Project Structure

```
processor/
├── src/
│   ├── main.rs              # Server entry point
│   ├── lib.rs               # Library exports
│   ├── config/              # Configuration
│   ├── models/              # Data models
│   ├── parser/              # File parsers
│   ├── chunker/             # Text chunkers
│   ├── embedder/            # Embedding generation
│   ├── storage/             # ES + Qdrant clients
│   ├── api/                 # REST API
│   ├── queue/               # Job queue
│   └── middleware/          # HTTP middleware
├── tests/                   # Integration tests
└── examples/                # Usage examples
```

### Running Tests

```bash
# Unit tests
cargo test

# Integration tests
cargo test --test integration_test

# With coverage
cargo tarpaulin --out Html
```

### Code Quality

```bash
# Format code
cargo fmt

# Lint
cargo clippy -- -D warnings

# Check
cargo check
```

## Architecture

```
┌─────────────────────────────────────────────────────┐
│         Rust Document Processor (Port 8081)         │
│                                                     │
│  1. File Parser → 2. Text Chunker →                │
│  3. Embedding Generator → 4. Storage Manager        │
│                                                     │
└─────────┬───────────────────────────┬───────────────┘
          │                           │
          ▼                           ▼
┌──────────────────┐        ┌──────────────────┐
│  Elasticsearch   │        │     Qdrant       │
│  (BM25 Search)   │        │ (Vector Search)  │
└──────────────────┘        └──────────────────┘
```

## Integration

### With Gateway (Phase 2)
- Gateway routes document uploads to processor
- JWT authentication handled by gateway
- Processor returns job IDs for async tracking

### With Agent (Phase 1)
- Agent retrieves chunks from Elasticsearch/Qdrant
- Consistent document ID format
- Compatible metadata structure

## Performance

| Metric | Target | Status |
|--------|--------|--------|
| Document parsing | >99% success | 🔄 In Progress |
| Chunking accuracy | 100% | 🔄 In Progress |
| Embedding latency | <500ms/batch | 🔄 In Progress |
| Storage latency | <200ms/chunk | 🔄 In Progress |
| Concurrent jobs | 10+ | 🔄 In Progress |

## Roadmap

### Phase 3.1: Foundation ✅
- [x] Project structure
- [x] Configuration management
- [x] Data models
- [x] Error handling
- [ ] Basic API server

### Phase 3.2: Parsing
- [ ] PDF parser
- [ ] DOCX parser
- [ ] TXT/MD parser
- [ ] Parser factory

### Phase 3.3: Processing
- [ ] Semantic chunker
- [ ] Fixed-size chunker
- [ ] Sliding window chunker
- [ ] OpenAI embedder

### Phase 3.4: Storage
- [ ] Elasticsearch client
- [ ] Qdrant client
- [ ] Storage manager

### Phase 3.5: Integration
- [ ] Complete API endpoints
- [ ] Job queue system
- [ ] Docker integration
- [ ] Documentation

## License

MIT License - see LICENSE file for details.

## References

- [PHASE3_IMPLEMENTATION.md](../PHASE3_IMPLEMENTATION.md) - Detailed implementation plan
- [PLAN.md](../PLAN.md) - Overall system architecture
- [Gateway README](../gateway/README.md) - Phase 2 documentation
- [Agent README](../agent/README.md) - Phase 1 documentation

---

**Built with:** Rust • Axum • Tokio • OpenAI • Elasticsearch • Qdrant
