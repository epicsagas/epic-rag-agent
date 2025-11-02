# Phase 5.1 Quick Start Guide

## 🚀 Starting the Enhanced System

### 1. Update Environment Variables

```bash
# Copy example environment file
cp .env.example .env

# Edit .env and set your values:
# - OPENAI_API_KEY (required for embeddings)
# - POSTGRES_PASSWORD (change from default)
# - JWT_SECRET (change from default)
```

### 2. Build and Start Services

```bash
# Build Rust gateway with new dependencies
cd gateway
cargo build --release
cd ..

# Start all services (including new PostgreSQL)
docker-compose up -d

# View logs
docker-compose logs -f gateway postgres
```

### 3. Verify Services

```bash
# Check all services are running
docker-compose ps

# Should see:
# - epic-rag-gateway (Port 8080)
# - epic-rag-postgres (Port 5432)
# - epic-rag-agent (Port 8000)
# - epic-rag-processor (Port 8081)
# - epic-rag-elasticsearch (Port 9200)
# - epic-rag-qdrant (Ports 6333, 6334)
# - epic-rag-prometheus (Port 9090)
# - epic-rag-grafana (Port 3000)

# Check database
docker exec -it epic-rag-postgres psql -U rag_user -d epic_rag -c "\dt"
```

---

## 🧪 Testing New Features

### Get Authentication Token

```bash
# Login to get JWT token
curl -X POST http://localhost:8080/auth/login \
  -H "Content-Type: application/json" \
  -d '{"username": "admin", "password": "admin"}'

# Save token for subsequent requests
export TOKEN="<your_jwt_token_here>"
```

### Test Conversation API

```bash
# Create conversation
curl -X POST http://localhost:8080/api/v1/conversations \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"title": "My First Conversation", "context": {}}'

# List conversations
curl -X GET http://localhost:8080/api/v1/conversations \
  -H "Authorization: Bearer $TOKEN"

# Get conversation details
curl -X GET http://localhost:8080/api/v1/conversations/<ID> \
  -H "Authorization: Bearer $TOKEN"
```

### Test Document API

```bash
# Create test document
echo "Sample RAG document content" > sample.txt

# Upload document
curl -X POST http://localhost:8080/api/v1/documents \
  -H "Authorization: Bearer $TOKEN" \
  -F "file=@sample.txt" \
  -F "title=Sample Document" \
  -F "description=Test upload" \
  -F "tags=test,sample"

# List documents
curl -X GET http://localhost:8080/api/v1/documents \
  -H "Authorization: Bearer $TOKEN"

# Check document status
curl -X GET http://localhost:8080/api/v1/documents/<ID>/status \
  -H "Authorization: Bearer $TOKEN"
```

### Test WebSocket Chat

Install `wscat` if you don't have it:
```bash
npm install -g wscat
```

Connect and test:
```bash
# Connect to WebSocket endpoint
wscat -c "ws://localhost:8080/ws/chat" -H "Authorization: Bearer $TOKEN"

# Send ping
> {"type":"ping"}

# Send query
> {"type":"query","conversation_id":"<YOUR_CONV_ID>","message":"What is RAG?"}

# You should receive:
# - response_start
# - multiple content_delta messages (streaming)
# - response_end with metadata
```

### Test Config API

```bash
# Get RAG configuration
curl -X GET http://localhost:8080/api/v1/config/rag \
  -H "Authorization: Bearer $TOKEN"

# Update configuration
curl -X PUT http://localhost:8080/api/v1/config/rag \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{
    "retrieval": {
      "max_results": 7,
      "similarity_threshold": 0.75
    }
  }'
```

### Test Analytics API

```bash
# Get usage statistics
curl -X GET "http://localhost:8080/api/v1/analytics/usage?start_date=2025-11-01&end_date=2025-11-02" \
  -H "Authorization: Bearer $TOKEN"

# Get quality metrics for conversation
curl -X GET http://localhost:8080/api/v1/analytics/quality/<CONVERSATION_ID> \
  -H "Authorization: Bearer $TOKEN"
```

---

## 📊 Monitoring

### Prometheus Metrics

```bash
# View gateway metrics
curl http://localhost:8080/metrics

# Access Prometheus UI
open http://localhost:9090

# Access Grafana
open http://localhost:3000
# Default credentials: admin/admin
```

### Database Queries

```bash
# Connect to PostgreSQL
docker exec -it epic-rag-postgres psql -U rag_user -d epic_rag

# View conversations
SELECT id, user_id, title, created_at FROM conversations;

# View messages
SELECT conversation_id, role, content, created_at FROM messages ORDER BY created_at;

# View documents
SELECT id, user_id, title, status, chunks_count FROM documents;

# Exit
\q
```

---

## 🛑 Stopping Services

```bash
# Stop all services
docker-compose down

# Stop and remove volumes (WARNING: deletes all data)
docker-compose down -v
```

---

## 🐛 Common Issues

### Port Already in Use
```
Error: port 5432 is already allocated
```
**Solution**: Change `POSTGRES_PORT` in `.env` or stop conflicting service

### Database Connection Failed
```
Error: Connection refused (os error 61)
```
**Solution**: Wait for PostgreSQL health check to pass
```bash
docker-compose logs postgres
# Wait for "database system is ready to accept connections"
```

### JWT Token Expired
```
401 Unauthorized
```
**Solution**: Get a new token via `/auth/login`

### WebSocket Connection Closed
```
WebSocket closed unexpectedly
```
**Solution**: Check JWT token validity and gateway logs:
```bash
docker-compose logs gateway
```

---

## 📝 API Endpoints Summary

### Public Endpoints
- `GET /health` - Health check
- `GET /metrics` - Prometheus metrics
- `POST /auth/login` - Get JWT token

### Protected Endpoints (require JWT)
- **Documents**:
  - `POST /api/v1/documents` - Upload
  - `GET /api/v1/documents` - List
  - `GET /api/v1/documents/:id` - Get details
  - `GET /api/v1/documents/:id/status` - Get status
  - `DELETE /api/v1/documents/:id` - Delete

- **Conversations**:
  - `POST /api/v1/conversations` - Create
  - `GET /api/v1/conversations` - List
  - `GET /api/v1/conversations/:id` - Get details
  - `GET /api/v1/conversations/:id/messages` - Get messages
  - `DELETE /api/v1/conversations/:id` - Delete

- **Config**:
  - `GET /api/v1/config/rag` - Get config
  - `PUT /api/v1/config/rag` - Update config

- **Analytics**:
  - `GET /api/v1/analytics/usage` - Usage stats
  - `GET /api/v1/analytics/quality/:id` - Quality metrics

- **WebSocket**:
  - `GET /ws/chat` - Real-time chat (requires JWT)

---

## 🎯 Next Steps

1. ✅ Backend is ready! All Phase 5.1 tasks completed
2. 📱 **Start Phase 5.2**: Frontend development
   - Create React project
   - Implement chat interface
   - Build admin dashboard
3. 🔗 **Integration**: Connect frontend to these APIs
4. 🧪 **Testing**: Write comprehensive E2E tests

---

## 📚 Documentation

- [Phase 5.1 Implementation Summary](./claudedocs/PHASE_5_1_IMPLEMENTATION_SUMMARY.md)
- [Design Document](./claudedocs/RAG_ADMIN_CHAT_UI_DESIGN.md)
- [Architecture Diagrams](./claudedocs/ARCHITECTURE_DIAGRAM.md)

---

**Ready to build the frontend!** 🚀
