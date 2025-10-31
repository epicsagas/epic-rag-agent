# Phase 4 빠른 시작 가이드 (완전판)

> **5분 안에 프로덕션급 모니터링 시스템 시작하기**

---

## 🚀 초고속 시작

### 1단계: 로컬 실행 (Docker Compose)

```bash
# 저장소 이동
cd epic-rag-agent

# 환경 변수 설정 (필요시)
cp .env.example .env
# .env 파일에 OPENAI_API_KEY 설정

# 모든 서비스 시작 (모니터링 포함)
docker-compose up -d

# 상태 확인
docker-compose ps
```

**접속 URL**:
- 🌐 Gateway: http://localhost:8080
- 🔧 Processor: http://localhost:8081  
- 🤖 Agent: http://localhost:8000
- 📊 Prometheus: http://localhost:9090
- 📈 Grafana: http://localhost:3000 (admin/admin)
- 🔍 Elasticsearch: http://localhost:9222
- 🎯 Qdrant: http://localhost:6333

### 2단계: 메트릭 확인

```bash
# Gateway 메트릭
curl http://localhost:8080/metrics

# Processor 메트릭
curl http://localhost:8081/metrics

# Agent 메트릭  
curl http://localhost:8000/metrics

# Prometheus UI
open http://localhost:9090

# Grafana 대시보드
open http://localhost:3000
# Login: admin / admin
# 대시보드: Epic RAG System Overview
```

### 3단계: 시스템 테스트

```bash
# Health check
curl http://localhost:8080/health

# 토큰 발급
TOKEN=$(curl -s -X POST http://localhost:8080/auth/login \
  -H "Content-Type: application/json" \
  -d '{"username":"testuser","password":"testpass"}' | jq -r '.token')

# RAG 쿼리 테스트
curl -X POST http://localhost:8080/ask \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{
    "query": "What is machine learning?",
    "use_hybrid_search": true
  }'
```

---

## ☸️ Kubernetes 배포

### 사전 준비
- Kubernetes 클러스터 (minikube, GKE, EKS, AKS)
- kubectl 설치 및 설정
- Docker 이미지 (GHCR 또는 로컬 레지스트리)

### 빠른 배포

```bash
# 1. 시크릿 생성
kubectl create secret generic epic-rag-secrets \
  --from-literal=openai-api-key="YOUR-OPENAI-KEY" \
  --from-literal=jwt-secret="$(openssl rand -hex 32)" \
  --namespace=epic-rag \
  --dry-run=client -o yaml | kubectl apply -f -

# 2. Base 배포 (개발/테스트)
kubectl apply -k k8s/base/

# 또는 Staging 배포
kubectl apply -k k8s/overlays/staging/

# 또는 Production 배포
kubectl apply -k k8s/overlays/production/

# 3. 배포 확인
kubectl get all,hpa,networkpolicy -n epic-rag

# 4. Pod 상태 확인
kubectl get pods -n epic-rag -w

# 5. 서비스 확인
kubectl get services -n epic-rag
```

### 로컬 접속

```bash
# Gateway 포트 포워딩
kubectl port-forward svc/epic-rag-gateway 8080:80 -n epic-rag

# 다른 터미널에서 테스트
curl http://localhost:8080/health
curl http://localhost:8080/metrics
```

---

## 🔄 GitHub Actions 배포

### 설정 (한 번만)

1. **GitHub Secrets 설정**:
   - Repository → Settings → Secrets and variables → Actions
   - 다음 시크릿 추가:
     - `KUBE_CONFIG`: base64로 인코딩된 kubeconfig
     - `OPENAI_API_KEY`: OpenAI API 키
     - `JWT_SECRET`: JWT 서명용 시크릿

2. **Kustomize 이미지 경로 수정**:
   ```bash
   # k8s/overlays/staging/kustomization.yaml
   # k8s/overlays/production/kustomization.yaml
   # "your-org"를 실제 GitHub 조직/사용자명으로 변경
   ```

### 배포 실행

1. GitHub 저장소로 이동
2. **Actions** 탭 클릭
3. **Deploy to Kubernetes** 워크플로우 선택
4. **Run workflow** 클릭
5. 설정:
   - **Environment**: `staging` 또는 `production`
   - **Version**: `main`, 태그, 또는 커밋 SHA
6. **Run workflow** 클릭하여 실행

워크플로우가 자동으로:
- ✅ kubectl 설정
- ✅ 시크릿 생성/업데이트
- ✅ 이미지 태그 설정
- ✅ Kustomize 배포
- ✅ 롤아웃 대기
- ✅ 헬스 체크
- ✅ 스모크 테스트
- ⚠️ 실패 시 자동 롤백

---

## 📊 모니터링 대시보드

### Grafana 접속

1. http://localhost:3000 접속
2. Login: `admin` / `admin`
3. 대시보드 → **Epic RAG System Overview**

### 주요 패널

**시스템 개요**:
- 전체 요청률 (req/s)
- 에러율 (%)
- P95/P99 지연시간 (ms)

**서비스별**:
- Gateway: 요청 수, 인증, 레이트 리밋
- Processor: 문서 처리, 임베딩, 저장
- Agent: RAG 쿼리, LLM 호출, 검색

**인프라**:
- CPU 사용률
- 메모리 사용률
- Pod 수 (HPA)

### Prometheus 쿼리

```promql
# 요청률
rate(http_requests_total[5m])

# P95 지연시간
histogram_quantile(0.95, rate(http_request_duration_seconds_bucket[5m]))

# 에러율
rate(http_requests_total{status=~"5.."}[5m]) / rate(http_requests_total[5m])

# HPA 상태
kube_horizontalpodautoscaler_status_current_replicas{namespace="epic-rag"}
```

---

## 🔍 HPA (자동 스케일링) 확인

```bash
# HPA 상태
kubectl get hpa -n epic-rag

# 실시간 모니터링
kubectl get hpa -n epic-rag -w

# 상세 정보
kubectl describe hpa epic-rag-gateway-hpa -n epic-rag

# 메트릭 확인 (Metrics Server 필요)
kubectl top nodes
kubectl top pods -n epic-rag
```

### HPA 동작 테스트

```bash
# 부하 생성 (예시)
kubectl run -it --rm load-generator --image=busybox /bin/sh

# 컨테이너 내부에서
while true; do wget -q -O- http://epic-rag-gateway.epic-rag.svc.cluster.local/health; done

# 다른 터미널에서 HPA 관찰
kubectl get hpa -n epic-rag -w
# CPU가 70%를 넘으면 자동으로 Pod 증가
```

---

## 🔒 Network Policy 적용 (선택사항)

```bash
# 네트워크 정책 확인
cat k8s/base/network-policy.yaml

# 적용
kubectl apply -f k8s/base/network-policy.yaml

# 확인
kubectl get networkpolicies -n epic-rag
kubectl describe networkpolicy epic-rag-gateway-policy -n epic-rag

# 테스트
# - Gateway는 외부에서 접근 가능
# - Processor/Agent는 Gateway에서만 접근 가능
# - 각 서비스는 필요한 백엔드(ES/Qdrant)만 접근
```

---

## 🐛 트러블슈팅

### Docker Compose

**서비스가 시작되지 않음**:
```bash
# 로그 확인
docker-compose logs gateway
docker-compose logs processor
docker-compose logs agent

# 재시작
docker-compose restart gateway
```

**Prometheus가 메트릭을 수집하지 못함**:
```bash
# Prometheus 타겟 확인
open http://localhost:9090/targets

# 네트워크 연결 확인
docker-compose exec prometheus ping gateway
docker-compose exec prometheus curl http://gateway:8080/metrics
```

### Kubernetes

**Pod가 Pending 상태**:
```bash
# 이벤트 확인
kubectl get events -n epic-rag --sort-by='.lastTimestamp'

# Pod 상세 정보
kubectl describe pod <pod-name> -n epic-rag

# 리소스 확인
kubectl top nodes
```

**Pod가 CrashLoopBackOff**:
```bash
# 로그 확인
kubectl logs -f <pod-name> -n epic-rag

# 이전 컨테이너 로그
kubectl logs <pod-name> -n epic-rag --previous

# 시크릿 확인
kubectl get secrets -n epic-rag
kubectl describe secret epic-rag-secrets -n epic-rag
```

**HPA가 작동하지 않음**:
```bash
# Metrics Server 설치 확인
kubectl get deployment metrics-server -n kube-system

# 메트릭 확인
kubectl top nodes
kubectl top pods -n epic-rag

# Metrics Server 없으면 설치
kubectl apply -f https://github.com/kubernetes-sigs/metrics-server/releases/latest/download/components.yaml
```

**서비스 연결 안됨**:
```bash
# 엔드포인트 확인
kubectl get endpoints -n epic-rag

# 서비스 확인
kubectl get services -n epic-rag

# DNS 테스트
kubectl run -it --rm debug --image=busybox --restart=Never -- nslookup epic-rag-gateway.epic-rag.svc.cluster.local
```

---

## 📚 추가 리소스

### 문서
- `PHASE4_IMPLEMENTATION.md` - 상세 구현 가이드
- `PHASE4_FINAL_STATUS.md` - 완료 보고서
- `k8s/base/README.md` - Kubernetes 가이드

### 주요 커맨드 모음

```bash
# 로컬 개발
docker-compose up -d              # 시작
docker-compose ps                 # 상태
docker-compose logs -f            # 로그
docker-compose down               # 종료

# Kubernetes
kubectl get all -n epic-rag       # 전체 리소스
kubectl get hpa -n epic-rag       # HPA 상태
kubectl logs -f deploy/epic-rag-gateway -n epic-rag  # 로그
kubectl port-forward svc/epic-rag-gateway 8080:80 -n epic-rag  # 포트 포워딩

# 모니터링
curl localhost:8080/metrics       # Gateway
curl localhost:8081/metrics       # Processor
curl localhost:8000/metrics       # Agent
open http://localhost:9090        # Prometheus
open http://localhost:3000        # Grafana
```

---

## ✅ 체크리스트

### 로컬 개발 체크리스트
- [ ] Docker Compose 실행
- [ ] 모든 서비스 상태 확인 (`docker-compose ps`)
- [ ] 메트릭 엔드포인트 접근 가능
- [ ] Prometheus 타겟 활성화
- [ ] Grafana 대시보드 확인
- [ ] API 테스트 성공

### Kubernetes 배포 체크리스트
- [ ] kubectl 설정 완료
- [ ] 시크릿 생성
- [ ] 매니페스트 배포
- [ ] Pod 모두 Running 상태
- [ ] Service 엔드포인트 연결
- [ ] HPA 활성화 확인
- [ ] 헬스 체크 성공
- [ ] 메트릭 수집 확인

### 프로덕션 준비 체크리스트
- [ ] GitHub Secrets 설정
- [ ] 이미지 레지스트리 경로 수정
- [ ] 리소스 제한 튜닝
- [ ] Network Policy 적용 검토
- [ ] 백업 전략 수립
- [ ] 모니터링 Alert 설정
- [ ] 문서화 완료

---

**🎉 모든 준비 완료! 프로덕션 배포를 시작하세요!**

**질문이나 이슈**: GitHub Issues 또는 팀 문의

