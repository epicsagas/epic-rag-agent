# Epic RAG Agent - Quick Start Guide

This guide will help you get the Epic RAG system up and running with both Phase 1 (Python Agent) and Phase 2 (Rust Gateway).

## 🚀 Prerequisites

- **Docker & Docker Compose** (for services)
- **Python 3.11+** with Poetry (for Python agent)
- **Rust 1.75+** (for Rust gateway)
- **OpenAI API Key** (for LLM and embeddings)

## 📦 Option 1: Docker Compose (Recommended)

### Step 1: Configure Environment

```bash
# Clone repository
git clone <repository-url>
cd epic-rag-agent

# Set up environment
cp .env.example .env

# Edit .env and add your OpenAI API key
# Required: OPENAI_API_KEY=sk-...
# Optional: JWT_SECRET (auto-generated if not set)
```

### Step 2: Start All Services

```bash
# Start everything: Gateway + Agent + Elasticsearch + Qdrant
docker-compose up -d

# View logs
docker-compose logs -f

# Check status
docker-compose ps
```

### Step 3: Test the System

```bash
# Run integration tests
./test-gateway.sh

# Or manually test:

# 1. Get JWT token
curl -X POST http://localhost:8080/auth/login \
  -H "Content-Type: application/json" \
  -d '{"username":"testuser","password":"testpass"}'

# 2. Use token for queries
export TOKEN="your-jwt-token"

curl -X POST http://localhost:8080/ask \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer $TOKEN" \
  -d '{
    "query": "What is Retrieval-Augmented Generation?",
    "use_hybrid_search": true
  }'
```

## 🛠️ Option 2: Manual Setup

### Step 1: Start Infrastructure Services

```bash
# Start only Elasticsearch and Qdrant
docker-compose up -d elasticsearch qdrant

# Wait for services to be healthy
docker-compose ps
```

### Step 2: Run Python Agent

```bash
cd agent

# Install dependencies
poetry install

# Configure environment
cp .env.example .env
# Add your OPENAI_API_KEY

# Run agent
poetry run uvicorn src.main:app --host 0.0.0.0 --port 8000 --reload
```

### Step 3: Run Rust Gateway

```bash
# In a new terminal
cd gateway

# Configure environment
cp .env.example .env
# Set JWT_SECRET and PYTHON_AGENT_URL

# Build and run
cargo run --release
```

### Step 4: Test Integration

```bash
# Use the test script
./test-gateway.sh
```

## 📊 Service Architecture

Once running, you'll have:

```
Port 8080: Rust API Gateway (Public Entry Point)
    │
    ├─ Authentication (JWT)
    ├─ Rate Limiting
    └─ CORS Protection
          │
          ▼
Port 8000: Python LangGraph Agent
    │
    ├─ RAG Workflow
    └─ LLM Orchestration
          │
          ├─ Port 9200: Elasticsearch (BM25 Search)
          └─ Port 6333: Qdrant (Vector Search)
```

## 🔍 Verification

### Health Checks

```bash
# Gateway health
curl http://localhost:8080/health

# Agent health
curl http://localhost:8000/health
```

### Expected Responses

**Healthy System**:
```json
{
  "status": "healthy",
  "version": "0.1.0",
  "services": {
    "gateway": "healthy",
    "python_agent": "healthy"
  }
}
```

**Degraded System** (if agent is down):
```json
{
  "status": "degraded",
  "version": "0.1.0",
  "services": {
    "gateway": "healthy",
    "python_agent": "unhealthy"
  }
}
```

## 🧪 Complete Workflow Test

```bash
# 1. Authenticate
TOKEN=$(curl -s -X POST http://localhost:8080/auth/login \
  -H "Content-Type: application/json" \
  -d '{"username":"testuser","password":"testpass"}' | jq -r '.token')

# 2. Query with hybrid search
curl -X POST http://localhost:8080/ask \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer $TOKEN" \
  -d '{
    "query": "Explain hybrid search in RAG systems",
    "use_hybrid_search": true,
    "top_k": 10,
    "temperature": 0.7
  }' | jq

# 3. View metrics
curl http://localhost:8080/metrics | jq
```

## 📝 API Documentation

- **Gateway API**: http://localhost:8080 (this guide)
- **Agent API**: http://localhost:8000/docs (Swagger UI)

## 🔧 Troubleshooting

### Gateway won't start

```bash
# Check if port 8080 is available
lsof -i :8080

# View gateway logs
docker-compose logs gateway

# Or if running manually:
cd gateway && RUST_LOG=debug cargo run
```

### Agent won't start

```bash
# Check if port 8000 is available
lsof -i :8000

# View agent logs
docker-compose logs agent

# Verify OpenAI API key
echo $OPENAI_API_KEY
```

### Services not connecting

```bash
# Check network
docker network ls
docker network inspect epic-rag-agent_epic-rag-network

# Restart all services
docker-compose down
docker-compose up -d
```

### Elasticsearch connection issues

```bash
# Check Elasticsearch health
curl http://localhost:9200/_cluster/health

# View Elasticsearch logs
docker-compose logs elasticsearch
```

## 🛑 Stopping Services

```bash
# Stop all services
docker-compose down

# Stop and remove volumes (clean state)
docker-compose down -v

# Stop only gateway and agent (keep data)
docker-compose stop gateway agent
```

## 📚 Next Steps

1. **Explore the API**: Visit http://localhost:8000/docs
2. **Read Documentation**:
   - [Phase 1 Implementation](IMPLEMENTATION_SUMMARY.md)
   - [Phase 2 Implementation](PHASE2_IMPLEMENTATION.md)
   - [Complete Architecture](PLAN.md)
3. **Run Tests**:
   ```bash
   cd agent && make test
   cd gateway && make test
   ```
4. **Performance Testing**: See gateway/README.md for benchmarking

## 🐛 Common Issues

| Issue | Solution |
|-------|----------|
| "Connection refused" to agent | Ensure agent is running and healthy |
| "Invalid token" errors | Re-authenticate to get fresh token |
| "Rate limit exceeded" | Wait 60 seconds or adjust RATE_LIMIT_RPM |
| Elasticsearch timeout | Increase ES heap size in docker-compose.yml |
| "Module not found" in Python | Run `poetry install` in agent directory |

## 💡 Tips

- **Development**: Use `--reload` for auto-restart on code changes
- **Production**: Use `--release` builds and proper JWT secrets
- **Debugging**: Set `RUST_LOG=debug` and `LOG_LEVEL=DEBUG`
- **Performance**: Adjust connection pool sizes and rate limits

---

**Need Help?** Check the [main README](README.md) or [detailed documentation](PLAN.md).
