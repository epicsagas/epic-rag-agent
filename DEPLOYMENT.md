# Epic RAG Agent - 배포 가이드

## 🚀 빠른 배포

### 1. 환경 변수 설정

```bash
# .env 파일 생성
cp .env.example .env

# .env 파일 수정 (필수!)
nano .env
```

**필수 환경 변수**:
```bash
# OpenAI API Key (필수!)
OPENAI_API_KEY=sk-your-api-key-here

# JWT Secret (프로덕션에서 변경 필요)
JWT_SECRET=change-this-secret-in-production
```

### 2. Docker Compose로 전체 시스템 실행

```bash
# 모든 서비스 빌드 및 시작
docker-compose up -d

# 로그 확인
docker-compose logs -f

# 특정 서비스 로그만 확인
docker-compose logs -f processor
docker-compose logs -f gateway
docker-compose logs -f agent
```

### 3. 서비스 확인

```bash
# Processor 헬스 체크
curl http://localhost:8081/health

# Gateway 헬스 체크
curl http://localhost:8080/health

# Agent 헬스 체크
curl http://localhost:8000/health
```

### 4. 서비스 중지

```bash
# 모든 서비스 중지
docker-compose down

# 볼륨까지 삭제 (데이터 초기화)
docker-compose down -v
```

---

## 📋 서비스 구성

### 실행되는 서비스들:

| 서비스 | 포트 | 설명 |
|--------|------|------|
| **processor** | 8081 | Rust 문서 처리기 (Phase 3) |
| **gateway** | 8080 | Rust API 게이트웨이 (Phase 2) |
| **agent** | 8000 | Python RAG 에이전트 (Phase 1) |
| **elasticsearch** | 9222 | BM25 검색 엔진 |
| **qdrant** | 6333 | 벡터 데이터베이스 |

### 서비스 간 통신:

```
Client
  ↓
Gateway (8080) - JWT 인증, Rate Limiting
  ├→ Processor (8081) - 문서 업로드 및 처리
  └→ Agent (8000) - RAG 쿼리
       ├→ Elasticsearch (9200) - BM25 검색
       └→ Qdrant (6333) - 벡터 검색
```

---

## 🔧 개별 서비스 빌드 및 실행

### Processor만 실행

```bash
# Processor 빌드
docker-compose build processor

# Processor만 시작
docker-compose up -d processor

# Processor 재시작
docker-compose restart processor
```

### Gateway만 실행

```bash
docker-compose up -d gateway
```

### Agent만 실행

```bash
docker-compose up -d agent
```

---

## 📝 API 사용 예제

### 1. Gateway를 통한 인증

```bash
# 로그인하여 JWT 토큰 받기
TOKEN=$(curl -s -X POST http://localhost:8080/auth/login \
  -H "Content-Type: application/json" \
  -d '{"username":"testuser","password":"testpass"}' | jq -r '.token')

echo "Token: $TOKEN"
```

### 2. Processor를 통한 문서 업로드

```bash
# 문서 업로드 (직접)
curl -X POST http://localhost:8081/ingest \
  -H "Content-Type: application/json" \
  -d '{
    "filename": "test.txt",
    "file_content": "'"$(echo 'This is a test document for RAG system.' | base64)"'",
    "chunking_strategy": "Semantic",
    "max_tokens": 512,
    "overlap": 50
  }'

# 또는 Gateway를 통해 (인증 필요)
curl -X POST http://localhost:8080/ingest \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{
    "filename": "test.txt",
    "file_content": "'"$(echo 'This is a test document for RAG system.' | base64)"'",
    "chunking_strategy": "Semantic",
    "max_tokens": 512,
    "overlap": 50
  }'
```

### 3. Agent를 통한 RAG 쿼리

```bash
# Gateway를 통해 쿼리 (인증 필요)
curl -X POST http://localhost:8080/ask \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{
    "query": "What is RAG?",
    "use_hybrid_search": true
  }'

# 또는 Agent에 직접 쿼리
curl -X POST http://localhost:8000/ask \
  -H "Content-Type: application/json" \
  -d '{
    "query": "What is RAG?",
    "use_hybrid_search": true
  }'
```

---

## 🛠️ 트러블슈팅

### 서비스가 시작되지 않는 경우

```bash
# 컨테이너 상태 확인
docker-compose ps

# 특정 서비스 로그 확인
docker-compose logs processor

# 컨테이너 재시작
docker-compose restart processor
```

### Elasticsearch 연결 오류

```bash
# Elasticsearch 헬스 체크
curl http://localhost:9222/_cluster/health

# Elasticsearch 로그 확인
docker-compose logs elasticsearch

# Elasticsearch 재시작
docker-compose restart elasticsearch
```

### Qdrant 연결 오류

```bash
# Qdrant 헬스 체크
curl http://localhost:6333/healthz

# Qdrant 로그 확인
docker-compose logs qdrant

# Qdrant 재시작
docker-compose restart qdrant
```

### 포트 충돌 해결

다른 서비스가 이미 포트를 사용 중인 경우:

```bash
# docker-compose.yml에서 포트 변경
# 예: 8081 → 8082
ports:
  - "8082:8081"  # 호스트:컨테이너
```

### 데이터 초기화

```bash
# 모든 데이터 삭제
docker-compose down -v
rm -rf data/

# 처음부터 다시 시작
docker-compose up -d
```

---

## 🔒 프로덕션 배포 체크리스트

### 보안

- [ ] `.env` 파일의 `JWT_SECRET` 변경
- [ ] `OPENAI_API_KEY`를 안전하게 관리
- [ ] CORS 설정을 프로덕션 도메인으로 제한
- [ ] Rate limiting 설정 조정
- [ ] Elasticsearch에 보안 활성화 (xpack.security.enabled=true)

### 성능

- [ ] Elasticsearch 메모리 설정 조정 (ES_JAVA_OPTS)
- [ ] Qdrant 메모리 제한 설정
- [ ] Rate limiting 값 조정 (RATE_LIMIT_RPM)
- [ ] Worker 수 조정

### 모니터링

- [ ] 로그 수집 설정 (ELK Stack 등)
- [ ] 메트릭 수집 활성화 (METRICS_ENABLED=true)
- [ ] 헬스 체크 엔드포인트 모니터링
- [ ] 디스크 사용량 모니터링

### 백업

- [ ] Elasticsearch 데이터 백업 (`data/elasticsearch`)
- [ ] Qdrant 데이터 백업 (`data/qdrant`)
- [ ] 환경 변수 백업 (`.env`)

---

## 📊 성능 최적화

### Elasticsearch 최적화

```yaml
# docker-compose.yml에서 수정
environment:
  - "ES_JAVA_OPTS=-Xms2g -Xmx2g"  # 메모리 증가
  - bootstrap.memory_lock=true
```

### Qdrant 최적화

```yaml
# Qdrant 설정 (qdrant/config/config.yaml)
storage:
  optimizers:
    deleted_threshold: 0.2
    vacuum_min_vector_number: 1000
```

### Processor 배치 크기 조정

```bash
# 더 큰 배치로 처리 속도 향상
PROCESSOR_OPENAI_BATCH_SIZE=200
PROCESSOR_ELASTICSEARCH_BULK_SIZE=200
PROCESSOR_QDRANT_BATCH_SIZE=200
```

---

## 🌐 Kubernetes 배포 (Phase 4 예정)

현재는 Docker Compose를 사용하지만, Phase 4에서는 Kubernetes 배포가 계획되어 있습니다:

```yaml
# 예정된 구성
- Kubernetes Deployment
- Horizontal Pod Autoscaling
- Persistent Volumes for ES/Qdrant
- Ingress Controller
- Prometheus Monitoring
```

---

## 📞 문제 발생 시

### 로그 수집

```bash
# 모든 서비스 로그 저장
docker-compose logs > logs.txt

# 특정 서비스만
docker-compose logs processor > processor-logs.txt
```

### 컨테이너 접속

```bash
# Processor 컨테이너 접속
docker exec -it epic-rag-processor sh

# Agent 컨테이너 접속
docker exec -it epic-rag-agent sh
```

### 헬스 체크 스크립트

```bash
#!/bin/bash
# check-health.sh

echo "Checking Processor..."
curl -s http://localhost:8081/health | jq

echo "Checking Gateway..."
curl -s http://localhost:8080/health | jq

echo "Checking Agent..."
curl -s http://localhost:8000/health | jq

echo "Checking Elasticsearch..."
curl -s http://localhost:9222/_cluster/health | jq

echo "Checking Qdrant..."
curl -s http://localhost:6333/healthz
```

---

## ✅ 배포 완료 확인

모든 서비스가 정상 작동하는지 확인:

```bash
# 1. 모든 서비스 상태 확인
docker-compose ps

# 2. 헬스 체크
./check-health.sh

# 3. 간단한 통합 테스트
./test-gateway.sh  # Gateway 테스트 스크립트

# 4. 문서 업로드 테스트
curl -X POST http://localhost:8081/ingest \
  -H "Content-Type: application/json" \
  -d '{
    "filename": "test.txt",
    "file_content": "'"$(echo 'Hello RAG!' | base64)"'",
    "chunking_strategy": "Semantic"
  }'
```

성공! 🎉

---

**문서 버전**: 1.0.0
**마지막 업데이트**: 2025-10-30
**Phase 3 배포 준비 완료**
