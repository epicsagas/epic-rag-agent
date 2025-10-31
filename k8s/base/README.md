# Kubernetes Base Manifests

이 디렉토리는 Epic RAG Agent의 기본 Kubernetes 매니페스트를 포함합니다.

## 📁 파일 구조

### Core Components
- `namespace.yaml` - epic-rag 네임스페이스
- `secrets.yaml` - 시크릿 템플릿 (실제 값은 kubectl로 생성)

### Gateway
- `gateway-deployment.yaml` - API Gateway 배포
- `gateway-service.yaml` - Gateway 서비스 (LoadBalancer)
- `gateway-hpa.yaml` - Gateway 자동 스케일링 (2-10 레플리카)

### Processor
- `processor-deployment.yaml` - 문서 처리기 배포
- `processor-service.yaml` - Processor 서비스 (ClusterIP)
- `processor-hpa.yaml` - Processor 자동 스케일링 (1-8 레플리카)

### Agent
- `agent-deployment.yaml` - Python Agent 배포
- `agent-service.yaml` - Agent 서비스 (ClusterIP)
- `agent-hpa.yaml` - Agent 자동 스케일링 (1-6 레플리카)

### Security
- `network-policy.yaml` - 네트워크 정책 (선택사항)

### Configuration
- `kustomization.yaml` - Kustomize 설정

## 🚀 배포 방법

### 1. 시크릿 생성
```bash
kubectl create secret generic epic-rag-secrets \
  --from-literal=openai-api-key="YOUR_OPENAI_KEY" \
  --from-literal=jwt-secret="YOUR_JWT_SECRET" \
  --namespace=epic-rag
```

### 2. 기본 배포
```bash
kubectl apply -k .
```

### 3. 배포 확인
```bash
kubectl get all -n epic-rag
kubectl get hpa -n epic-rag
```

### 4. 네트워크 정책 적용 (선택사항)
```bash
kubectl apply -f network-policy.yaml
```

## 📊 리소스 설정

### Gateway
- **레플리카**: 초기 3개, HPA로 2-10개
- **CPU**: 요청 250m, 제한 500m
- **메모리**: 요청 256Mi, 제한 512Mi
- **자동 스케일링**: CPU 70%, 메모리 80%

### Processor
- **레플리카**: 초기 2개, HPA로 1-8개
- **CPU**: 요청 500m, 제한 2000m
- **메모리**: 요청 512Mi, 제한 2Gi
- **자동 스케일링**: CPU 75%, 메모리 85%

### Agent
- **레플리카**: 초기 2개, HPA로 1-6개
- **CPU**: 요청 500m, 제한 1000m
- **메모리**: 요청 512Mi, 제한 1Gi
- **자동 스케일링**: CPU 70%, 메모리 80%

## 🔒 보안

### Network Policy
기본적으로 네트워크 정책은 적용되지 않습니다. 프로덕션 환경에서는 다음을 권장합니다:

1. **Gateway**: 외부에서 접근 가능, Agent로만 egress
2. **Processor**: Gateway에서만 접근, ES/Qdrant/OpenAI로 egress
3. **Agent**: Gateway에서만 접근, ES/Qdrant/OpenAI로 egress

적용:
```bash
kubectl apply -f network-policy.yaml
```

## 🔍 트러블슈팅

### HPA가 작동하지 않음
```bash
# Metrics Server 설치 확인
kubectl get deployment metrics-server -n kube-system

# 메트릭 확인
kubectl top nodes
kubectl top pods -n epic-rag
```

### 서비스 연결 안됨
```bash
# 서비스 엔드포인트 확인
kubectl get endpoints -n epic-rag

# 네트워크 정책 확인
kubectl get networkpolicies -n epic-rag
kubectl describe networkpolicy epic-rag-gateway-policy -n epic-rag
```

### Pod가 시작되지 않음
```bash
# 이벤트 확인
kubectl get events -n epic-rag --sort-by='.lastTimestamp'

# Pod 로그 확인
kubectl logs -f deployment/epic-rag-gateway -n epic-rag

# Pod 상세 정보
kubectl describe pod <pod-name> -n epic-rag
```

## 📝 Overlay 사용

환경별 설정은 overlays를 사용하세요:

```bash
# Staging
kubectl apply -k ../overlays/staging/

# Production
kubectl apply -k ../overlays/production/
```

## 🔄 업데이트

```bash
# 이미지 업데이트
kubectl set image deployment/epic-rag-gateway \
  epic-rag-gateway=ghcr.io/your-org/epic-rag-gateway:v1.2.3 \
  -n epic-rag

# 롤아웃 상태 확인
kubectl rollout status deployment/epic-rag-gateway -n epic-rag

# 롤백
kubectl rollout undo deployment/epic-rag-gateway -n epic-rag
```

