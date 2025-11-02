# Epic RAG Agent - 빠른 시작 가이드

**버전**: 1.0.0  
**최종 업데이트**: 2025-11-01

이 가이드는 Epic RAG 시스템을 가장 빠르게 시작하는 방법을 제공합니다.

---

## 📋 목차

1. [시스템 요구사항](#-시스템-요구사항)
2. [빠른 시작 (Docker Compose)](#-빠른-시작-docker-compose)
3. [수동 설정](#-수동-설정)
4. [모니터링 접속](#-모니터링-접속)
5. [시스템 테스트](#-시스템-테스트)
6. [문제 해결](#-문제-해결)

---

## 🔧 시스템 요구사항

### 필수 사항
- **Docker** 20.10+ & **Docker Compose** 2.0+
- **최소 8GB RAM** (권장: 16GB)
- **최소 20GB 디스크 공간**
- **OpenAI API Key** (또는 다른 LLM 프로바이더)

### 선택 사항 (로컬 개발)
- **Python** 3.11+ with Poetry
- **Rust** 1.75+
- **Node.js** 18+ (프론트엔드 개발시)

---

## 🚀 빠른 시작 (Docker Compose)

### 1단계: 프로젝트 설정

```bash
# 저장소 클론
git clone <repository-url>
cd epic-rag-agent

# 환경 변수 설정
cp .env.example .env
```

### 2단계: 환경 변수 구성

`.env` 파일을 편집하고 필수 값을 설정하세요:

```bash
# 필수: OpenAI API Key
OPENAI_API_KEY=sk-your-api-key-here

# 선택: 다른 LLM 프로바이더 사용
# LLM_PROVIDER=gemini        # Gemini 사용
# GEMINI_API_KEY=your-key
# 
# LLM_PROVIDER=ollama         # Ollama (로컬) 사용
# OLLAMA_BASE_URL=http://localhost:11434

# JWT Secret (자동 생성되지만 수동 설정 가능)
JWT_SECRET=your-secret-key-here
```

### 3단계: 전체 스택 시작

```bash
# 모든 서비스 시작 (Gateway, Agent, Processor, Elasticsearch, Qdrant, Prometheus, Grafana)
docker-compose up -d

# 로그 확인
docker-compose logs -f

# 서비스 상태 확인
docker-compose ps
```

### 4단계: 서비스 접속

서비스가 시작되면 다음 URL로 접속할 수 있습니다:

| 서비스 | URL | 설명 |
|--------|-----|------|
| **Gateway** | http://localhost:8080 | API 게이트웨이 (공개 엔드포인트) |
| **Agent** | http://localhost:8000/docs | Python Agent (Swagger UI) |
| **Processor** | http://localhost:8081 | 문서 처리 서비스 |
| **Grafana** | http://localhost:3000 | 모니터링 대시보드 (admin/admin) |
| **Prometheus** | http://localhost:9090 | 메트릭 수집 |
| **Elasticsearch** | http://localhost:9200 | 검색 엔진 (BM25) |
| **Qdrant** | http://localhost:6333 | 벡터 데이터베이스 |

---

## 🧪 시스템 테스트

### 헬스 체크

```bash
# Gateway 헬스 체크
curl http://localhost:8080/health

# Agent 헬스 체크
curl http://localhost:8000/health

# Processor 헬스 체크
curl http://localhost:8081/health

# 예상 응답:
# {
#   "status": "healthy",
#   "version": "0.1.0",
#   "services": {
#     "elasticsearch": "healthy",
#     "qdrant": "healthy"
#   }
# }
```

### 완전한 워크플로우 테스트

```bash
# 1. JWT 토큰 발급
TOKEN=$(curl -s -X POST http://localhost:8080/auth/login \
  -H "Content-Type: application/json" \
  -d '{"username":"testuser","password":"testpass"}' \
  | jq -r '.token')

echo "Token: $TOKEN"

# 2. RAG 쿼리 실행
curl -X POST http://localhost:8080/ask \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer $TOKEN" \
  -d '{
    "query": "What is Retrieval-Augmented Generation?",
    "use_hybrid_search": true,
    "top_k": 10
  }' | jq

# 3. 문서 업로드 (Processor)
curl -X POST http://localhost:8081/ingest \
  -H "Content-Type: application/json" \
  -d '{
    "filename": "test.txt",
    "file_content": "'$(echo "This is a test document about RAG." | base64)'",
    "chunking_strategy": "semantic",
    "max_tokens": 512,
    "overlap": 50
  }' | jq
```

---

## 📊 모니터링 접속

### Grafana 대시보드

1. **접속**: http://localhost:3000
2. **로그인**: admin / admin (첫 로그인 시 비밀번호 변경 요청)
3. **대시보드 확인**:
   - **Epic RAG Overview** - 시스템 전체 개요
   - **Gateway Detailed** - API 게이트웨이 상세 메트릭
   - **Processor Detailed** - 문서 처리 메트릭
   - **Agent Detailed** - RAG Agent 메트릭

### Prometheus

1. **접속**: http://localhost:9090
2. **쿼리 예제**:
   ```promql
   # HTTP 요청 비율
   rate(http_requests_total[5m])
   
   # 응답 시간 p95
   histogram_quantile(0.95, http_request_duration_seconds_bucket)
   
   # 에러 비율
   rate(http_requests_total{status=~"5.."}[5m])
   ```

---

## 🛠️ 수동 설정

Docker Compose 대신 각 서비스를 수동으로 실행하려면:

### 1. 인프라 서비스 시작

```bash
# Elasticsearch와 Qdrant만 시작
docker-compose up -d elasticsearch qdrant

# 서비스 준비 대기
sleep 30

# 헬스 체크
curl http://localhost:9200/_cluster/health
curl http://localhost:6333/healthz
```

### 2. Python Agent 실행

```bash
cd agent

# 의존성 설치
poetry install

# 환경 변수 설정
cp .env.example .env
# OPENAI_API_KEY 추가

# Agent 실행
poetry run uvicorn src.main:app --host 0.0.0.0 --port 8000 --reload
```

### 3. Rust Gateway 실행

```bash
# 새 터미널
cd gateway

# 환경 변수 설정
cp .env.example .env
# JWT_SECRET, PYTHON_AGENT_URL 설정

# 빌드 및 실행
cargo run --release
```

### 4. Rust Processor 실행

```bash
# 새 터미널
cd processor

# 환경 변수 설정
export PROCESSOR_OPENAI_API_KEY=sk-...
export PROCESSOR_ELASTICSEARCH_URL=http://localhost:9200
export PROCESSOR_QDRANT_URL=http://localhost:6333

# 빌드 및 실행
cargo run --release
```

---

## 🎯 주요 기능 사용

### 1. 멀티 LLM 프로바이더

시스템은 여러 LLM 프로바이더를 지원합니다:

```bash
# OpenAI 사용 (기본값)
LLM_PROVIDER=openai
LLM_MODEL=gpt-4-turbo-preview
OPENAI_API_KEY=sk-...

# Gemini 사용
LLM_PROVIDER=gemini
LLM_MODEL=gemini-pro
GEMINI_API_KEY=...

# Ollama 사용 (로컬)
LLM_PROVIDER=ollama
LLM_MODEL=llama2
OLLAMA_BASE_URL=http://localhost:11434

# LMStudio 사용 (로컬)
LLM_PROVIDER=lmstudio
LLM_MODEL=local-model
LMSTUDIO_BASE_URL=http://localhost:1234/v1
```

변경 후 Agent 재시작:
```bash
docker-compose restart agent
```

### 2. 하이브리드 검색

시스템은 BM25와 벡터 검색을 결합합니다:

```bash
curl -X POST http://localhost:8080/ask \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{
    "query": "Your question here",
    "use_hybrid_search": true,  # BM25 + Vector
    "top_k": 10,                 # 상위 10개 결과
    "temperature": 0.7           # LLM 온도
  }'
```

### 3. 문서 처리

다양한 파일 형식을 지원합니다:

```bash
# PDF 업로드
curl -X POST http://localhost:8081/ingest \
  -H "Content-Type: application/json" \
  -d '{
    "filename": "document.pdf",
    "file_content": "<base64_encoded_pdf>",
    "chunking_strategy": "semantic",
    "max_tokens": 512,
    "overlap": 50
  }'

# 지원 형식: PDF, DOCX, TXT, MD
# 청킹 전략: semantic, fixed_size, sliding_window
```

---

## 🔍 문제 해결

### 서비스가 시작하지 않는 경우

```bash
# 로그 확인
docker-compose logs <service-name>

# 서비스 재시작
docker-compose restart <service-name>

# 전체 재시작
docker-compose down && docker-compose up -d
```

### 포트 충돌

```bash
# 사용 중인 포트 확인
lsof -i :8080  # Gateway
lsof -i :8000  # Agent
lsof -i :8081  # Processor
lsof -i :3000  # Grafana
lsof -i :9090  # Prometheus

# docker-compose.yml에서 포트 변경
```

### Elasticsearch 연결 오류

```bash
# Elasticsearch 상태 확인
curl http://localhost:9200/_cluster/health

# 로그 확인
docker-compose logs elasticsearch

# 재시작
docker-compose restart elasticsearch
```

### Qdrant 연결 오류

```bash
# Qdrant 상태 확인
curl http://localhost:6333/healthz

# 로그 확인
docker-compose logs qdrant

# 재시작
docker-compose restart qdrant
```

### OpenAI API 오류

```bash
# API 키 확인
echo $OPENAI_API_KEY

# 환경 변수 재설정
export OPENAI_API_KEY=sk-...

# Agent 재시작
docker-compose restart agent
```

### 메모리 부족

```bash
# Docker 메모리 증가 (Docker Desktop 설정)
# 또는 docker-compose.yml에서 리소스 제한 조정

# Elasticsearch 힙 크기 조정
environment:
  - "ES_JAVA_OPTS=-Xms512m -Xmx512m"
```

---

## 🛑 서비스 중지

```bash
# 모든 서비스 중지 (데이터 유지)
docker-compose down

# 모든 서비스 중지 + 볼륨 삭제 (클린 상태)
docker-compose down -v

# 특정 서비스만 중지
docker-compose stop gateway agent
```

---

## 📚 다음 단계

### 추가 학습 자료

1. **상세 가이드**
   - [시스템 아키텍처](PLAN.md)
   - [구현 가이드](IMPLEMENTATION_GUIDE.md)
   - [API 참조](API_REFERENCE.md)
   - [배포 가이드](DEPLOYMENT.md)

2. **기능별 가이드**
   - [멀티 LLM 프로바이더](MULTI_LLM_PROVIDER_GUIDE.md)
   - [모니터링 설정](monitoring/README.md)
   - [Kubernetes 배포](k8s/base/README.md)

3. **개발 가이드**
   - [Gateway 개발](gateway/README.md)
   - [Agent 개발](agent/README.md)
   - [Processor 개발](processor/README.md)

### 테스트 실행

```bash
# Agent 테스트
cd agent
poetry run pytest

# Gateway 테스트
cd gateway
cargo test

# Processor 테스트
cd processor
cargo test

# 통합 테스트
./test-gateway.sh
```

### 성능 테스트

```bash
# 부하 테스트
wrk -t12 -c400 -d30s http://localhost:8080/health

# 벤치마크
cd gateway && make benchmark
```

---

## 💡 유용한 팁

### 개발 모드

```bash
# Agent 자동 리로드
cd agent
poetry run uvicorn src.main:app --reload

# Gateway 디버그 모드
cd gateway
RUST_LOG=debug cargo run

# Processor 디버그 모드
cd processor
RUST_LOG=debug cargo run
```

### 프로덕션 설정

```bash
# 최적화된 빌드
docker-compose -f docker-compose.prod.yml up -d

# Kubernetes 배포
kubectl apply -k k8s/overlays/production/
```

### 메트릭 모니터링

```bash
# Gateway 메트릭
curl http://localhost:8080/metrics

# Agent 메트릭
curl http://localhost:8000/metrics

# Processor 메트릭
curl http://localhost:8081/metrics
```

---

## 🎓 자주 묻는 질문 (FAQ)

### Q: OpenAI API 키가 없는데 테스트할 수 있나요?

**A**: 네, Ollama나 LMStudio를 사용하여 로컬에서 실행할 수 있습니다:

```bash
# Ollama 설치 및 실행
curl https://ollama.ai/install.sh | sh
ollama pull llama2

# 환경 변수 설정
LLM_PROVIDER=ollama
LLM_MODEL=llama2
```

### Q: 시스템 요구사항을 낮출 수 있나요?

**A**: 네, 로컬 LLM을 사용하거나 서비스를 선택적으로 실행할 수 있습니다:

```bash
# 필수 서비스만 실행
docker-compose up -d elasticsearch qdrant agent
```

### Q: 커스텀 문서를 추가하려면?

**A**: Processor API를 사용하세요:

```bash
# Base64로 인코딩
BASE64_CONTENT=$(cat your-file.pdf | base64)

# 업로드
curl -X POST http://localhost:8081/ingest \
  -H "Content-Type: application/json" \
  -d "{
    \"filename\": \"your-file.pdf\",
    \"file_content\": \"$BASE64_CONTENT\",
    \"chunking_strategy\": \"semantic\"
  }"
```

### Q: Grafana 대시보드가 "No Data"를 표시합니다.

**A**: 먼저 실제 트래픽을 생성하세요:

```bash
# 쿼리 실행하여 메트릭 생성
TOKEN=$(curl -s -X POST http://localhost:8080/auth/login \
  -H "Content-Type: application/json" \
  -d '{"username":"testuser","password":"testpass"}' | jq -r '.token')

# 여러 번 쿼리 실행
for i in {1..10}; do
  curl -X POST http://localhost:8080/ask \
    -H "Authorization: Bearer $TOKEN" \
    -H "Content-Type: application/json" \
    -d '{"query": "Test query '$i'"}' 
  sleep 2
done
```

---

## 📞 지원 및 문의

- **문제 보고**: GitHub Issues
- **문서**: 프로젝트 루트의 `*.md` 파일들
- **로그 확인**: `docker-compose logs -f`

---

**마지막 업데이트**: 2025-11-01  
**버전**: 1.0.0  
**AI 생성 콘텐츠**: 이 문서는 AI가 생성했습니다. 실제 사용 전 검토가 필요합니다.
