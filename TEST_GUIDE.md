# Phase 5.1 Testing Guide

Complete guide for testing the Phase 5.1 backend implementation.

---

## 🚀 Quick Test

```bash
# 1. Verify build
./scripts/verify-build.sh

# 2. Start services
docker-compose up -d

# 3. Run full test suite
./scripts/test-phase-5-1.sh

# 4. Test WebSocket (optional)
node ./scripts/test-websocket.js
```

---

## 📋 Prerequisites

### Required
- Docker and Docker Compose
- curl
- bash

### Optional
- Node.js (for WebSocket testing)
- PostgreSQL client (psql)
- wscat (`npm install -g wscat`)

---

## 🔧 Step-by-Step Testing

### Step 1: Build Verification

```bash
cd /path/to/epic-rag-agent

# Verify Rust compilation
./scripts/verify-build.sh
```

**Expected Output:**
```
✓ Rust is installed
✓ Development build successful
✓ cargo check passed
✓ Release build successful
✓ Found 1 migration file(s)
🎉 Phase 5.1 backend is ready to run!
```

**Troubleshooting:**
- **Compilation errors**: Check that all files were created correctly
- **Missing dependencies**: Run `cargo update` in gateway directory
- **sqlx errors**: Ensure DATABASE_URL is set or skip offline mode

### Step 2: Start Services

```bash
# Make sure .env is configured
cp .env.example .env
# Edit .env and set: OPENAI_API_KEY, POSTGRES_PASSWORD, JWT_SECRET

# Start all services
docker-compose up -d

# Wait for services to be healthy (30-60 seconds)
docker-compose ps
```

**Expected Services:**
- epic-rag-gateway (healthy)
- epic-rag-postgres (healthy)
- epic-rag-agent (running)
- epic-rag-processor (running)
- epic-rag-elasticsearch (healthy)
- epic-rag-qdrant (running)

**Check Logs:**
```bash
# Gateway logs
docker-compose logs -f gateway

# Should see:
# "Database connection pool created"
# "Gateway server starting on 0.0.0.0:8080"
```

**Troubleshooting:**
- **Gateway crashes**: Check DATABASE_URL environment variable
- **PostgreSQL not ready**: Wait longer for health check
- **Port conflicts**: Change ports in .env file

### Step 3: Database Verification

```bash
# Connect to PostgreSQL
docker exec -it epic-rag-postgres psql -U rag_user -d epic_rag

# List tables
\dt

# Expected output:
# conversations, messages, documents, usage_stats, quality_metrics

# Check a table structure
\d conversations

# Exit
\q
```

**Verify Migrations:**
```bash
# Check migrations were applied
docker exec -it epic-rag-postgres psql -U rag_user -d epic_rag -c "SELECT COUNT(*) FROM conversations;"

# Should return: 0 (empty table, but exists)
```

### Step 4: API Testing

#### Automated Test Suite

```bash
./scripts/test-phase-5-1.sh
```

**Expected Output:**
```
==================================================
PHASE 5.1 BACKEND TEST SUITE
==================================================

1. Checking Prerequisites
✓ PASS: Docker is installed
✓ PASS: Docker Compose is available
✓ PASS: curl is installed

2. Checking Services
✓ PASS: Gateway is running
✓ PASS: PostgreSQL is running

3. Authentication
✓ PASS: JWT token obtained

4. Testing Conversations API
✓ PASS: Create conversation (Status: 201)
✓ PASS: List conversations (Status: 200)
✓ PASS: Get conversation details (Status: 200)

5. Testing Documents API
✓ PASS: Document uploaded (ID: ...)
✓ PASS: List documents (Status: 200)
✓ PASS: Get document details (Status: 200)
✓ PASS: Get document status (Status: 200)

6. Testing Config API
✓ PASS: Get RAG config (Status: 200)
✓ PASS: Update RAG config (Status: 200)

7. Testing Analytics API
✓ PASS: Get usage analytics (Status: 200)
✓ PASS: Get quality metrics (Status: 200)

8. Testing Metrics Endpoint
✓ PASS: Prometheus metrics available

9. Cleanup
✓ PASS: Delete conversation (Status: 204)
✓ PASS: Delete document (Status: 200)

TEST SUMMARY
Tests Passed: 16
Tests Failed: 0
Total Tests: 16
Success Rate: 100%

🎉 ALL TESTS PASSED! Phase 5.1 backend is working correctly.
```

#### Manual API Testing

**Get JWT Token:**
```bash
curl -X POST http://localhost:8080/auth/login \
  -H "Content-Type: application/json" \
  -d '{"username":"admin","password":"admin"}'

# Save token
export TOKEN="<your_token_here>"
```

**Test Conversations:**
```bash
# Create
curl -X POST http://localhost:8080/api/v1/conversations \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"title":"Test","context":{}}'

# List
curl -X GET http://localhost:8080/api/v1/conversations \
  -H "Authorization: Bearer $TOKEN"
```

**Test Documents:**
```bash
# Create test file
echo "Test document content" > test.txt

# Upload
curl -X POST http://localhost:8080/api/v1/documents \
  -H "Authorization: Bearer $TOKEN" \
  -F "file=@test.txt" \
  -F "title=Test Doc" \
  -F "tags=test"

# List
curl -X GET http://localhost:8080/api/v1/documents \
  -H "Authorization: Bearer $TOKEN"
```

**Test Config:**
```bash
# Get config
curl -X GET http://localhost:8080/api/v1/config/rag \
  -H "Authorization: Bearer $TOKEN" | jq

# Update config
curl -X PUT http://localhost:8080/api/v1/config/rag \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"retrieval":{"max_results":7}}'
```

**Test Analytics:**
```bash
# Usage stats
curl -X GET "http://localhost:8080/api/v1/analytics/usage" \
  -H "Authorization: Bearer $TOKEN" | jq

# Quality metrics (replace <id>)
curl -X GET "http://localhost:8080/api/v1/analytics/quality/<conversation_id>" \
  -H "Authorization: Bearer $TOKEN" | jq
```

### Step 5: WebSocket Testing

#### Automated WebSocket Test

```bash
# Install dependencies (first time only)
npm install ws node-fetch@2

# Run WebSocket test
node ./scripts/test-websocket.js
```

**Expected Output:**
```
========================================
PHASE 5.1 WEBSOCKET TEST SUITE
========================================

🧪 TEST: Getting JWT token...
✓ PASS: JWT token obtained

🧪 TEST: Creating test conversation...
✓ PASS: Conversation created: <id>

🧪 TEST: Testing WebSocket connection...
✓ PASS: WebSocket connected
✓ PASS: Pong received

🧪 TEST: Sending query message...
✓ PASS: Response started
ℹ INFO: Message ID: <id>

Retrieval Augmented Generation (RAG) is...
[streaming response]

✓ PASS: Response completed
ℹ INFO: Sources: 5
ℹ INFO: Total tokens: 1500
ℹ INFO: Retrieval time: 120ms
ℹ INFO: Generation time: 1200ms

========================================
WEBSOCKET TEST SUMMARY
========================================
Tests Passed: 6
Tests Failed: 0
Messages Received: 8

🎉 WebSocket tests PASSED!
```

#### Manual WebSocket Test with wscat

```bash
# Install wscat
npm install -g wscat

# Get token first
TOKEN=$(curl -s -X POST http://localhost:8080/auth/login \
  -H "Content-Type: application/json" \
  -d '{"username":"admin","password":"admin"}' \
  | jq -r '.token')

# Connect
wscat -c "ws://localhost:8080/ws/chat" -H "Authorization: Bearer $TOKEN"

# Connected!
# Send ping
> {"type":"ping"}

# Expected response:
< {"type":"pong","timestamp":"2025-11-02T12:00:00Z"}

# Send query (replace <conversation_id>)
> {"type":"query","conversation_id":"<id>","message":"What is RAG?"}

# Expected responses:
< {"type":"response_start","message_id":"...","conversation_id":"..."}
< {"type":"content_delta","message_id":"...","delta":"RAG is..."}
< {"type":"content_delta","message_id":"...","delta":" a technique..."}
< {"type":"response_end","message_id":"...","metadata":{...}}

# Close
> Ctrl+C
```

---

## 🐛 Common Issues & Solutions

### Issue: "Database connection failed"
```
Error: Connection refused (os error 61)
```

**Solutions:**
1. Check PostgreSQL is running: `docker-compose ps postgres`
2. Wait for health check: `docker-compose logs postgres`
3. Verify DATABASE_URL in .env
4. Restart services: `docker-compose restart gateway postgres`

### Issue: "JWT token invalid"
```
401 Unauthorized
```

**Solutions:**
1. Token expired (24h default) - get new token
2. Token malformed - check copy/paste
3. Wrong JWT_SECRET in .env vs what was used to create token

### Issue: "WebSocket connection closed immediately"
```
WebSocket closed unexpectedly
```

**Solutions:**
1. Invalid JWT token - get fresh token
2. Gateway not running - check `docker-compose ps gateway`
3. CORS issues - check CORS_ALLOWED_ORIGINS in .env

### Issue: "sqlx migration error"
```
Error: Migration checksum mismatch
```

**Solutions:**
1. Reset database:
```bash
docker-compose down -v
rm -rf data/postgres
docker-compose up -d postgres
```

2. Wait for health check before starting gateway:
```bash
docker-compose up -d postgres
# Wait 30 seconds
docker-compose up -d gateway
```

### Issue: "Compilation errors"
```
error[E0433]: failed to resolve: use of undeclared crate or module
```

**Solutions:**
1. Clean and rebuild:
```bash
cd gateway
cargo clean
cargo build --release
```

2. Update dependencies:
```bash
cargo update
```

3. Check Cargo.toml has all required dependencies

---

## 📊 Monitoring During Tests

### View Logs
```bash
# All services
docker-compose logs -f

# Specific service
docker-compose logs -f gateway
docker-compose logs -f postgres

# Last 100 lines
docker-compose logs --tail=100 gateway
```

### Check Metrics
```bash
# Prometheus metrics
curl http://localhost:8080/metrics

# Look for:
# - http_requests_total
# - http_request_duration_seconds
# - Database connection metrics
```

### Monitor Database
```bash
# Active connections
docker exec -it epic-rag-postgres psql -U rag_user -d epic_rag \
  -c "SELECT count(*) FROM pg_stat_activity;"

# Table counts
docker exec -it epic-rag-postgres psql -U rag_user -d epic_rag \
  -c "SELECT
        'conversations' as table, COUNT(*) as count FROM conversations
      UNION ALL
      SELECT 'messages', COUNT(*) FROM messages
      UNION ALL
      SELECT 'documents', COUNT(*) FROM documents;"
```

---

## ✅ Success Criteria

Phase 5.1 implementation is successful if:

- [x] All services start without errors
- [x] Database migrations apply successfully
- [x] All 5 tables created (conversations, messages, documents, usage_stats, quality_metrics)
- [x] JWT authentication works
- [x] All REST API endpoints return expected status codes
- [x] WebSocket connection establishes and streams responses
- [x] Data persists across gateway restarts
- [x] Prometheus metrics are exposed
- [x] No memory leaks or connection pool exhaustion

**Minimum Requirements:**
- 15/16 tests passing in automated suite
- WebSocket establishes connection and receives messages
- Database queries execute without errors

---

## 🔄 Continuous Testing

For development, use watch mode:

```bash
# Watch Rust code changes
cd gateway
cargo watch -x check -x test

# Watch logs in another terminal
docker-compose logs -f gateway

# Auto-run tests on changes
while true; do
  ./scripts/test-phase-5-1.sh
  sleep 60
done
```

---

## 📝 Test Report Template

After testing, document results:

```markdown
# Phase 5.1 Test Report

**Date**: 2025-11-02
**Tester**: [Your Name]

## Environment
- OS: macOS/Linux/Windows
- Docker: [version]
- Rust: [version]

## Test Results

### Build Verification
- [ ] Rust compilation: PASS/FAIL
- [ ] Dependencies resolved: PASS/FAIL
- [ ] Migrations present: PASS/FAIL

### Service Health
- [ ] Gateway: PASS/FAIL
- [ ] PostgreSQL: PASS/FAIL
- [ ] All services running: PASS/FAIL

### API Tests
- [ ] Authentication: PASS/FAIL
- [ ] Conversations API: PASS/FAIL
- [ ] Documents API: PASS/FAIL
- [ ] Config API: PASS/FAIL
- [ ] Analytics API: PASS/FAIL

### WebSocket Tests
- [ ] Connection established: PASS/FAIL
- [ ] Ping/Pong: PASS/FAIL
- [ ] Query streaming: PASS/FAIL

### Overall Result
- Tests Passed: X/16
- Tests Failed: Y/16
- **Status**: PASS/FAIL

## Issues Found
1. [Issue description]
2. [Issue description]

## Notes
[Additional observations]
```

---

## 🎯 Next Steps After Testing

Once all tests pass:

1. ✅ **Phase 5.1 Complete** - Backend foundation is solid
2. 📱 **Begin Phase 5.2** - Frontend development
3. 🔄 **Integration** - Connect React UI to these APIs
4. 🧪 **E2E Testing** - Full stack integration tests

---

**Happy Testing!** 🚀

If you encounter issues not covered here, check:
- [Implementation Summary](./claudedocs/PHASE_5_1_IMPLEMENTATION_SUMMARY.md)
- [Design Document](./claudedocs/RAG_ADMIN_CHAT_UI_DESIGN.md)
- Gateway logs: `docker-compose logs gateway`
