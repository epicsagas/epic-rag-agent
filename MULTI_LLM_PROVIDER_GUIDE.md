# 멀티 LLM 프로바이더 가이드

## 개요

Epic RAG Agent는 이제 여러 LLM 프로바이더를 지원합니다:
- **OpenAI** (GPT-4, GPT-3.5 등)
- **Google Gemini** (Gemini Pro 등)
- **Ollama** (Llama2, Mistral 등 로컬 모델)
- **LMStudio** (로컬 모델)

**AI 생성 콘텐츠**: 이 문서는 AI에 의해 생성되었습니다. 실제 운영 환경에 적용하기 전에 반드시 인간 개발자의 검토가 필요합니다.

## 지원되는 프로바이더

### 1. OpenAI
- **모델**: gpt-4-turbo-preview, gpt-4, gpt-3.5-turbo
- **API 키 필요**: ✅ 예
- **스트리밍**: ✅ 지원
- **함수 호출**: ✅ 지원

### 2. Google Gemini
- **모델**: gemini-pro, gemini-pro-vision
- **API 키 필요**: ✅ 예
- **스트리밍**: ✅ 지원
- **함수 호출**: ⚠️ 모델에 따라 다름

### 3. Ollama
- **모델**: llama2, mistral, codellama, phi 등
- **API 키 필요**: ❌ 아니오
- **스트리밍**: ✅ 지원
- **함수 호출**: ❌ 미지원
- **요구사항**: 로컬에서 Ollama 서버 실행 필요

### 4. LMStudio
- **모델**: 사용자가 로드한 모든 로컬 모델
- **API 키 필요**: ❌ 아니오
- **스트리밍**: ✅ 지원
- **함수 호출**: ⚠️ 모델에 따라 다름
- **요구사항**: 로컬에서 LMStudio 서버 실행 필요

## 설정 방법

### 환경 변수 설정

`.env` 파일을 생성하거나 수정합니다:

```bash
# LLM 프로바이더 선택
LLM_PROVIDER=openai  # 또는 gemini, ollama, lmstudio

# 모델 지정 (선택사항, 기본값 사용하려면 비워두기)
LLM_MODEL=gpt-4-turbo-preview

# 온도 설정 (0.0 ~ 2.0)
LLM_TEMPERATURE=0.7
```

### 프로바이더별 설정

#### OpenAI
```bash
LLM_PROVIDER=openai
LLM_MODEL=gpt-4-turbo-preview  # 또는 gpt-4, gpt-3.5-turbo
OPENAI_API_KEY=sk-...
```

#### Google Gemini
```bash
LLM_PROVIDER=gemini
LLM_MODEL=gemini-pro  # 또는 gemini-pro-vision
GEMINI_API_KEY=your-gemini-api-key
```

#### Ollama
```bash
LLM_PROVIDER=ollama
LLM_MODEL=llama2  # 또는 mistral, codellama, phi 등
OLLAMA_BASE_URL=http://localhost:11434
```

**Ollama 설치 및 실행:**
```bash
# Ollama 설치 (https://ollama.ai)
curl https://ollama.ai/install.sh | sh

# 모델 다운로드
ollama pull llama2

# 서버 시작 (백그라운드에서 자동 실행됨)
ollama serve
```

#### LMStudio
```bash
LLM_PROVIDER=lmstudio
LLM_MODEL=local-model  # LMStudio에 로드된 모델 이름
LMSTUDIO_BASE_URL=http://localhost:1234/v1
```

**LMStudio 설정:**
1. [LMStudio](https://lmstudio.ai) 다운로드 및 설치
2. 원하는 모델 다운로드 (Llama2, Mistral 등)
3. "Local Server" 탭에서 서버 시작
4. 포트 1234로 API 서버 실행 확인

## Docker 환경에서 사용

### docker-compose.yml 설정

이미 `docker-compose.yml`에 모든 프로바이더 설정이 포함되어 있습니다:

```yaml
agent:
  environment:
    - LLM_PROVIDER=${LLM_PROVIDER:-openai}
    - LLM_MODEL=${LLM_MODEL:-}
    - LLM_TEMPERATURE=${LLM_TEMPERATURE:-0.7}
    - OPENAI_API_KEY=${OPENAI_API_KEY:-}
    - GEMINI_API_KEY=${GEMINI_API_KEY:-}
    - OLLAMA_BASE_URL=${OLLAMA_BASE_URL:-http://host.docker.internal:11434}
    - LMSTUDIO_BASE_URL=${LMSTUDIO_BASE_URL:-http://host.docker.internal:1234/v1}
```

### 로컬 LLM 서버와 연결

Docker 컨테이너에서 호스트 머신의 로컬 서버에 접근하려면:

**macOS / Windows Docker Desktop:**
```bash
# .env 파일
OLLAMA_BASE_URL=http://host.docker.internal:11434
LMSTUDIO_BASE_URL=http://host.docker.internal:1234/v1
```

**Linux:**
```bash
# .env 파일
OLLAMA_BASE_URL=http://172.17.0.1:11434
LMSTUDIO_BASE_URL=http://172.17.0.1:1234/v1
```

또는 docker-compose.yml에 `extra_hosts` 추가:
```yaml
agent:
  extra_hosts:
    - "host.docker.internal:host-gateway"
```

## 사용 예제

### 프로바이더 전환

```bash
# OpenAI 사용
docker-compose down
export LLM_PROVIDER=openai
export LLM_MODEL=gpt-4-turbo-preview
export OPENAI_API_KEY=sk-...
docker-compose up -d agent

# Gemini로 전환
docker-compose down
export LLM_PROVIDER=gemini
export LLM_MODEL=gemini-pro
export GEMINI_API_KEY=your-key
docker-compose up -d agent

# Ollama로 전환 (로컬에서 Ollama 서버 실행 중이어야 함)
docker-compose down
export LLM_PROVIDER=ollama
export LLM_MODEL=llama2
docker-compose up -d agent
```

### API 요청

프로바이더가 바뀌어도 API 사용 방법은 동일합니다:

```bash
# 로그인
TOKEN=$(curl -X POST http://localhost:8080/auth/login \
  -H "Content-Type: application/json" \
  -d '{"username":"admin","password":"password"}' \
  | jq -r '.token')

# 질문
curl -X POST http://localhost:8080/ask \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer $TOKEN" \
  -d '{
    "query": "What is RAG?"
  }'
```

## 프로바이더별 성능 비교

### 응답 속도
1. **로컬 모델** (Ollama/LMStudio): 빠름 (GPU 사용 시)
2. **OpenAI**: 중간 (네트워크 지연)
3. **Gemini**: 중간 (네트워크 지연)

### 정확도 (RAG 작업 기준)
1. **GPT-4**: 매우 높음
2. **Gemini Pro**: 높음
3. **GPT-3.5 Turbo**: 중간~높음
4. **로컬 모델**: 모델에 따라 다름

### 비용
1. **로컬 모델** (Ollama/LMStudio): 무료 (하드웨어 비용만)
2. **GPT-3.5 Turbo**: 저렴
3. **Gemini Pro**: 중간
4. **GPT-4**: 고가

## 모델 선택 가이드

### OpenAI
- **GPT-4 Turbo**: 최고 품질, 긴 컨텍스트 필요 시
- **GPT-4**: 높은 품질, 복잡한 추론 필요 시
- **GPT-3.5 Turbo**: 빠르고 저렴, 간단한 작업

### Gemini
- **Gemini Pro**: OpenAI GPT-3.5와 비슷한 성능
- **Gemini Pro Vision**: 이미지 처리 필요 시

### Ollama
- **Llama2-13B**: 균형잡힌 성능
- **Mistral-7B**: 빠르고 효율적
- **CodeLlama**: 코드 관련 작업
- **Phi-2**: 경량, 빠른 추론

### LMStudio
- 커뮤니티에서 다운로드한 모든 GGUF 모델 사용 가능
- 하드웨어 성능에 맞게 양자화 수준 선택

## 메트릭 모니터링

모든 프로바이더의 메트릭이 자동으로 수집됩니다:

```prometheus
# LLM API 호출 수
llm_api_calls_total{provider="openai", model="gpt-4-turbo-preview"}
llm_api_calls_total{provider="gemini", model="gemini-pro"}
llm_api_calls_total{provider="ollama", model="llama2"}

# API 응답 시간
llm_api_duration_seconds{provider="openai", model="gpt-4-turbo-preview"}

# 에러 수
llm_api_errors_total{provider="openai", error_type="RateLimitError"}
```

Grafana 대시보드에서 프로바이더별 성능을 비교할 수 있습니다:
- URL: http://localhost:3000
- 계정: admin / admin

## 트러블슈팅

### OpenAI

**문제**: `401 Unauthorized`
```
해결: OPENAI_API_KEY가 올바른지 확인
```

**문제**: `429 Rate Limit Exceeded`
```
해결: API 사용량 제한 확인, 재시도 메커니즘 활용
```

### Gemini

**문제**: `API key not valid`
```
해결: Google AI Studio에서 API 키 확인
https://makersuite.google.com/app/apikey
```

### Ollama

**문제**: `Connection refused to localhost:11434`
```
해결:
1. Ollama 서버가 실행 중인지 확인: ollama serve
2. Docker에서 접근하려면 host.docker.internal 사용
3. 방화벽 설정 확인
```

**문제**: `Model not found`
```
해결: 모델 다운로드
ollama pull llama2
ollama list  # 다운로드된 모델 확인
```

### LMStudio

**문제**: `Connection refused to localhost:1234`
```
해결:
1. LMStudio의 "Local Server" 탭에서 서버 시작
2. 포트 1234가 사용 중인지 확인
3. Docker에서 접근하려면 host.docker.internal 사용
```

**문제**: 느린 응답 속도
```
해결:
1. GPU 가속 활성화 (CUDA/Metal)
2. 더 작은 모델 사용 (7B 대신 3B)
3. 양자화 수준 조정 (Q4_K_M 권장)
```

## 보안 고려사항

### API 키 관리
- **절대** API 키를 코드에 하드코딩하지 마세요
- `.env` 파일은 `.gitignore`에 추가되어 있음
- 운영 환경에서는 secrets manager 사용 권장

### 로컬 모델
- Ollama/LMStudio는 API 키가 필요 없음
- 하지만 네트워크 노출에 주의 (localhost만 사용 권장)
- 방화벽 규칙 확인

## 성능 최적화

### OpenAI/Gemini
```python
# 배치 처리로 API 호출 줄이기
# Temperature 낮추면 일관성 향상, 창의성 감소
LLM_TEMPERATURE=0.3  # 더 일관된 응답
LLM_TEMPERATURE=0.9  # 더 창의적인 응답
```

### Ollama
```bash
# GPU 메모리 설정
OLLAMA_GPU_LAYERS=40  # GPU에 로드할 레이어 수

# 동시 요청 수
OLLAMA_MAX_LOADED_MODELS=2
```

### LMStudio
- GPU 가속 활성화
- Context length 적절히 설정 (너무 크면 느림)
- Batch size 조정

## 향후 개선사항

### 단기 (1-2주)
- [ ] Anthropic Claude 지원 추가
- [ ] Azure OpenAI 지원 추가
- [ ] 프로바이더별 fallback 메커니즘

### 중기 (1-2개월)
- [ ] Processor 임베딩 프로바이더 확장
- [ ] 프로바이더별 cost tracking
- [ ] 자동 프로바이더 선택 (성능/비용 기반)

### 장기 (3-6개월)
- [ ] 프로바이더 load balancing
- [ ] 앙상블 응답 (여러 프로바이더 결과 결합)
- [ ] 커스텀 로컬 모델 fine-tuning 지원

## 프로바이더 API 문서

### OpenAI
- [API 문서](https://platform.openai.com/docs/api-reference)
- [모델 목록](https://platform.openai.com/docs/models)
- [가격](https://openai.com/pricing)

### Google Gemini
- [API 문서](https://ai.google.dev/docs)
- [모델 정보](https://ai.google.dev/models/gemini)
- [API 키 발급](https://makersuite.google.com/app/apikey)

### Ollama
- [공식 사이트](https://ollama.ai)
- [모델 라이브러리](https://ollama.ai/library)
- [GitHub](https://github.com/jmorganca/ollama)

### LMStudio
- [공식 사이트](https://lmstudio.ai)
- [모델 다운로드](https://huggingface.co/models?library=gguf)

## 예제 시나리오

### 시나리오 1: 개발 환경
```bash
# 로컬 Ollama 사용 (무료, 빠름)
LLM_PROVIDER=ollama
LLM_MODEL=llama2
```

### 시나리오 2: 스테이징 환경
```bash
# 저렴한 GPT-3.5 사용
LLM_PROVIDER=openai
LLM_MODEL=gpt-3.5-turbo
```

### 시나리오 3: 운영 환경
```bash
# 고품질 GPT-4 사용
LLM_PROVIDER=openai
LLM_MODEL=gpt-4-turbo-preview
```

### 시나리오 4: 오프라인 환경
```bash
# LMStudio 로컬 모델 사용
LLM_PROVIDER=lmstudio
LLM_MODEL=mistral-7b-instruct-v0.2.Q4_K_M.gguf
```

## 기여하기

새로운 LLM 프로바이더 추가를 원하시면:

1. `agent/src/llm/` 에 새 프로바이더 클래스 생성
2. `BaseLLMProvider` 상속
3. `LLMFactory`에 등록
4. 테스트 작성
5. 문서 업데이트

## 면책 조항

**AI 생성 콘텐츠**: 이 구현은 AI에 의해 생성되었습니다. 모든 코드와 설정은 반드시 다음을 수행해야 합니다:

1. **코드 리뷰**: 경험 있는 개발자의 검토
2. **보안 감사**: 보안 취약점 검사
3. **성능 테스트**: 각 프로바이더별 부하 테스트
4. **비용 분석**: API 사용 비용 모니터링

**책임**: 프로바이더 선택과 API 비용은 사용자의 책임입니다. 적절한 사용량 제한과 모니터링을 설정하세요.

---

**작성일**: 2025-10-31  
**작성자**: AI Assistant  
**버전**: 1.0

