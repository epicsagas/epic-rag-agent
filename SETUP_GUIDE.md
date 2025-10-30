# Epic RAG Agent - 설치 가이드

이 가이드는 Epic RAG Agent를 처음부터 설치하고 실행하는 방법을 설명합니다.

---

## 🚀 빠른 시작 (자동 설치)

### 1단계: setup.sh 실행

```bash
# 프로젝트 클론
git clone <repository-url>
cd epic-rag-agent

# 자동 설치 스크립트 실행
./setup.sh
```

`setup.sh`가 자동으로 다음을 수행합니다:

✅ 필수 도구 확인 (Docker, Python, Rust)
✅ 환경 변수 설정 (.env 파일 생성)
✅ Python 의존성 설치
✅ Rust Gateway 빌드
✅ Rust Processor 빌드
✅ 데이터 디렉토리 생성
✅ (선택) Docker 이미지 빌드
✅ (선택) 테스트 실행

### 2단계: 서비스 시작

```bash
# Docker Compose로 모든 서비스 시작
docker-compose up -d

# 로그 확인
docker-compose logs -f
```

### 3단계: 테스트

```bash
# 헬스 체크
curl http://localhost:8080/health  # Gateway
curl http://localhost:8081/health  # Processor

# 통합 테스트 실행
./test-gateway.sh
```

---

## 📋 수동 설치 (단계별)

자동 설치 스크립트 없이 직접 설치하려면:

### 1. 필수 도구 설치

**Docker & Docker Compose**
```bash
# macOS
brew install docker docker-compose

# Linux
curl -fsSL https://get.docker.com -o get-docker.sh
sudo sh get-docker.sh
```

**Python 3.11+**
```bash
# macOS
brew install python@3.11

# Linux (Ubuntu/Debian)
sudo apt-get update
sudo apt-get install python3.11 python3-pip
```

**Poetry (Python 패키지 관리)**
```bash
curl -sSL https://install.python-poetry.org | python3 -
```

**Rust 1.83+**
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env

# Rust 버전 확인 (1.83 이상 필요)
rustc --version
```

### 2. 환경 변수 설정

```bash
# .env 파일 생성
cp .env.example .env

# OpenAI API Key 설정
nano .env  # 또는 vim, code 등
```

`.env` 파일에서 다음을 설정:
```bash
OPENAI_API_KEY=sk-your-actual-api-key-here
JWT_SECRET=your-secure-random-string-here
```

JWT Secret 생성:
```bash
# 랜덤 secret 생성
openssl rand -base64 32
```

### 3. Python Agent 설정

```bash
cd agent

# Poetry로 의존성 설치
poetry install

# 또는 pip로 설치
pip install -r requirements.txt

cd ..
```

### 4. Rust Gateway 빌드

```bash
cd gateway

# 의존성 체크
cargo check

# Release 빌드 (최적화)
cargo build --release

cd ..
```

### 5. Rust Processor 빌드

```bash
cd processor

# 의존성 체크
cargo check

# Release 빌드 (최적화)
cargo build --release

cd ..
```

### 6. 데이터 디렉토리 생성

```bash
mkdir -p data/elasticsearch data/qdrant
```

### 7. Docker 이미지 빌드

```bash
# Gateway 이미지
docker build -t epic-rag-gateway:latest gateway/

# Agent 이미지
docker build -t epic-rag-agent:latest agent/

# Processor 이미지
docker build -t epic-rag-processor:latest processor/
```

### 8. 서비스 시작

```bash
# 모든 서비스 시작
docker-compose up -d

# 상태 확인
docker-compose ps
```

---

## 🧪 테스트

### 단위 테스트

**Python Agent**
```bash
cd agent
poetry run pytest tests/ -v
```

**Rust Gateway**
```bash
cd gateway
cargo test
```

**Rust Processor**
```bash
cd processor
cargo test
```

### 통합 테스트

```bash
# 자동 통합 테스트
./test-gateway.sh
```

### 수동 API 테스트

```bash
# 1. 토큰 발급
TOKEN=$(curl -s -X POST http://localhost:8080/auth/login \
  -H "Content-Type: application/json" \
  -d '{"username":"testuser","password":"testpass"}' | jq -r '.token')

# 2. 토큰 확인
echo $TOKEN

# 3. API 호출
curl -X POST http://localhost:8080/ask \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{
    "query": "What is RAG?",
    "use_hybrid_search": true
  }' | jq
```

---

## 🔧 개발 모드

### Python Agent (개발 모드)

```bash
cd agent

# FastAPI 개발 서버 (자동 리로드)
poetry run uvicorn src.main:app --host 0.0.0.0 --port 8000 --reload
```

### Rust Gateway (개발 모드)

```bash
cd gateway

# Cargo watch로 자동 재빌드
cargo watch -x run

# 또는 일반 실행
cargo run
```

### Rust Processor (개발 모드)

```bash
cd processor

# Cargo watch로 자동 재빌드
cargo watch -x run

# 또는 일반 실행
cargo run
```

---

## 🐳 Docker 관리

### 서비스 제어

```bash
# 시작
docker-compose up -d

# 중지
docker-compose down

# 재시작
docker-compose restart

# 특정 서비스만 재시작
docker-compose restart gateway
docker-compose restart processor
```

### 로그 확인

```bash
# 모든 서비스 로그
docker-compose logs -f

# 특정 서비스 로그
docker-compose logs -f gateway
docker-compose logs -f agent
docker-compose logs -f processor

# 마지막 100줄
docker-compose logs --tail=100
```

### 이미지 관리

```bash
# 이미지 재빌드 (캐시 없이)
docker-compose build --no-cache

# 이미지 목록
docker images | grep epic-rag

# 사용하지 않는 이미지 정리
docker image prune
```

### 데이터 초기화

```bash
# 모든 데이터 삭제 (주의!)
docker-compose down -v

# 데이터 디렉토리 정리
rm -rf data/elasticsearch/* data/qdrant/*
```

---

## 📊 시스템 요구사항

### 최소 요구사항

- **OS**: macOS, Linux, Windows (WSL2)
- **RAM**: 4GB+
- **Disk**: 10GB+ 여유 공간
- **Docker**: 20.10+
- **Python**: 3.11+
- **Rust**: 1.83+ (Processor requires Cargo.lock v4 support)

### 권장 사양

- **RAM**: 8GB+
- **Disk**: 20GB+ 여유 공간
- **CPU**: 4 cores+

---

## 🔍 문제 해결

### 포트 충돌

```bash
# 포트 사용 확인
lsof -i :8080  # Gateway
lsof -i :8081  # Processor
lsof -i :8000  # Python Agent
lsof -i :9200  # Elasticsearch
lsof -i :6333  # Qdrant

# 프로세스 종료
kill -9 <PID>
```

### Docker 문제

```bash
# Docker 재시작
# macOS
osascript -e 'quit app "Docker"'
open -a Docker

# Linux
sudo systemctl restart docker

# Docker 상태 확인
docker info
```

### Elasticsearch 메모리 부족

`docker-compose.yml`에서 힙 크기 조정:
```yaml
environment:
  - "ES_JAVA_OPTS=-Xms1g -Xmx1g"  # 기본은 512m
```

### OpenAI API 에러

```bash
# API Key 확인
grep OPENAI_API_KEY .env

# 직접 테스트
curl https://api.openai.com/v1/models \
  -H "Authorization: Bearer $OPENAI_API_KEY"
```

### Rust 컴파일 에러

```bash
# Rust 업데이트
rustup update

# 캐시 정리
cargo clean

# 재빌드
cargo build
```

---

## 📝 환경 변수 레퍼런스

### 필수 환경 변수

| 변수 | 설명 | 예시 |
|------|------|------|
| `OPENAI_API_KEY` | OpenAI API 키 | `sk-...` |

### Gateway 환경 변수

| 변수 | 설명 | 기본값 |
|------|------|--------|
| `GATEWAY_HOST` | Gateway 호스트 | `0.0.0.0` |
| `GATEWAY_PORT` | Gateway 포트 | `8080` |
| `PYTHON_AGENT_URL` | Agent URL | `http://agent:8000` |
| `JWT_SECRET` | JWT 서명 키 | (생성 필요) |
| `JWT_EXPIRATION_HOURS` | 토큰 만료 시간 | `24` |
| `RATE_LIMIT_RPM` | Rate limit | `60` |
| `CORS_ALLOWED_ORIGINS` | CORS origins | `http://localhost:3000` |

### Python Agent 환경 변수

| 변수 | 설명 | 기본값 |
|------|------|--------|
| `ELASTICSEARCH_URL` | ES URL | `http://elasticsearch:9200` |
| `QDRANT_URL` | Qdrant URL | `http://qdrant:6333` |
| `TOP_K_RESULTS` | 검색 결과 수 | `10` |
| `HYBRID_SEARCH_WEIGHT_BM25` | BM25 가중치 | `0.5` |
| `HYBRID_SEARCH_WEIGHT_VECTOR` | Vector 가중치 | `0.5` |

### Processor 환경 변수

| 변수 | 설명 | 기본값 |
|------|------|--------|
| `PROCESSOR_SERVER_HOST` | Processor 호스트 | `0.0.0.0` |
| `PROCESSOR_SERVER_PORT` | Processor 포트 | `8081` |
| `PROCESSOR_OPENAI_API_KEY` | OpenAI API 키 | (필수) |
| `PROCESSOR_OPENAI_EMBEDDING_MODEL` | Embedding 모델 | `text-embedding-3-small` |
| `PROCESSOR_OPENAI_MAX_BATCH_SIZE` | 배치 크기 | `100` |
| `PROCESSOR_OPENAI_TIMEOUT_SECONDS` | 타임아웃 | `30` |
| `PROCESSOR_ELASTICSEARCH_URL` | ES URL | `http://elasticsearch:9200` |
| `PROCESSOR_ELASTICSEARCH_INDEX` | ES 인덱스 | `epic_rag_chunks` |
| `PROCESSOR_ELASTICSEARCH_BULK_SIZE` | 벌크 크기 | `100` |
| `PROCESSOR_QDRANT_URL` | Qdrant URL | `http://qdrant:6333` |
| `PROCESSOR_QDRANT_COLLECTION` | Qdrant 컬렉션 | `epic_rag_vectors` |
| `PROCESSOR_QDRANT_VECTOR_SIZE` | 벡터 크기 | `1536` |
| `PROCESSOR_CHUNKING_DEFAULT_STRATEGY` | 청킹 전략 | `semantic` |
| `PROCESSOR_CHUNKING_DEFAULT_MAX_TOKENS` | 최대 토큰 수 | `512` |
| `PROCESSOR_CHUNKING_DEFAULT_OVERLAP` | 청크 오버랩 | `50` |
| `PROCESSOR_CHUNKING_PRESERVE_SENTENCES` | 문장 보존 | `true` |
| `PROCESSOR_PROCESSING_MAX_CONCURRENT_JOBS` | 최대 동시 작업 | `10` |
| `PROCESSOR_PROCESSING_JOB_TIMEOUT_SECONDS` | 작업 타임아웃 | `300` |
| `PROCESSOR_PROCESSING_TEMP_UPLOAD_DIR` | 임시 디렉토리 | `/tmp/processor_uploads` |

---

## 🎯 다음 단계

설치가 완료되면:

1. **API 문서 읽기**: `API_REFERENCE.md`
2. **빠른 시작**: `QUICKSTART.md`
3. **아키텍처 이해**: `PLAN.md`
4. **테스트 실행**: `./test-gateway.sh`
5. **배포 가이드**: `DEPLOYMENT.md` (Phase 3)
6. **개발 시작**: 커스터마이징 및 확장

---

## 📚 추가 리소스

- **프로젝트 README**: `README.md`
- **API 레퍼런스**: `API_REFERENCE.md`
- **Gateway 문서**: `gateway/README.md`
- **Processor 문서**: `processor/README.md`
- **Phase 1 구현**: `IMPLEMENTATION_SUMMARY.md`
- **Phase 2 구현**: `PHASE2_IMPLEMENTATION.md`
- **Phase 3 배포**: `DEPLOYMENT.md`
- **테스트 리포트**: `gateway/TEST_REPORT.md`, `processor/TEST_REPORT.md`

---

## 🆘 도움이 필요하신가요?

1. **로그 확인**: `docker-compose logs -f`
2. **헬스 체크**:
   - Gateway: `curl http://localhost:8080/health`
   - Processor: `curl http://localhost:8081/health`
3. **이슈 보고**: GitHub Issues
4. **문서 검색**: 프로젝트 문서들

---

**Happy Coding! 🚀**
