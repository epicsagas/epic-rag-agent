# Epic RAG Agent

> **Hybrid Rust + Python Enterprise RAG System**
>
> A high-performance, production-ready Retrieval-Augmented Generation (RAG) platform combining Rust's performance with Python's flexibility.

[![Python 3.11+](https://img.shields.io/badge/python-3.11+-blue.svg)](https://www.python.org/downloads/)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

## 📋 Overview

This project implements an enterprise-grade RAG system with a phased development approach:

- **Phase 1** (Current): Python LangGraph agent with hybrid search
- **Phase 2** (Planned): Rust API Gateway with authentication
- **Phase 3** (Planned): Rust Document Processor
- **Phase 4** (Planned): gRPC integration and optimization

See [PLAN.md](PLAN.md) for the complete technical architecture and roadmap.

## 🎯 Key Features

### Phase 1 Implementation ✅

- **Hybrid Search**: Combines Elasticsearch (BM25) + Qdrant (vector similarity) for superior retrieval
- **LangGraph Orchestration**: Stateful workflow management for complex RAG pipelines
- **FastAPI Server**: Production-ready REST API with `/ask` endpoint
- **OpenAI Integration**: GPT-4 Turbo for generation, text-embedding-3-small for embeddings
- **Docker Support**: Complete containerized development environment
- **Testing Suite**: Comprehensive unit and integration tests

## 🚀 Quick Start

### Prerequisites

- Python 3.11+
- Poetry (for dependency management)
- Docker & Docker Compose
- OpenAI API key

### Installation

1. **Clone repository:**
   ```bash
   git clone <repository-url>
   cd epic-rag-agent
   ```

2. **Configure environment:**
   ```bash
   cp .env.example .env
   # Edit .env and add your OPENAI_API_KEY
   ```

3. **Install dependencies:**
   ```bash
   make install
   ```

4. **Start services:**
   ```bash
   make docker-up
   ```

5. **Run agent:**
   ```bash
   make run-dev
   ```

### API Usage

**Health check:**
```bash
make health-check
```

**Query endpoint:**
```bash
curl -X POST http://localhost:8000/ask \
  -H "Content-Type: application/json" \
  -d '{
    "query": "What is Retrieval-Augmented Generation?",
    "use_hybrid_search": true
  }'
```

**Interactive docs:**
Visit http://localhost:8000/docs for Swagger UI

## 🏗️ Architecture

### System Components

```
┌─────────────────────────────────────────────┐
│              Client / Frontend               │
└──────────────────┬──────────────────────────┘
                   │ HTTP/JSON
┌──────────────────▼──────────────────────────┐
│         Python LangGraph Agent               │
│  ┌──────────────────────────────────────┐   │
│  │      RAG Workflow Orchestration       │   │
│  └──────────────────────────────────────┘   │
└─────┬──────────────────────┬────────────────┘
      │                      │
      │ BM25                 │ Vector
      ▼                      ▼
┌─────────────┐      ┌──────────────┐
│Elasticsearch│      │    Qdrant    │
└─────────────┘      └──────────────┘
```

### Workflow Pipeline

1. **Query Reception**: FastAPI receives user query
2. **Parallel Search**: Execute BM25 (Elasticsearch) + Vector (Qdrant) searches
3. **Result Fusion**: Merge results using Reciprocal Rank Fusion (RRF)
4. **Context Building**: Select top-k documents for LLM context
5. **Generation**: GPT-4 Turbo generates response with citations
6. **Response Delivery**: Return answer with source documents

## 📁 Project Structure

```
epic-rag-agent/
├── agent/                    # Phase 1: Python Agent
│   ├── src/
│   │   ├── main.py          # FastAPI application
│   │   ├── workflows/       # LangGraph RAG workflow
│   │   ├── connectors/      # ES + Qdrant clients
│   │   ├── models/          # Pydantic schemas
│   │   └── config/          # Settings management
│   ├── tests/               # Test suite
│   ├── pyproject.toml       # Poetry dependencies
│   └── Dockerfile
├── gateway/                  # Phase 2: Rust Gateway (planned)
├── processor/                # Phase 3: Rust Processor (planned)
├── docker-compose.yml        # Development environment
├── Makefile                  # Development commands
├── PLAN.md                   # Technical architecture
└── README.md
```

## 🛠️ Development

### Available Commands

```bash
make help           # Show all available commands
make install        # Install dependencies
make test           # Run test suite
make test-cov       # Run tests with coverage
make lint           # Run linting checks
make format         # Format code
make docker-up      # Start services
make docker-down    # Stop services
make run-dev        # Run in development mode
make clean          # Clean temporary files
```

### Running Tests

```bash
# Run all tests
make test

# Run with coverage report
make test-cov

# Run specific test file
cd agent && poetry run pytest tests/test_workflow.py -v
```

### Code Quality

```bash
# Format code
make format

# Run linting
make lint

# Type checking
cd agent && poetry run mypy src
```

## 📊 Configuration

Environment variables (`.env`):

| Variable | Description | Default |
|----------|-------------|---------|
| `OPENAI_API_KEY` | OpenAI API key | (required) |
| `ELASTICSEARCH_URL` | Elasticsearch endpoint | `http://localhost:9200` |
| `QDRANT_URL` | Qdrant endpoint | `http://localhost:6333` |
| `TOP_K_RESULTS` | Results per search | `10` |
| `HYBRID_SEARCH_WEIGHT_BM25` | BM25 score weight | `0.5` |
| `HYBRID_SEARCH_WEIGHT_VECTOR` | Vector score weight | `0.5` |
| `LOG_LEVEL` | Logging level | `INFO` |

## 🗺️ Roadmap

### ✅ Phase 1: Python RAG Prototype (Current)
- [x] LangGraph workflow implementation
- [x] Elasticsearch + Qdrant integration
- [x] Hybrid search with RRF
- [x] FastAPI server with `/ask` endpoint
- [x] Docker Compose environment
- [x] Testing suite

### 🔄 Phase 2: Rust API Gateway (Next)
- [ ] Axum/Actix-web API gateway
- [ ] JWT authentication
- [ ] Rate limiting and CORS
- [ ] Request routing to Python agent
- [ ] Health check and metrics endpoints

### 📅 Phase 3: Rust Document Processor
- [ ] File parsing (PDF, DOCX, TXT)
- [ ] Chunking strategies
- [ ] Embedding generation
- [ ] Async queue processing
- [ ] ES + Qdrant storage integration

### 🎯 Phase 4: Integration & Enhancement
- [ ] gRPC inter-service communication
- [ ] Kubernetes deployment
- [ ] Prometheus monitoring
- [ ] Multi-model LLM support
- [ ] Performance optimization

See [PLAN.md](PLAN.md) for detailed roadmap.

## 🤝 Contributing

Contributions are welcome! Please follow these guidelines:

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Commit changes (`git commit -m 'Add amazing feature'`)
4. Push to branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

## 📝 License

This project is licensed under the MIT License - see LICENSE file for details.

## 📚 Documentation

- [Technical Plan](PLAN.md) - Complete architecture and roadmap
- [Agent README](agent/README.md) - Phase 1 implementation details
- [API Documentation](http://localhost:8000/docs) - Interactive API docs (when running)

## 🔗 References

- [LangChain Documentation](https://python.langchain.com/)
- [LangGraph Documentation](https://langchain-ai.github.io/langgraph/)
- [Elasticsearch Guide](https://www.elastic.co/guide/en/elasticsearch/reference/current/index.html)
- [Qdrant Documentation](https://qdrant.tech/documentation/)
- [FastAPI Documentation](https://fastapi.tiangolo.com/)

---

**Built with:** Python • LangGraph • Elasticsearch • Qdrant • FastAPI • Docker

**Future Stack:** Rust • Axum • gRPC • Kubernetes
