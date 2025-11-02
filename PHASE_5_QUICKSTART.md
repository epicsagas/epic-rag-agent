# Phase 5 Quick Start Guide

Complete RAG Admin & Chat UI system with backend API and React frontend.

## What's New in Phase 5

Phase 5 adds a complete web interface to the Epic RAG Agent:

### Phase 5.1: Backend (✅ Complete)
- **PostgreSQL** database for conversations, messages, and document metadata
- **WebSocket** support for real-time streaming chat
- **REST API** for document management, configuration, and analytics
- **Rust Gateway** extended with new endpoints and database integration

### Phase 5.2: Frontend (✅ Complete)
- **React TypeScript** app with modern UI
- **Real-time Chat** interface with WebSocket streaming
- **Admin Dashboard** for document upload and configuration
- **Conversation Management** with full history
- **Source Citations** for RAG responses

## Prerequisites

- Docker & Docker Compose
- OpenAI API key (or other LLM provider)
- 8GB RAM minimum
- Ports available: 3001 (frontend), 8080 (gateway), 5432 (postgres)

## Quick Start (Docker)

### 1. Configure Environment

```bash
# Copy environment template
cp .env.example .env

# Edit .env and set your API key
nano .env
# Set: OPENAI_API_KEY=your-key-here
```

### 2. Start All Services

```bash
# Start everything (includes Phase 1-5)
docker-compose up -d

# Check service health
docker-compose ps
```

### 3. Wait for Services

Monitor startup (30-60 seconds):

```bash
# Watch logs
docker-compose logs -f gateway postgres frontend

# Wait for:
# - gateway: "Server running on 0.0.0.0:8080"
# - postgres: "database system is ready to accept connections"
# - frontend: nginx started
```

### 4. Access the Application

**Frontend** (Main App):
- URL: `http://localhost:3001`
- Login: `admin` / `admin123`

**Backend API** (Gateway):
- URL: `http://localhost:8080`
- Health: `http://localhost:8080/health`

**Monitoring** (Optional):
- Grafana: `http://localhost:3000` (admin / admin)
- Prometheus: `http://localhost:9090`

## Quick Start (Development)

### Frontend Development

```bash
# Terminal 1: Start backend services
docker-compose up postgres gateway agent elasticsearch qdrant

# Terminal 2: Start frontend dev server
cd frontend
npm install
npm run dev
# Open: http://localhost:3000
```

### Backend Development

```bash
# Terminal 1: Start dependencies
docker-compose up postgres elasticsearch qdrant

# Terminal 2: Run gateway locally
cd gateway
cargo run

# Terminal 3: Run agent locally
cd agent
poetry install
poetry run python -m epic_rag_agent.main
```

## Usage Guide

### 1. Login

1. Open `http://localhost:3001`
2. Enter credentials: `admin` / `admin123`
3. Click "Sign in"

### 2. Create a Conversation

1. Click "New Chat" button in sidebar
2. Type your first message
3. Press Enter or click "Send"
4. Watch real-time streaming response

### 3. Upload Documents

1. Click "Admin" link (top navigation)
2. Go to "Upload" tab
3. Drag-and-drop a file (PDF, TXT, MD, DOCX)
4. Fill in title and description
5. Add tags (optional)
6. Click "Upload Document"
7. Check "Documents" tab for processing status

### 4. Configure RAG Settings

1. Go to Admin → "Configuration" tab
2. Adjust settings:
   - **Chunking**: Chunk size, overlap, strategy
   - **Retrieval**: Top K, relevance threshold, hybrid weight
   - **Generation**: Model, temperature, max tokens
3. Click "Save Changes"

### 5. View Conversation History

1. Click any conversation in sidebar
2. View full message history
3. See source citations by clicking "X sources"
4. Check token usage and timing metrics
5. Delete conversations via trash icon

## API Testing

### Login and Get Token

```bash
# Login
curl -X POST http://localhost:8080/auth/login \
  -H "Content-Type: application/json" \
  -d '{"username": "admin", "password": "admin123"}'

# Save the token
export TOKEN="<token-from-response>"
```

### Create Conversation

```bash
curl -X POST http://localhost:8080/api/v1/conversations \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"title": "Test Conversation"}'

# Save the conversation_id from response
export CONV_ID="<conversation-id>"
```

### Upload Document

```bash
curl -X POST http://localhost:8080/api/v1/documents \
  -H "Authorization: Bearer $TOKEN" \
  -F "file=@/path/to/document.pdf" \
  -F "title=My Document" \
  -F "description=Test upload" \
  -F 'tags=["test", "demo"]'
```

### List Documents

```bash
curl http://localhost:8080/api/v1/documents?page=1&limit=20 \
  -H "Authorization: Bearer $TOKEN"
```

### Get Configuration

```bash
curl http://localhost:8080/api/v1/config/rag \
  -H "Authorization: Bearer $TOKEN"
```

## WebSocket Testing

Using `websocat`:

```bash
# Install websocat
brew install websocat  # macOS
# or: cargo install websocat

# Connect
websocat "ws://localhost:8080/ws/chat?token=$TOKEN"

# Send ping
{"type":"ping"}

# Send query
{"type":"query","conversation_id":"<conv-id>","message":"What is RAG?"}
```

Using Node.js script (provided):

```bash
node scripts/test-websocket.js
```

## Troubleshooting

### Frontend Not Loading

**Check nginx container**:
```bash
docker logs epic-rag-frontend

# Expected: "start worker process"
```

**Rebuild frontend**:
```bash
docker-compose build frontend
docker-compose up -d frontend
```

### CORS Errors

**Update gateway CORS settings**:
```bash
# Edit .env
CORS_ALLOWED_ORIGINS=http://localhost:3000,http://localhost:3001,http://localhost:8080

# Restart gateway
docker-compose restart gateway
```

### WebSocket Connection Failed

**Check token**:
- Open browser DevTools → Application → Local Storage
- Verify `auth-storage` has valid token

**Check gateway logs**:
```bash
docker logs epic-rag-gateway | grep -i websocket
```

**Test WebSocket manually**:
```bash
# Should return 101 Switching Protocols
curl -i -N \
  -H "Connection: Upgrade" \
  -H "Upgrade: websocket" \
  -H "Sec-WebSocket-Version: 13" \
  -H "Sec-WebSocket-Key: test" \
  "http://localhost:8080/ws/chat?token=$TOKEN"
```

### Database Connection Issues

**Check PostgreSQL**:
```bash
docker logs epic-rag-postgres

# Should see: "database system is ready"
```

**Test connection**:
```bash
docker exec -it epic-rag-postgres psql -U rag_user -d epic_rag -c "\dt"

# Should list tables: conversations, messages, documents, etc.
```

**Run migrations manually**:
```bash
cd gateway
sqlx migrate run --database-url "postgres://rag_user:changeme@localhost:5432/epic_rag"
```

### Upload Not Working

**Check document processor**:
```bash
docker logs epic-rag-processor

# Verify it's running and connected to Elasticsearch/Qdrant
```

**Check job status**:
```bash
curl "http://localhost:8080/api/v1/documents/status/<job-id>" \
  -H "Authorization: Bearer $TOKEN"
```

### Performance Issues

**Check resource usage**:
```bash
docker stats
```

**Optimize Docker**:
```bash
# Increase Docker memory (macOS/Windows)
# Docker Desktop → Settings → Resources → Memory: 8GB+

# Prune unused data
docker system prune -a
```

## Port Reference

| Service | Port | URL |
|---------|------|-----|
| Frontend | 3001 | http://localhost:3001 |
| Gateway | 8080 | http://localhost:8080 |
| Agent | 8000 | http://localhost:8000 |
| Processor | 8081 | http://localhost:8081 |
| PostgreSQL | 5432 | postgres://localhost:5432 |
| Elasticsearch | 9200 | http://localhost:9200 |
| Qdrant | 6333 | http://localhost:6333 |
| Grafana | 3000 | http://localhost:3000 |
| Prometheus | 9090 | http://localhost:9090 |

## Stopping Services

```bash
# Stop all services
docker-compose down

# Stop and remove volumes (clean slate)
docker-compose down -v

# Stop specific service
docker-compose stop frontend
```

## Next Steps

1. **Add Documents**: Upload your knowledge base via Admin → Upload
2. **Ask Questions**: Test RAG with queries about your documents
3. **Monitor Performance**: Check Grafana dashboards for metrics
4. **Customize Config**: Adjust RAG settings for your use case
5. **Review Analytics**: Check usage stats and quality metrics

## Architecture Overview

```
┌─────────────┐
│   Browser   │
│  (port 3001)│
└──────┬──────┘
       │ HTTP/WS
       ↓
┌─────────────┐      ┌──────────────┐
│   Gateway   │─────→│  PostgreSQL  │
│  (port 8080)│      │  (port 5432) │
└──────┬──────┘      └──────────────┘
       │
       ├─────→ Python Agent (LangGraph)
       │       └─→ Elasticsearch (BM25)
       │       └─→ Qdrant (Vectors)
       │
       └─────→ Document Processor
               └─→ OpenAI Embeddings
```

## Additional Resources

- **Main README**: `../README.md`
- **Phase 5.1 Summary**: `claudedocs/PHASE_5_1_IMPLEMENTATION_SUMMARY.md`
- **Design Docs**: `claudedocs/RAG_ADMIN_CHAT_UI_DESIGN.md`
- **Component Specs**: `claudedocs/FRONTEND_COMPONENT_SPECS.md`
- **Frontend README**: `frontend/README.md`
- **Test Guide**: `TEST_GUIDE.md`

## Support

For issues or questions:
1. Check logs: `docker-compose logs <service>`
2. Review documentation in `claudedocs/`
3. Test individual services independently
4. Check GitHub issues (if applicable)
