# 메트릭 구현 완료 보고서

## 개요
Grafana 대시보드의 "No Data" 패널 문제를 해결하기 위해 각 서비스에 커스텀 메트릭을 구현했습니다.

**구현 일자**: 2025년 10월 31일  
**AI 생성 콘텐츠**: 이 문서는 AI에 의해 생성되었습니다. 실제 운영 환경에 적용하기 전에 반드시 인간 개발자의 검토가 필요합니다.

## 구현된 메트릭

### 1. Processor 서비스 (Rust)

#### 새로 구현된 메트릭 모듈
- **파일**: `processor/src/metrics/mod.rs`
- **의존성 추가**: `lazy_static = "1.4"` (Cargo.toml)

#### 메트릭 목록

**문서 처리 메트릭**:
- `documents_processed_total` (Counter) - 파일 타입별 처리된 문서 수
- `documents_failed_total` (Counter) - 파일 타입 및 에러 타입별 실패한 문서 수
- `document_processing_duration_seconds` (Histogram) - 문서 처리 시간

**청크 생성 메트릭**:
- `chunks_generated_total` (Counter) - 청크 전략별 생성된 청크 수
- `chunks_per_document` (Gauge) - 파일 타입별 문서당 청크 수

**임베딩 메트릭**:
- `embeddings_generated_total` (Counter) - 모델별 생성된 임베딩 수
- `embedding_generation_duration_seconds` (Histogram) - 임베딩 생성 시간

**큐 메트릭**:
- `processing_jobs_active` (Gauge) - 활성 처리 작업 수
- `documents_pending` (Gauge) - 대기 중인 문서 수

**스토리지 메트릭**:
- `storage_operations_total` (Counter) - 백엔드 및 작업 타입별 스토리지 작업 수
- `storage_operation_duration_seconds` (Histogram) - 스토리지 작업 시간
- `storage_errors_total` (Counter) - 스토리지 에러 수

**OpenAI API 메트릭**:
- `openai_api_calls_total` (Counter) - 엔드포인트 및 모델별 API 호출 수
- `openai_api_errors_total` (Counter) - API 에러 수
- `openai_api_duration_seconds` (Histogram) - API 호출 시간

**토큰 사용 메트릭**:
- `tokens_processed_total` (Counter) - 작업별 처리된 토큰 수

#### 통합된 코드
- `src/api/handlers.rs` - ingest_document 핸들러에 메트릭 추가
- `src/embedder/openai.rs` - 임베딩 생성 시 메트릭 기록
- `src/storage/manager.rs` - 스토리지 작업 시 메트릭 기록

### 2. Agent 서비스 (Python)

#### 새로 구현된 메트릭 모듈
- **파일**: `agent/src/metrics.py`
- **사용 라이브러리**: `prometheus_client` (이미 설치됨)

#### 메트릭 목록

**LLM API 메트릭**:
- `llm_api_calls_total` (Counter) - provider 및 model별 API 호출 수
- `llm_api_duration_seconds` (Histogram) - API 호출 시간
- `llm_api_errors_total` (Counter) - API 에러 수
- `llm_tokens_used_total` (Counter) - 토큰 사용량

**검색 메트릭**:
- `search_operations_total` (Counter) - 검색 타입 및 백엔드별 검색 작업 수
- `search_duration_seconds` (Histogram) - 검색 시간
- `search_results_count` (Histogram) - 검색 결과 수

**쿼리 처리 메트릭**:
- `query_processing_duration_seconds` (Histogram) - 전체 쿼리 처리 시간
- `query_success_total` (Counter) - 성공한 쿼리 수
- `query_errors_total` (Counter) - 실패한 쿼리 수

**워크플로우 메트릭**:
- `workflow_step_duration_seconds` (Histogram) - 각 단계별 처리 시간
- `workflow_step_errors_total` (Counter) - 단계별 에러 수

**커넥터 메트릭**:
- `connector_operations_total` (Counter) - 커넥터별 작업 수
- `connector_errors_total` (Counter) - 커넥터 에러 수
- `connector_duration_seconds` (Histogram) - 커넥터 작업 시간

#### 통합된 코드
- `src/workflows/rag_workflow.py` - 모든 워크플로우 단계에 메트릭 추가
  - `_search_node`: BM25 및 벡터 검색 메트릭
  - `_merge_node`: 결과 병합 메트릭
  - `_generate_node`: LLM 생성 메트릭
  - `run`: 전체 쿼리 처리 메트릭

### 3. Gateway 서비스 (Rust)

#### 현재 상태
- **메트릭 라이브러리**: `axum-prometheus = "0.6"`
- **제공 메트릭**: 기본 HTTP 메트릭 (요청 수, 레이턴시, 상태 코드 등)
- **엔드포인트**: `GET /metrics`

Gateway는 이미 `axum_prometheus` 라이브러리로 표준 HTTP 메트릭을 제공하고 있어, 추가 커스텀 메트릭 구현은 필요하지 않습니다.

## 메트릭 엔드포인트

모든 서비스는 `/metrics` 엔드포인트를 통해 Prometheus 형식의 메트릭을 노출합니다:

- **Gateway**: `http://localhost:8080/metrics`
- **Processor**: `http://localhost:8081/metrics`
- **Agent**: `http://localhost:8000/metrics`

## Prometheus 설정

### 스크래핑 설정
`monitoring/prometheus/prometheus.yml`에서 다음 작업들이 설정되어 있습니다:

```yaml
scrape_configs:
  - job_name: 'epic-rag-gateway'
    static_configs:
      - targets: ['gateway:8080']
    metrics_path: '/metrics'
    scrape_interval: 10s

  - job_name: 'epic-rag-processor'
    static_configs:
      - targets: ['processor:8081']
    metrics_path: '/metrics'
    scrape_interval: 10s

  - job_name: 'epic-rag-agent'
    static_configs:
      - targets: ['agent:8000']
    metrics_path: '/metrics'
    scrape_interval: 10s
```

## Grafana 대시보드

### 대시보드 파일
1. `monitoring/grafana/dashboards/epic-rag-overview.json` - 시스템 전체 개요
2. `monitoring/grafana/dashboards/gateway-detailed.json` - Gateway 상세 메트릭
3. `monitoring/grafana/dashboards/processor-detailed.json` - Processor 상세 메트릭
4. `monitoring/grafana/dashboards/agent-detailed.json` - Agent 상세 메트릭

### 접근 방법
- **URL**: http://localhost:3000
- **기본 계정**: admin / admin

## 메트릭 표시 방식

### 중요 사항
메트릭은 **실제 작업이 실행될 때** 나타납니다:

1. **문서를 처리하면**: `documents_processed_total`, `chunks_generated_total` 등이 나타남
2. **쿼리를 실행하면**: `llm_api_calls_total`, `search_operations_total` 등이 나타남
3. **초기 상태**: 메트릭이 0이거나 표시되지 않을 수 있음 (lazy initialization)

### 테스트 방법

#### Processor 메트릭 생성
```bash
# 샘플 문서 처리
curl -X POST http://localhost:8081/ingest \
  -H "Content-Type: application/json" \
  -d '{
    "filename": "test.txt",
    "file_content": "VGVzdCBjb250ZW50",
    "chunking_strategy": "semantic",
    "max_tokens": 512,
    "overlap": 50
  }'
```

#### Agent 메트릭 생성
```bash
# 샘플 쿼리 실행
curl -X POST http://localhost:8080/ask \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer YOUR_TOKEN" \
  -d '{
    "query": "What is RAG?"
  }'
```

## 기술 구현 세부사항

### Rust (Processor)
- **패턴**: Lazy Static 패턴으로 전역 메트릭 초기화
- **타이밍**: `MetricsTimer` 헬퍼 struct 사용
- **에러 처리**: 각 에러 케이스에서 적절한 메트릭 증가

### Python (Agent)
- **패턴**: 모듈 레벨 메트릭 객체 생성
- **타이밍**: `time.time()` 직접 사용
- **통합**: 기존 `prometheus_fastapi_instrumentator`와 병행 사용

## 성능 영향

### 메트릭 오버헤드
- **Rust**: 매우 낮음 (~마이크로초 단위)
- **Python**: 낮음 (~밀리초 단위)
- **메모리**: Counter당 ~수십 바이트
- **네트워크**: Prometheus scrape 시 ~킬로바이트

### 최적화 고려사항
- 메트릭 수집은 비동기적으로 처리됨
- 높은 카디널리티 라벨은 피함 (예: 개별 document_id 대신 file_type 사용)
- Histogram bucket은 사용 패턴에 맞게 조정됨

## 보안 고려사항

### 현재 상태
- 메트릭 엔드포인트는 **인증 없이** 접근 가능
- 내부 Docker 네트워크에서만 접근 가능
- 민감한 정보(API 키, 개인정보 등)는 메트릭에 포함하지 않음

### 운영 환경 권장사항
1. 메트릭 엔드포인트에 인증 추가
2. 방화벽 규칙으로 Prometheus 서버만 접근 허용
3. TLS/HTTPS 사용

## 운영 체크리스트

### 배포 전
- [ ] 모든 서비스가 정상적으로 메트릭을 노출하는지 확인
- [ ] Prometheus가 모든 타겟을 정상적으로 스크래핑하는지 확인
- [ ] Grafana 대시보드가 정상적으로 로드되는지 확인
- [ ] 샘플 작업을 실행하여 메트릭이 나타나는지 확인

### 배포 후
- [ ] 메트릭 retention 정책 설정 (Prometheus)
- [ ] Grafana 알림 설정
- [ ] 대시보드 권한 설정
- [ ] 메트릭 백업 전략 수립

## 문제 해결

### "No Data" 패널이 여전히 나타나는 경우

1. **Prometheus 타겟 확인**
   ```bash
   curl http://localhost:9090/api/v1/targets
   ```

2. **메트릭 엔드포인트 직접 확인**
   ```bash
   curl http://localhost:8081/metrics | grep documents_processed
   curl http://localhost:8000/metrics | grep llm_api
   ```

3. **Prometheus 쿼리 테스트**
   - Prometheus UI (http://localhost:9090) 접속
   - Graph 탭에서 메트릭 이름 검색

4. **서비스 로그 확인**
   ```bash
   docker logs epic-rag-processor
   docker logs epic-rag-agent
   docker logs epic-rag-prometheus
   ```

### 메트릭이 표시되지 않는 경우

1. **실제 작업 실행** - 메트릭은 lazy initialization됨
2. **Prometheus 재시작**
   ```bash
   docker-compose restart prometheus
   ```
3. **Grafana 재시작 및 데이터 소스 확인**
   ```bash
   docker-compose restart grafana
   ```

## 향후 개선사항

### 단기 (1-2주)
- [ ] 추가 비즈니스 메트릭 정의
- [ ] Grafana 알림 규칙 추가
- [ ] 메트릭 문서화 자동화

### 중기 (1-2개월)
- [ ] 분산 추적 (Distributed Tracing) 구현
- [ ] 로그 집계 시스템 통합
- [ ] 커스텀 대시보드 템플릿 생성

### 장기 (3-6개월)
- [ ] 머신러닝 기반 이상 탐지
- [ ] 자동 스케일링 연동
- [ ] 비용 추적 메트릭 추가

## 참고 자료

### 문서
- [Prometheus 공식 문서](https://prometheus.io/docs/)
- [Grafana 대시보드 가이드](https://grafana.com/docs/grafana/latest/dashboards/)
- [프로메테우스 메트릭 모범 사례](https://prometheus.io/docs/practices/naming/)

### 코드 레퍼런스
- Rust Prometheus: https://docs.rs/prometheus/latest/prometheus/
- Python Prometheus Client: https://github.com/prometheus/client_python

## 면책 조항

**AI 생성 콘텐츠**: 이 구현은 AI에 의해 생성되었습니다. 모든 코드와 설정은 반드시 다음을 수행해야 합니다:

1. **코드 리뷰**: 경험 있는 개발자의 검토
2. **보안 감사**: 보안 취약점 검사
3. **성능 테스트**: 운영 환경 부하 테스트
4. **통합 테스트**: 전체 시스템 테스트

**책임**: 이 코드를 운영 환경에 배포하기 전에 충분한 테스트와 검증이 필요합니다. AI 생성 코드의 사용으로 인한 모든 결과는 사용자의 책임입니다.

## 결론

Grafana 대시보드의 "No Data" 패널 문제는 **커스텀 비즈니스 메트릭이 구현되지 않아 발생**했습니다. 이제 다음이 구현되었습니다:

✅ **Processor**: 문서 처리, 청크 생성, 임베딩, 스토리지 메트릭  
✅ **Agent**: LLM API, 검색, 쿼리 처리, 워크플로우 메트릭  
✅ **Gateway**: 기본 HTTP 메트릭 (axum-prometheus)  

실제 작업을 실행하면 대시보드에서 모든 메트릭을 확인할 수 있습니다.

---

**작성일**: 2025-10-31  
**작성자**: AI Assistant  
**버전**: 1.0

