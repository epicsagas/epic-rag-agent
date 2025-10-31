#!/bin/bash

# Epic RAG Agent - 자동 설치 스크립트
# Phase 2: Rust Gateway + Python Agent

set -e  # 에러 발생 시 즉시 종료

# 색상 정의
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
CYAN='\033[0;36m'
NC='\033[0m' # No Color

# 로그 함수
log_info() {
    echo -e "${BLUE}ℹ${NC} $1"
}

log_success() {
    echo -e "${GREEN}✓${NC} $1"
}

log_warning() {
    echo -e "${YELLOW}⚠${NC} $1"
}

log_error() {
    echo -e "${RED}✗${NC} $1"
}

log_step() {
    echo -e "\n${CYAN}━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━${NC}"
    echo -e "${CYAN}$1${NC}"
    echo -e "${CYAN}━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━${NC}\n"
}

# 배너 출력
echo -e "${CYAN}"
cat << "EOF"
╔═══════════════════════════════════════════════════╗
║                                                   ║
║           Epic RAG Agent - Setup Script          ║
║                                                   ║
║   Phase 1: Python LangGraph Agent ✅              ║
║   Phase 2: Rust API Gateway ✅                    ║
║   Phase 3: Rust Document Processor ✅             ║
║   Phase 4: Monitoring & K8s Deployment ✅         ║
║                                                   ║
╚═══════════════════════════════════════════════════╝
EOF
echo -e "${NC}"

# 시스템 정보
log_step "시스템 정보 확인"
log_info "OS: $(uname -s)"
log_info "Architecture: $(uname -m)"
log_info "Working Directory: $(pwd)"

# 1. 필수 도구 확인
log_step "[1/9] 필수 도구 확인"

check_command() {
    if command -v $1 &> /dev/null; then
        log_success "$1 설치됨 ($(command -v $1))"
        return 0
    else
        log_error "$1 설치 안됨"
        return 1
    fi
}

REQUIRED_TOOLS=("docker" "docker-compose" "python3" "cargo")
OPTIONAL_TOOLS=("poetry" "jq" "curl")

log_info "필수 도구 확인 중..."
MISSING_REQUIRED=0
for tool in "${REQUIRED_TOOLS[@]}"; do
    if ! check_command $tool; then
        MISSING_REQUIRED=1
    fi
done

log_info "선택 도구 확인 중..."
for tool in "${OPTIONAL_TOOLS[@]}"; do
    check_command $tool || true
done

if [ $MISSING_REQUIRED -eq 1 ]; then
    log_error "필수 도구가 설치되지 않았습니다. 다음을 설치해주세요:"
    echo "  - Docker & Docker Compose: https://docs.docker.com/get-docker/"
    echo "  - Python 3.11+: https://www.python.org/downloads/"
    echo "  - Rust: curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
    exit 1
fi

# 2. 환경 변수 설정
log_step "[2/9] 환경 변수 설정"

if [ ! -f .env ]; then
    log_info ".env 파일 생성 중..."
    cp .env.example .env
    log_success ".env 파일 생성 완료"

    log_warning "⚠️  OPENAI_API_KEY를 .env 파일에 설정해야 합니다!"
    echo ""
    read -p "OpenAI API Key를 입력하시겠습니까? (y/N): " -n 1 -r
    echo
    if [[ $REPLY =~ ^[Yy]$ ]]; then
        read -p "OpenAI API Key: " OPENAI_KEY
        if [ ! -z "$OPENAI_KEY" ]; then
            # macOS와 Linux 호환성을 위해
            if [[ "$OSTYPE" == "darwin"* ]]; then
                sed -i '' "s/OPENAI_API_KEY=.*/OPENAI_API_KEY=$OPENAI_KEY/" .env
            else
                sed -i "s/OPENAI_API_KEY=.*/OPENAI_API_KEY=$OPENAI_KEY/" .env
            fi
            log_success "OpenAI API Key 설정 완료"
        fi
    fi

    # JWT Secret 자동 생성
    JWT_SECRET=$(openssl rand -base64 32 2>/dev/null || cat /dev/urandom | tr -dc 'a-zA-Z0-9' | fold -w 32 | head -n 1)
    if [[ "$OSTYPE" == "darwin"* ]]; then
        sed -i '' "s/JWT_SECRET=.*/JWT_SECRET=$JWT_SECRET/" .env
    else
        sed -i "s/JWT_SECRET=.*/JWT_SECRET=$JWT_SECRET/" .env
    fi
    log_success "JWT Secret 자동 생성 완료"
else
    log_success ".env 파일이 이미 존재합니다"
fi

# Gateway .env 설정
if [ ! -f gateway/.env ]; then
    log_info "gateway/.env 파일 생성 중..."
    cp gateway/.env.example gateway/.env

    # JWT Secret 복사
    JWT_SECRET=$(grep "JWT_SECRET=" .env | cut -d '=' -f2)
    if [ ! -z "$JWT_SECRET" ]; then
        if [[ "$OSTYPE" == "darwin"* ]]; then
            sed -i '' "s/JWT_SECRET=.*/JWT_SECRET=$JWT_SECRET/" gateway/.env
        else
            sed -i "s/JWT_SECRET=.*/JWT_SECRET=$JWT_SECRET/" gateway/.env
        fi
    fi
    log_success "gateway/.env 파일 생성 완료"
fi

# 3. Python Agent 설정
log_step "[3/9] Python Agent 설정"

cd agent

if command -v poetry &> /dev/null; then
    log_info "Poetry로 의존성 설치 중..."
    poetry install
    log_success "Python 의존성 설치 완료"
else
    log_warning "Poetry가 설치되지 않았습니다. pip로 설치합니다..."
    python3 -m pip install -r requirements.txt 2>/dev/null || true
fi

cd ..

# 4. Rust Gateway 빌드
log_step "[4/9] Rust Gateway 빌드"

cd gateway

log_info "Rust 의존성 체크 중..."
cargo check
log_success "Rust 의존성 확인 완료"

read -p "Release 빌드를 하시겠습니까? (시간 소요, y/N): " -n 1 -r
echo
if [[ $REPLY =~ ^[Yy]$ ]]; then
    log_info "Release 빌드 중 (최적화)..."
    cargo build --release
    log_success "Rust Gateway 빌드 완료"
else
    log_info "Release 빌드를 건너뜁니다 (Docker로 빌드됩니다)"
fi

cd ..

# 5. Rust Processor 빌드
log_step "[5/9] Rust Processor 빌드"

cd processor

log_info "Rust 의존성 체크 중..."
cargo check
log_success "Rust 의존성 확인 완료"

read -p "Release 빌드를 하시겠습니까? (시간 소요, y/N): " -n 1 -r
echo
if [[ $REPLY =~ ^[Yy]$ ]]; then
    log_info "Release 빌드 중 (최적화)..."
    cargo build --release
    log_success "Rust Processor 빌드 완료"
else
    log_info "Release 빌드를 건너뜁니다 (Docker로 빌드됩니다)"
fi

cd ..

# 6. Docker 이미지 빌드
log_step "[6/9] Docker 이미지 빌드"

read -p "Docker 이미지를 빌드하시겠습니까? (y/N): " -n 1 -r
echo
if [[ $REPLY =~ ^[Yy]$ ]]; then
    log_info "Gateway Docker 이미지 빌드 중..."
    docker build -t epic-rag-gateway:latest gateway/
    log_success "Gateway 이미지 빌드 완료"

    log_info "Agent Docker 이미지 빌드 중..."
    docker build -t epic-rag-agent:latest agent/
    log_success "Agent 이미지 빌드 완료"

    log_info "Processor Docker 이미지 빌드 중..."
    docker build -t epic-rag-processor:latest processor/
    log_success "Processor 이미지 빌드 완료"
else
    log_info "Docker 이미지 빌드를 건너뜁니다 (docker-compose up 시 자동 빌드)"
fi

# 7. 데이터 디렉토리 생성
log_step "[7/9] 데이터 디렉토리 생성"

mkdir -p data/elasticsearch data/qdrant data/prometheus data/grafana
log_success "데이터 디렉토리 생성 완료"
log_info "  - Elasticsearch: data/elasticsearch"
log_info "  - Qdrant: data/qdrant"
log_info "  - Prometheus: data/prometheus"
log_info "  - Grafana: data/grafana"

# 8. 테스트 실행
log_step "[8/9] 테스트 실행"

read -p "테스트를 실행하시겠습니까? (y/N): " -n 1 -r
echo
if [[ $REPLY =~ ^[Yy]$ ]]; then
    log_info "Python Agent 테스트 중..."
    cd agent
    if command -v poetry &> /dev/null; then
        poetry run pytest tests/ -v || log_warning "일부 테스트 실패"
    else
        python3 -m pytest tests/ -v 2>/dev/null || log_warning "pytest 설치 필요 또는 테스트 실패"
    fi
    cd ..

    log_info "Rust Gateway 테스트 중..."
    cd gateway
    cargo test || log_warning "일부 테스트 실패"
    cd ..

    log_info "Rust Processor 테스트 중..."
    cd processor
    cargo test || log_warning "일부 테스트 실패"
    cd ..

    log_success "테스트 완료"
else
    log_info "테스트를 건너뜁니다"
fi

# 9. 완료 및 다음 단계
log_step "[9/9] 설치 완료!"

echo -e "${GREEN}"
cat << "EOF"
╔═══════════════════════════════════════════════════╗
║                                                   ║
║          🎉 설치가 완료되었습니다! 🎉             ║
║                                                   ║
╚═══════════════════════════════════════════════════╝
EOF
echo -e "${NC}"

log_success "모든 컴포넌트가 설정되었습니다!"
echo ""

log_step "다음 단계"

echo -e "${CYAN}1. 서비스 시작:${NC}"
echo "   docker-compose up -d"
echo ""

echo -e "${CYAN}2. 헬스 체크:${NC}"
echo "   curl http://localhost:8080/health   # Gateway"
echo "   curl http://localhost:8081/health   # Processor"
echo "   curl http://localhost:8000/health   # Agent"
echo ""

echo -e "${CYAN}2-1. 메트릭 확인 (Prometheus):${NC}"
echo "   curl http://localhost:8080/metrics  # Gateway metrics"
echo "   curl http://localhost:8081/metrics  # Processor metrics"
echo "   curl http://localhost:8000/metrics  # Agent metrics"
echo ""

echo -e "${CYAN}2-2. 모니터링 대시보드:${NC}"
echo "   Prometheus: http://localhost:9090"
echo "   Grafana:    http://localhost:3000 (admin/admin)"
echo "   - Dashboard: Epic RAG System Overview"
echo ""

echo -e "${CYAN}3. 테스트:${NC}"
echo "   ./test-gateway.sh"
echo ""

echo -e "${CYAN}4. API 테스트:${NC}"
echo "   # 토큰 발급"
echo "   TOKEN=\$(curl -s -X POST http://localhost:8080/auth/login \\"
echo "     -H 'Content-Type: application/json' \\"
echo "     -d '{\"username\":\"test\",\"password\":\"pass\"}' | jq -r '.token')"
echo ""
echo "   # 질문하기"
echo "   curl -X POST http://localhost:8080/ask \\"
echo "     -H \"Authorization: Bearer \$TOKEN\" \\"
echo "     -H 'Content-Type: application/json' \\"
echo "     -d '{\"query\":\"What is RAG?\"}'"
echo ""

echo -e "${CYAN}5. 로그 확인:${NC}"
echo "   docker-compose logs -f"
echo ""

echo -e "${CYAN}6. 서비스 중지:${NC}"
echo "   docker-compose down"
echo ""

log_step "유용한 명령어"

echo -e "${CYAN}Python Agent (개발 모드):${NC}"
echo "   cd agent && poetry run uvicorn src.main:app --reload"
echo ""

echo -e "${CYAN}Rust Gateway (개발 모드):${NC}"
echo "   cd gateway && cargo run"
echo ""

echo -e "${CYAN}Rust Processor (개발 모드):${NC}"
echo "   cd processor && cargo run"
echo ""

echo -e "${CYAN}전체 재빌드:${NC}"
echo "   docker-compose build --no-cache"
echo ""

echo -e "${CYAN}Kubernetes 배포 (선택사항):${NC}"
echo "   # Staging 환경"
echo "   kubectl apply -k k8s/overlays/staging/"
echo ""
echo "   # Production 환경"
echo "   kubectl apply -k k8s/overlays/production/"
echo ""
echo "   # 상태 확인"
echo "   kubectl get all,hpa -n epic-rag"
echo ""

log_step "문서"

echo "📚 README.md                       - 프로젝트 개요"
echo "📚 QUICKSTART.md                   - 빠른 시작 가이드"
echo "📚 QUICKSTART_PHASE4_COMPLETE.md   - Phase 4 빠른 시작"
echo "📚 API_REFERENCE.md                - API 문서 (한글)"
echo "📚 PLAN.md                         - 전체 아키텍처"
echo ""
echo "📊 Phase 4 문서:"
echo "   PHASE4_FINAL_STATUS.md          - Phase 4 완료 보고서"
echo "   PHASE4_IMPLEMENTATION.md        - Phase 4 구현 가이드"
echo "   k8s/base/README.md              - Kubernetes 가이드"
echo ""
echo "📚 컴포넌트별 문서:"
echo "   gateway/README.md               - Gateway 문서"
echo "   processor/README.md             - Processor 문서"
echo "   agent/README.md                 - Agent 문서"
echo ""

log_step "주의사항"

log_warning ".env 파일에 OPENAI_API_KEY가 설정되었는지 확인하세요!"
log_warning "프로덕션 환경에서는 JWT_SECRET을 반드시 변경하세요!"
log_warning "Rate limiting 설정을 환경에 맞게 조정하세요 (기본: 60 req/min)"
echo ""

log_info "문제가 발생하면 다음을 확인하세요:"
echo "  1. Docker가 실행 중인지 확인"
echo "  2. 포트가 사용 가능한지 확인:"
echo "     - 8080 (Gateway), 8081 (Processor), 8000 (Agent)"
echo "     - 9090 (Prometheus), 3000 (Grafana)"
echo "     - 9222 (Elasticsearch), 6333/6334 (Qdrant)"
echo "  3. .env 파일 설정 확인"
echo "  4. Rust 버전이 1.75 이상인지 확인: rustc --version"
echo "  5. Python 버전이 3.11 이상인지 확인: python3 --version"
echo "  6. 로그 확인:"
echo "     - 전체: docker-compose logs"
echo "     - 특정 서비스: docker-compose logs gateway"
echo ""

echo -e "${GREEN}Happy Hacking! 🚀${NC}"
echo ""
