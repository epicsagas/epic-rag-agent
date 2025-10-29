# Epic RAG Agent - API Reference

**Version**: 2.0 (Phase 2 - Gateway)
**Base URL**: `http://localhost:8080` (Gateway)
**Alternative URL**: `http://localhost:8000` (Direct to Python Agent)

---

## 📡 API 개요

Epic RAG Agent는 두 가지 API 레이어를 제공합니다:

1. **Rust Gateway API** (권장) - 포트 8080
   - JWT 인증 보안
   - Rate limiting
   - CORS 지원
   - 프로덕션 레디

2. **Python Agent API** - 포트 8000
   - 직접 RAG 엔드포인트
   - 개발/테스트용
   - Swagger UI 제공 (`/docs`)

---

## 🔐 인증

### POST /auth/login

JWT 토큰을 발급받습니다.

**요청**:
```bash
curl -X POST http://localhost:8080/auth/login \
  -H "Content-Type: application/json" \
  -d '{
    "username": "testuser",
    "password": "testpass"
  }'
```

**요청 스키마**:
```json
{
  "username": "string",
  "password": "string"
}
```

**응답** (200 OK):
```json
{
  "token": "eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9...",
  "expires_in": 86400
}
```

**응답 필드**:
- `token` (string): JWT 토큰 (Bearer 인증에 사용)
- `expires_in` (number): 토큰 만료 시간 (초 단위, 기본 24시간)

**에러 응답**:
```json
{
  "error": "Invalid credentials",
  "status": 401
}
```

**사용 예시**:
```bash
# 토큰 저장
TOKEN=$(curl -s -X POST http://localhost:8080/auth/login \
  -H "Content-Type: application/json" \
  -d '{"username":"user","password":"pass"}' | jq -r '.token')

echo $TOKEN
```

---

## 💬 RAG 쿼리

### POST /ask

RAG 시스템에 질문하고 답변을 받습니다.

**인증**: ✅ Required (Bearer Token)

**요청**:
```bash
curl -X POST http://localhost:8080/ask \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer $TOKEN" \
  -d '{
    "query": "What is Retrieval-Augmented Generation?",
    "use_hybrid_search": true,
    "top_k": 10,
    "temperature": 0.7
  }'
```

**요청 스키마**:
```json
{
  "query": "string",              // 필수: 사용자 질문
  "use_hybrid_search": boolean,   // 선택: 하이브리드 검색 사용 (기본: true)
  "top_k": number,                // 선택: 검색 결과 개수 (1-100, 기본: 10)
  "temperature": number           // 선택: LLM 온도 (0.0-2.0, 기본: 0.7)
}
```

**요청 제약사항**:
- `query`: 최소 1자, 최대 10,000자
- `top_k`: 1 ~ 100 범위
- `temperature`: 0.0 ~ 2.0 범위

**응답** (200 OK):
```json
{
  "answer": "Retrieval-Augmented Generation (RAG) is...",
  "sources": [
    {
      "content": "RAG combines retrieval and generation...",
      "score": 0.95,
      "metadata": {
        "source": "document_123",
        "page": 5
      }
    }
  ],
  "metadata": {
    "search_type": "hybrid",
    "latency_ms": 234,
    "llm_model": "gpt-4-turbo"
  }
}
```

**응답 필드**:
- `answer` (string): LLM이 생성한 답변
- `sources` (array): 참조된 소스 문서들
  - `content` (string): 문서 내용
  - `score` (number): 관련도 점수 (0.0-1.0)
  - `metadata` (object): 문서 메타데이터
- `metadata` (object): 요청 처리 메타데이터

**에러 응답**:

```json
// 400 Bad Request - 유효하지 않은 요청
{
  "error": "Query cannot be empty",
  "status": 400
}

// 401 Unauthorized - 인증 실패
{
  "error": "Missing Authorization header",
  "status": 401
}

// 429 Too Many Requests - Rate limit 초과
{
  "error": "Rate limit exceeded. Please try again later.",
  "status": 429
}

// 502 Bad Gateway - Python Agent 오류
{
  "error": "Agent returned error: ...",
  "status": 502
}

// 503 Service Unavailable - Agent 연결 불가
{
  "error": "Python agent unavailable",
  "status": 503
}
```

**사용 예시**:

```bash
# 간단한 질문
curl -X POST http://localhost:8080/ask \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"query": "What is RAG?"}'

# 상세 설정
curl -X POST http://localhost:8080/ask \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{
    "query": "Explain hybrid search in RAG systems",
    "use_hybrid_search": true,
    "top_k": 15,
    "temperature": 0.5
  }' | jq
```

---

## 🏥 헬스 체크

### GET /health

시스템 헬스 상태를 확인합니다.

**인증**: ❌ Not Required

**요청**:
```bash
curl http://localhost:8080/health
```

**응답** (200 OK - Healthy):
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

**응답** (200 OK - Degraded):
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

**응답 필드**:
- `status` (string): 전체 시스템 상태
  - `"healthy"`: 모든 서비스 정상
  - `"degraded"`: 일부 서비스 비정상
- `version` (string): Gateway 버전
- `services` (object): 각 서비스별 상태
  - `gateway`: Gateway 자체 상태
  - `python_agent`: Python Agent 상태

**사용 예시**:
```bash
# 간단한 헬스 체크
curl http://localhost:8080/health

# 상태 코드만 확인
curl -s -o /dev/null -w "%{http_code}" http://localhost:8080/health

# jq로 파싱
curl -s http://localhost:8080/health | jq '.services'
```

---

## 📊 메트릭

### GET /metrics

시스템 메트릭을 조회합니다.

**인증**: ❌ Not Required

**요청**:
```bash
curl http://localhost:8080/metrics
```

**응답** (200 OK):
```json
{
  "requests_total": 1523,
  "requests_success": 1498,
  "requests_failed": 25,
  "avg_latency_ms": 245.5
}
```

**응답 필드**:
- `requests_total` (number): 총 요청 수
- `requests_success` (number): 성공한 요청 수
- `requests_failed` (number): 실패한 요청 수
- `avg_latency_ms` (number): 평균 응답 시간 (밀리초)

**참고**: 현재 버전은 placeholder 메트릭을 반환합니다. 프로덕션에서는 Prometheus 통합을 권장합니다.

---

## 🔧 Python Agent API (직접 접근)

개발 및 테스트 목적으로 Python Agent에 직접 접근할 수 있습니다.

**Base URL**: `http://localhost:8000`

### POST /ask

**인증**: ❌ Not Required (개발용)

동일한 요청/응답 스키마를 사용하지만 Gateway 기능 (인증, Rate limiting) 없음

### GET /health

Python Agent 헬스 체크

### GET /docs

**Swagger UI**: 대화형 API 문서

브라우저에서 `http://localhost:8000/docs` 접속

---

## ⚙️ 설정

### Rate Limiting

**기본값**: 60 requests/minute
**설정**: `RATE_LIMIT_RPM` 환경변수

초과 시 응답:
```json
{
  "error": "Rate limit exceeded. Please try again later.",
  "status": 429
}
```

### CORS

**기본 허용 Origin**:
- `http://localhost:3000`
- `http://localhost:8080`

**설정**: `CORS_ALLOWED_ORIGINS` 환경변수

### JWT 토큰

**알고리즘**: HS256
**기본 만료**: 24시간
**설정**: `JWT_EXPIRATION_HOURS` 환경변수

---

## 🌐 환경별 엔드포인트

### 로컬 개발
```
Gateway:  http://localhost:8080
Agent:    http://localhost:8000
```

### Docker Compose
```
Gateway:  http://localhost:8080
Agent:    http://agent:8000 (내부)
```

### 프로덕션 (예시)
```
Gateway:  https://api.yourcompany.com
Agent:    http://rag-agent:8000 (내부)
```

---

## 📝 사용 시나리오

### 시나리오 1: 기본 질의응답

```bash
# 1. 토큰 발급
TOKEN=$(curl -s -X POST http://localhost:8080/auth/login \
  -H "Content-Type: application/json" \
  -d '{"username":"user","password":"pass"}' | jq -r '.token')

# 2. 질문하기
curl -X POST http://localhost:8080/ask \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"query":"What is machine learning?"}' | jq
```

### 시나리오 2: 고급 검색

```bash
# 하이브리드 검색 + 많은 결과 + 낮은 온도 (정확한 답변)
curl -X POST http://localhost:8080/ask \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{
    "query": "Compare BM25 and vector search",
    "use_hybrid_search": true,
    "top_k": 20,
    "temperature": 0.3
  }' | jq
```

### 시나리오 3: 모니터링

```bash
# 헬스 체크
watch -n 5 'curl -s http://localhost:8080/health | jq'

# 메트릭 조회
curl -s http://localhost:8080/metrics | jq
```

---

## 🐛 에러 코드

| 코드 | 의미 | 원인 |
|------|------|------|
| 200 | OK | 성공 |
| 400 | Bad Request | 잘못된 요청 (validation 실패) |
| 401 | Unauthorized | 인증 실패 (토큰 없음/만료/잘못됨) |
| 429 | Too Many Requests | Rate limit 초과 |
| 500 | Internal Server Error | 서버 내부 오류 |
| 502 | Bad Gateway | Python Agent 오류 |
| 503 | Service Unavailable | Python Agent 연결 불가 |

---

## 🔍 문제 해결

### "Missing Authorization header"
```bash
# Authorization 헤더 추가
curl -H "Authorization: Bearer $TOKEN" ...
```

### "Rate limit exceeded"
```bash
# 60초 대기 또는 RATE_LIMIT_RPM 증가
export RATE_LIMIT_RPM=120
```

### "Python agent unavailable"
```bash
# Python Agent 상태 확인
curl http://localhost:8000/health

# Docker 컨테이너 확인
docker-compose ps agent
```

### "Invalid token"
```bash
# 새 토큰 발급
TOKEN=$(curl -s -X POST http://localhost:8080/auth/login \
  -H "Content-Type: application/json" \
  -d '{"username":"user","password":"pass"}' | jq -r '.token')
```

---

## 📚 추가 리소스

- **Gateway README**: `gateway/README.md`
- **Python Agent Swagger**: http://localhost:8000/docs
- **빠른 시작 가이드**: `QUICKSTART.md`
- **Phase 2 구현 문서**: `PHASE2_IMPLEMENTATION.md`
- **전체 아키텍처**: `PLAN.md`

---

## 🔐 보안 모범 사례

1. **토큰 관리**
   - 환경변수에 저장
   - HTTPS 사용 (프로덕션)
   - 정기적으로 갱신

2. **Rate Limiting**
   - 적절한 limit 설정
   - 429 응답 처리

3. **에러 처리**
   - 모든 에러 코드 처리
   - 재시도 로직 구현

4. **JWT Secret**
   - 강력한 secret 사용
   - 정기적으로 변경
   - 환경변수로 관리

---

**API Version**: 2.0
**Last Updated**: 2025-10-29
**Maintained By**: Epic RAG Team
