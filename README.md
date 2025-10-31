# Epic RAG Agent

> **Hybrid Rust + Python Enterprise RAG System**
>
> A high-performance, production-ready Retrieval-Augmented Generation (RAG) platform combining Rust's performance with Python's flexibility.

[![Python 3.11+](https://img.shields.io/badge/python-3.11+-blue.svg)](https://www.python.org/downloads/)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

## 📋 Overview

This project implements an enterprise-grade RAG system with a phased development approach:

- **Phase 1** ✅ (Complete): Python LangGraph agent with hybrid search
- **Phase 2** ✅ (Complete): Rust API Gateway with JWT authentication
- **Phase 3** ✅ (Complete): Rust Document Processor - Production Ready
- **Phase 4** ✅ (Complete): Monitoring, K8s Deployment & CI/CD Pipeline

See [PLAN.md](PLAN.md) for architecture and [PHASE4_SUMMARY.md](PHASE4_SUMMARY.md) for Phase 4 details.

## 🎯 Key Features

### Phase 1 Implementation ✅

- **Hybrid Search**: Combines Elasticsearch (BM25) + Qdrant (vector similarity) for superior retrieval
- **LangGraph Orchestration**: Stateful workflow management for complex RAG pipelines
- **FastAPI Server**: Production-ready REST API with `/ask` endpoint
- **OpenAI Integration**: GPT-4 Turbo for generation, text-embedding-3-small for embeddings
- **Docker Support**: Complete containerized development environment
- **Testing Suite**: Comprehensive unit and integration tests

### Phase 4 Implementation ✅ (100% Complete)

- **Prometheus Metrics**: Real-time monitoring for all services with `/metrics` endpoints
- **Grafana Dashboards**: 4 comprehensive dashboards with 40+ panels
- **Alerting Rules**: 50+ production-ready alert rules across 8 categories
- **Recording Rules**: 30+ performance optimization rules
- **Alertmanager**: Complete alert routing with Email + Slack integration
- **Kubernetes Manifests**: Production-grade K8s deployments (Base + Staging + Production)
- **CI/CD Pipeline**: GitHub Actions for automated testing, building, security scanning, and deployment
- **Docker Compose Enhancement**: Integrated Prometheus, Grafana, and Alertmanager
- **Health Probes**: Liveness and readiness checks for all services
- **Security Hardening**: Production security checklist, secrets management, network policies

## 🚀 Quick Start

### 자동 설치 (권장)

```bash
# 1. 저장소 클론
git clone <repository-url>
cd epic-rag-agent

# 2. 자동 설치 스크립트 실행
./setup.sh

# 3. 서비스 시작
docker-compose up -d

# 4. 테스트
./test-gateway.sh
```

자세한 내용은 [SETUP_GUIDE.md](SETUP_GUIDE.md)를 참조하세요.

### 수동 설치

**Prerequisites:**
- Python 3.11+
- Poetry (for dependency management)
- Rust 1.75+
- Docker & Docker Compose
- OpenAI API key

**Installation:**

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

3. **Install Python dependencies:**
   ```bash
   cd agent && poetry install && cd ..
   ```

4. **Build Rust gateway:**
   ```bash
   cd gateway && cargo build --release && cd ..
   ```

5. **Start services:**
   ```bash
   docker-compose up -d
   ```

### API Usage

**1. Get authentication token:**
```bash
TOKEN=$(curl -s -X POST http://localhost:8080/auth/login \
  -H "Content-Type: application/json" \
  -d '{"username":"testuser","password":"testpass"}' | jq -r '.token')
```

**2. Query the RAG system:**
```bash
curl -X POST http://localhost:8080/ask \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{
    "query": "What is Retrieval-Augmented Generation?",
    "use_hybrid_search": true
  }'
```

**3. Health check:**
```bash
curl http://localhost:8080/health
```

**Documentation:**
- Gateway API: [API_REFERENCE.md](API_REFERENCE.md) (한글)
- Python Agent: http://localhost:8000/docs (Swagger UI)

## 🏗️ Architecture

### System Components

```
┌─────────────────────────────────────────────┐
│              Client / Frontend              │
└──────────────────┬──────────────────────────┘
                   │ HTTP/JSON
┌──────────────────▼──────────────────────────┐
│         Python LangGraph Agent              │
│  ┌──────────────────────────────────────┐   │
│  │      RAG Workflow Orchestration      │   │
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
├── agent/                    # Phase 1: Python Agent ✅
│   ├── src/
│   │   ├── main.py          # FastAPI app + Prometheus metrics
│   │   ├── workflows/       # LangGraph RAG workflow
│   │   ├── connectors/      # ES + Qdrant clients
│   │   ├── models/          # Pydantic schemas
│   │   └── config/          # Settings management
│   ├── tests/               # Test suite
│   ├── pyproject.toml       # Poetry dependencies
│   └── Dockerfile
├── gateway/                  # Phase 2: Rust Gateway ✅
│   └── src/main.rs          # Prometheus integrated
├── processor/                # Phase 3: Rust Processor ✅
│   └── src/main.rs          # Prometheus integrated
├── k8s/                      # Phase 4: Kubernetes ✅
│   ├── base/                # Base manifests
│   │   ├── *-deployment.yaml
│   │   ├── *-service.yaml
│   │   ├── *-hpa.yaml
│   │   └── network-policy.yaml
│   └── overlays/            # Environment-specific
│       ├── staging/
│       └── production/
├── monitoring/               # Phase 4: Monitoring ✅
│   ├── prometheus/
│   └── grafana/
├── .github/workflows/        # Phase 4: CI/CD ✅
│   ├── ci.yml
│   └── deploy.yml
├── docker-compose.yml        # Development environment
├── Makefile                  # Development commands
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

### ✅ Phase 1: Python RAG Prototype (Completed)
- [x] LangGraph workflow implementation
- [x] Elasticsearch + Qdrant integration
- [x] Hybrid search with RRF
- [x] FastAPI server with `/ask` endpoint
- [x] Docker Compose environment
- [x] Testing suite

### ✅ Phase 2: Rust API Gateway (Completed)
- [x] Axum web framework with Tokio runtime
- [x] JWT authentication with Bearer tokens
- [x] Rate limiting (token bucket algorithm)
- [x] CORS support with configurable origins
- [x] Request routing to Python agent with connection pooling
- [x] Health check and metrics endpoints
- [x] Docker integration with multi-stage build
- [x] Comprehensive testing suite

### ✅ Phase 3: Rust Document Processor (COMPLETE - Production Ready)
- [x] Project structure and foundation (~950 LOC, 21 tests)
- [x] Complete data models with 15 unit tests
- [x] Configuration management system
- [x] Error handling with HTTP mapping
- [x] Async trait interfaces
- [x] Docker configuration
- [x] **File parsing system (PDF, DOCX, TXT, MD)** (~470 LOC, 10 tests)
- [x] **All chunking strategies (semantic, fixed-size, sliding window)** (~800 LOC, 20 tests)
- [x] **Tokenizer integration (tiktoken-rs)** (~100 LOC, 4 tests)
- [x] **Parser & Chunker factories** (auto-selection)
- [x] **OpenAI embedder with batch processing** (~280 LOC, 5 tests)
- [x] **Elasticsearch storage client** (~250 LOC, 1 test)
- [x] **Qdrant storage client** (~250 LOC, 1 test)
- [x] **Storage manager with transaction semantics** (~180 LOC, 1 test)
- [x] **REST API endpoints (ingest, status, delete, health)** (~441 LOC, 6 tests)
- [x] **Complete main.rs integration** (~122 LOC)

**Current Status**: Complete end-to-end pipeline with 70+ unit tests (85%+ coverage), 4,200+ LOC

See [PHASE3_COMPLETE_STATUS.md](PHASE3_COMPLETE_STATUS.md) for complete details.

### ✅ Phase 4: Monitoring, Deployment & Operations (100% COMPLETE)
- [x] **Prometheus monitoring** - Real-time metrics for all 3 services (Gateway, Processor, Agent)
- [x] **Grafana dashboards** - 4 comprehensive dashboards (Overview + 3 detailed service dashboards)
- [x] **Alerting Rules** - 50+ production-ready alert rules across 8 categories
- [x] **Recording Rules** - 30+ performance optimization rules
- [x] **Alertmanager** - Complete alert routing with Email + Slack integration
- [x] **Kubernetes deployment** - Production-ready manifests (Base + Staging + Production overlays)
- [x] **CI/CD pipeline** - Automated testing, building, security scanning, and deployment via GitHub Actions
- [x] **Docker Compose enhancement** - Integrated Prometheus, Grafana, and Alertmanager
- [x] **Health probes** - Liveness and readiness checks for all services
- [x] **Security hardening** - Production security checklist (40+ items), secrets management, network policies
- [x] **Complete documentation** - 2,500+ lines of comprehensive documentation

See [PHASE4_SUMMARY.md](PHASE4_SUMMARY.md) and [PHASE4_FINAL_COMPLETE.md](PHASE4_FINAL_COMPLETE.md) for complete details.

### 🚀 Phase 5: Future Enhancements (Planned)
- [ ] **gRPC inter-service communication** - Replace HTTP with gRPC for service mesh
- [ ] **Multi-model LLM support** - Support for Claude, Gemini, local LLMs (Ollama)
- [ ] **Performance optimization** - Caching layer (Redis), Circuit Breakers, Connection pooling enhancements
- [ ] **Distributed tracing** - OpenTelemetry + Jaeger integration
- [ ] **Advanced search** - Hybrid search refinements, re-ranking, query expansion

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

### 시작하기
- **[SETUP_GUIDE.md](SETUP_GUIDE.md)** - 상세 설치 가이드 (한글)
- **[QUICKSTART.md](QUICKSTART.md)** - 빠른 시작 가이드
- **[API_REFERENCE.md](API_REFERENCE.md)** - API 레퍼런스 (한글)

### 아키텍처
- **[PLAN.md](PLAN.md)** - 전체 기술 아키텍처
- **[IMPLEMENTATION_STATUS.md](IMPLEMENTATION_STATUS.md)** - 구현 현황

### 구현 상세
- **[IMPLEMENTATION_SUMMARY.md](IMPLEMENTATION_SUMMARY.md)** - Phase 1 구현
- **[PHASE2_IMPLEMENTATION.md](PHASE2_IMPLEMENTATION.md)** - Phase 2 구현
- **[PHASE2_SUMMARY.md](PHASE2_SUMMARY.md)** - Phase 2 상세 요약
- **[PHASE3_IMPLEMENTATION.md](PHASE3_IMPLEMENTATION.md)** - Phase 3 계획
- **[PHASE3_SUMMARY.md](PHASE3_SUMMARY.md)** - Phase 3 Foundation
- **[PHASE3_IMPLEMENTATION_STATUS.md](PHASE3_IMPLEMENTATION_STATUS.md)** - Phase 3 중간 상태
- **[PHASE3_FINAL_STATUS.md](PHASE3_FINAL_STATUS.md)** - Phase 3 최종 상태 (60% 완료)
- **[gateway/README.md](gateway/README.md)** - Gateway 문서
- **[processor/README.md](processor/README.md)** - Processor 문서
- **[agent/README.md](agent/README.md)** - Agent 문서

### 테스트
- **[gateway/TEST_REPORT.md](gateway/TEST_REPORT.md)** - 테스트 리포트
- **[test-gateway.sh](test-gateway.sh)** - 통합 테스트 스크립트

### API 문서
- **Gateway**: [API_REFERENCE.md](API_REFERENCE.md)
- **Agent**: http://localhost:8000/docs (실행 시)

## 🔗 References

- [LangChain Documentation](https://python.langchain.com/)
- [LangGraph Documentation](https://langchain-ai.github.io/langgraph/)
- [Elasticsearch Guide](https://www.elastic.co/guide/en/elasticsearch/reference/current/index.html)
- [Qdrant Documentation](https://qdrant.tech/documentation/)
- [FastAPI Documentation](https://fastapi.tiangolo.com/)

---

**Built with:** Python • LangGraph • Elasticsearch • Qdrant • FastAPI • Docker

**Future Stack:** Rust • Axum • gRPC • Kubernetes
