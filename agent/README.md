# Epic RAG Agent - Phase 1: Python Implementation

Python-based RAG (Retrieval-Augmented Generation) agent with hybrid search using LangGraph.

## Features

- **Hybrid Search**: Combines Elasticsearch (BM25) + Qdrant (vector similarity)
- **LangGraph Orchestration**: Stateful workflow for RAG pipeline
- **FastAPI Server**: REST API with `/ask` endpoint
- **OpenAI Integration**: GPT-4 Turbo for generation, text-embedding-3-small for vectors
- **Production-Ready**: Docker containerization, health checks, structured logging

## Quick Start

### Prerequisites

- Python 3.11+
- Poetry (dependency management)
- Docker & Docker Compose (for services)
- OpenAI API key

### Installation

1. **Install dependencies:**
   ```bash
   cd agent
   poetry install
   ```

2. **Configure environment:**
   ```bash
   cp ../.env.example ../.env
   # Edit .env and add your OPENAI_API_KEY
   ```

3. **Start services with Docker Compose:**
   ```bash
   cd ..
   docker-compose up -d
   ```

4. **Run agent (development):**
   ```bash
   cd agent
   poetry run python -m uvicorn src.main:app --reload
   ```

### API Usage

**Health check:**
```bash
curl http://localhost:8000/health
```

**Query endpoint:**
```bash
curl -X POST http://localhost:8000/ask \
  -H "Content-Type: application/json" \
  -d '{"query": "What is RAG?", "use_hybrid_search": true}'
```

**Interactive API docs:**
Visit http://localhost:8000/docs for Swagger UI

## Architecture

```
agent/
├── src/
│   ├── main.py              # FastAPI application
│   ├── workflows/           # LangGraph RAG workflow
│   ├── connectors/          # Elasticsearch & Qdrant clients
│   ├── models/              # Pydantic schemas
│   └── config/              # Settings management
├── tests/                   # Test suite
├── pyproject.toml           # Poetry dependencies
└── Dockerfile               # Container image
```

## Configuration

Environment variables (`.env`):

- `OPENAI_API_KEY`: OpenAI API key (required)
- `ELASTICSEARCH_URL`: Elasticsearch endpoint (default: http://localhost:9200)
- `QDRANT_URL`: Qdrant endpoint (default: http://localhost:6333)
- `TOP_K_RESULTS`: Number of results per search (default: 10)
- `HYBRID_SEARCH_WEIGHT_BM25`: BM25 score weight (default: 0.5)
- `HYBRID_SEARCH_WEIGHT_VECTOR`: Vector score weight (default: 0.5)

## Development

**Run tests:**
```bash
poetry run pytest
```

**Format code:**
```bash
poetry run black src tests
poetry run ruff check src tests
```

**Type checking:**
```bash
poetry run mypy src
```

## Next Steps (Phase 2+)

- [ ] Rust API Gateway with JWT authentication
- [ ] Rust Document Processor for ingestion
- [ ] gRPC inter-service communication
- [ ] Kubernetes deployment manifests

See [PLAN.md](../PLAN.md) for full roadmap.
