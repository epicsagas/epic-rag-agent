# RAG 시스템 아키텍처 다이어그램

## 전체 시스템 아키텍처

```mermaid
graph TB
    subgraph "Frontend Layer"
        UI[React Frontend<br/>Port: 3000]
        UI_Admin[Admin Dashboard<br/>문서 관리/설정]
        UI_Chat[Chat Interface<br/>실시간 대화]

        UI --> UI_Admin
        UI --> UI_Chat
    end

    subgraph "API Gateway Layer"
        Gateway[Rust API Gateway<br/>Port: 8080]
        Gateway_REST[REST Endpoints<br/>/api/v1/*]
        Gateway_WS[WebSocket Handler<br/>/ws/chat]
        Gateway_Auth[JWT Auth Middleware]
        Gateway_Rate[Rate Limiter]

        Gateway --> Gateway_REST
        Gateway --> Gateway_WS
        Gateway --> Gateway_Auth
        Gateway --> Gateway_Rate
    end

    subgraph "Application Layer"
        Agent[Python LangGraph Agent<br/>Port: 8000]
        Agent_Search[Hybrid Search Engine]
        Agent_LLM[LLM Orchestration]
        Agent_Stream[Response Streaming]

        Agent --> Agent_Search
        Agent --> Agent_LLM
        Agent --> Agent_Stream

        Processor[Rust Document Processor<br/>Port: 8081]
        Processor_Parse[Document Parser]
        Processor_Chunk[Chunking Engine]
        Processor_Embed[Embedding Generator]

        Processor --> Processor_Parse
        Processor --> Processor_Chunk
        Processor --> Processor_Embed
    end

    subgraph "Data Layer"
        Postgres[(PostgreSQL<br/>Port: 5432<br/>대화/문서 메타데이터)]
        ES[(Elasticsearch<br/>Port: 9200<br/>BM25 검색)]
        Qdrant[(Qdrant<br/>Port: 6333<br/>벡터 검색)]
    end

    subgraph "Monitoring Layer"
        Prometheus[Prometheus<br/>Port: 9090]
        Grafana[Grafana<br/>Port: 3000]
        Alertmanager[Alertmanager<br/>Port: 9093]
    end

    UI_Admin -->|REST API| Gateway
    UI_Chat -->|WebSocket| Gateway

    Gateway_REST -->|/ask| Agent
    Gateway_REST -->|/process| Processor
    Gateway_WS -->|streaming| Agent

    Gateway -->|queries| Postgres
    Agent -->|search| ES
    Agent -->|search| Qdrant
    Processor -->|index| ES
    Processor -->|store| Qdrant
    Processor -->|metadata| Postgres

    Gateway -->|metrics| Prometheus
    Agent -->|metrics| Prometheus
    Processor -->|metrics| Prometheus
    Prometheus -->|visualization| Grafana
    Prometheus -->|alerts| Alertmanager

    style UI fill:#e1f5ff
    style Gateway fill:#fff4e1
    style Agent fill:#f0e1ff
    style Processor fill:#f0e1ff
    style Postgres fill:#e1ffe1
    style ES fill:#e1ffe1
    style Qdrant fill:#e1ffe1
    style Prometheus fill:#ffe1e1
```

## 데이터 플로우 - 채팅 쿼리

```mermaid
sequenceDiagram
    participant User
    participant Frontend
    participant Gateway
    participant Agent
    participant ES as Elasticsearch
    participant Qdrant
    participant LLM as OpenAI LLM
    participant Postgres

    User->>Frontend: 질문 입력
    Frontend->>Gateway: WebSocket: query message
    Gateway->>Gateway: JWT 인증 확인
    Gateway->>Postgres: conversation 저장
    Gateway->>Agent: POST /ask with context

    par Hybrid Search
        Agent->>ES: BM25 검색
        ES-->>Agent: 키워드 매칭 결과
        Agent->>Qdrant: 벡터 유사도 검색
        Qdrant-->>Agent: 임베딩 유사 결과
    end

    Agent->>Agent: 검색 결과 병합 (Reciprocal Rank Fusion)
    Agent->>LLM: 프롬프트 + 컨텍스트

    loop Streaming Response
        LLM-->>Agent: 응답 chunk
        Agent-->>Gateway: stream chunk
        Gateway-->>Frontend: WebSocket: content_delta
        Frontend-->>User: UI 업데이트 (실시간)
    end

    Agent-->>Gateway: response_end + metadata
    Gateway->>Postgres: message 저장 (sources, metrics)
    Gateway-->>Frontend: WebSocket: response_end
    Frontend-->>User: 최종 응답 + 출처 표시
```

## 데이터 플로우 - 문서 업로드

```mermaid
sequenceDiagram
    participant User
    participant Frontend
    participant Gateway
    participant Processor
    participant ES as Elasticsearch
    participant Qdrant
    participant OpenAI
    participant Postgres

    User->>Frontend: 파일 선택 + 설정
    Frontend->>Gateway: POST /api/v1/documents (multipart)
    Gateway->>Gateway: JWT 인증 + Rate limit 체크
    Gateway->>Postgres: 문서 메타데이터 저장 (status: processing)
    Gateway-->>Frontend: 202 Accepted (job_id)

    Gateway->>Processor: POST /process (file + config)

    Processor->>Processor: 파일 파싱 (PDF/DOCX/TXT)
    Processor->>Processor: 텍스트 추출
    Processor->>Processor: 청킹 (semantic/fixed/recursive)

    loop Each Chunk Batch
        Processor->>OpenAI: POST /embeddings (batch)
        OpenAI-->>Processor: 임베딩 벡터 (1536 dim)

        par Storage
            Processor->>ES: Bulk index (text + metadata)
            Processor->>Qdrant: Upsert vectors (embeddings)
        end
    end

    Processor->>Postgres: 문서 상태 업데이트 (status: indexed, chunks_count)
    Processor-->>Gateway: 처리 완료 (200 OK)
    Gateway-->>Frontend: WebSocket notification (optional)

    alt Polling Status
        Frontend->>Gateway: GET /documents/{id}/status
        Gateway->>Postgres: Query processing status
        Gateway-->>Frontend: 진행률 정보
    end
```

## 컴포넌트 관계도

```mermaid
graph LR
    subgraph "UI 컴포넌트"
        A1[ChatInterface]
        A2[MessageList]
        A3[MessageInput]
        A4[DocumentUpload]
        A5[ConfigEditor]
        A6[AnalyticsDashboard]
    end

    subgraph "React Hooks"
        B1[useWebSocket]
        B2[useAuth]
        B3[useDocuments]
        B4[useConversations]
    end

    subgraph "Services"
        C1[WebSocket Service]
        C2[API Service]
        C3[Auth Service]
    end

    subgraph "State Management"
        D1[Zustand: authStore]
        D2[Zustand: chatStore]
        D3[TanStack Query: Cache]
    end

    A1 --> B1
    A1 --> B4
    A2 --> B1
    A3 --> B1
    A4 --> B3
    A5 --> B2
    A6 --> B3

    B1 --> C1
    B2 --> C3
    B3 --> C2
    B4 --> C2

    C1 --> D2
    C2 --> D3
    C3 --> D1

    style A1 fill:#bbdefb
    style A2 fill:#bbdefb
    style A3 fill:#bbdefb
    style A4 fill:#c8e6c9
    style A5 fill:#c8e6c9
    style A6 fill:#fff9c4
    style B1 fill:#ffe0b2
    style B2 fill:#ffe0b2
    style B3 fill:#ffe0b2
    style B4 fill:#ffe0b2
```

## 데이터베이스 ERD

```mermaid
erDiagram
    USERS ||--o{ CONVERSATIONS : creates
    USERS ||--o{ DOCUMENTS : uploads
    CONVERSATIONS ||--|{ MESSAGES : contains
    MESSAGES ||--o{ QUALITY_METRICS : has
    CONVERSATIONS ||--o{ USAGE_STATS : generates
    DOCUMENTS ||--o{ USAGE_STATS : referenced_in

    USERS {
        varchar user_id PK
        varchar email
        varchar role
        timestamp created_at
    }

    CONVERSATIONS {
        uuid id PK
        varchar user_id FK
        varchar title
        jsonb context
        boolean is_archived
        timestamp created_at
        timestamp updated_at
    }

    MESSAGES {
        uuid id PK
        uuid conversation_id FK
        varchar role
        text content
        jsonb metadata
        timestamp created_at
    }

    DOCUMENTS {
        uuid id PK
        varchar user_id FK
        varchar title
        text description
        varchar file_name
        bigint file_size
        varchar status
        int chunks_count
        text[] tags
        jsonb processing_config
        timestamp upload_date
    }

    QUALITY_METRICS {
        bigserial id PK
        uuid message_id FK
        uuid conversation_id FK
        float relevance_score
        float source_diversity
        float retrieval_precision
        int chunks_retrieved
        int retrieval_time_ms
        int generation_time_ms
        jsonb metadata
        timestamp created_at
    }

    USAGE_STATS {
        bigserial id PK
        timestamp timestamp
        varchar user_id
        varchar event_type
        uuid conversation_id FK
        uuid document_id FK
        jsonb metrics
    }
```

## WebSocket 통신 프로토콜

```mermaid
stateDiagram-v2
    [*] --> Connecting
    Connecting --> Connected : Handshake Success
    Connecting --> Error : Auth Failed

    Connected --> QuerySent : User sends message
    QuerySent --> ResponseStart : Server acknowledges
    ResponseStart --> Streaming : LLM generates
    Streaming --> Streaming : Content deltas
    Streaming --> ResponseEnd : Generation complete
    ResponseEnd --> Connected : Ready for next query

    Connected --> Heartbeat : Every 30s
    Heartbeat --> Connected : Pong received

    Connected --> Disconnected : Connection lost
    Disconnected --> Connecting : Auto-reconnect

    Error --> [*]
    Disconnected --> [*] : Manual close
```

## 배포 아키텍처 (Kubernetes)

```mermaid
graph TB
    subgraph "Ingress Layer"
        Ingress[Nginx Ingress Controller<br/>TLS Termination]
    end

    subgraph "Frontend Services"
        FE1[Frontend Pod 1]
        FE2[Frontend Pod 2]
        FE_SVC[Frontend Service<br/>ClusterIP]
    end

    subgraph "Backend Services"
        GW1[Gateway Pod 1]
        GW2[Gateway Pod 2]
        GW_SVC[Gateway Service<br/>ClusterIP]

        AGENT1[Agent Pod 1]
        AGENT2[Agent Pod 2]
        AGENT_SVC[Agent Service<br/>ClusterIP]

        PROC1[Processor Pod 1]
        PROC_SVC[Processor Service<br/>ClusterIP]
    end

    subgraph "Data Services"
        PG[PostgreSQL StatefulSet<br/>PVC: 50Gi]
        ES[Elasticsearch StatefulSet<br/>PVC: 100Gi]
        QD[Qdrant StatefulSet<br/>PVC: 100Gi]
    end

    subgraph "Monitoring Services"
        PROM[Prometheus StatefulSet<br/>PVC: 50Gi]
        GRAF[Grafana Deployment]
        ALERT[Alertmanager Deployment]
    end

    Ingress -->|/| FE_SVC
    Ingress -->|/api| GW_SVC
    Ingress -->|/ws| GW_SVC

    FE_SVC --> FE1
    FE_SVC --> FE2

    GW_SVC --> GW1
    GW_SVC --> GW2

    GW1 --> AGENT_SVC
    GW2 --> AGENT_SVC
    GW1 --> PROC_SVC
    GW2 --> PROC_SVC
    GW1 --> PG
    GW2 --> PG

    AGENT_SVC --> AGENT1
    AGENT_SVC --> AGENT2
    PROC_SVC --> PROC1

    AGENT1 --> ES
    AGENT2 --> ES
    AGENT1 --> QD
    AGENT2 --> QD

    PROC1 --> ES
    PROC1 --> QD
    PROC1 --> PG

    GW1 --> PROM
    GW2 --> PROM
    AGENT1 --> PROM
    AGENT2 --> PROM
    PROC1 --> PROM

    PROM --> GRAF
    PROM --> ALERT

    style Ingress fill:#ff6b6b
    style FE_SVC fill:#4ecdc4
    style GW_SVC fill:#ffe66d
    style AGENT_SVC fill:#95e1d3
    style PROC_SVC fill:#95e1d3
    style PG fill:#a8e6cf
    style ES fill:#a8e6cf
    style QD fill:#a8e6cf
    style PROM fill:#ffaaa5
```

## 모니터링 데이터 플로우

```mermaid
graph LR
    subgraph "Metric Sources"
        GW[Gateway<br/>/metrics]
        AGENT[Agent<br/>/metrics]
        PROC[Processor<br/>/metrics]
        PG[PostgreSQL Exporter]
        ES[Elasticsearch Exporter]
        QD[Qdrant Metrics]
    end

    subgraph "Collection"
        PROM[Prometheus<br/>Scrape every 15s]
    end

    subgraph "Alerting"
        RULES[Alert Rules<br/>Evaluation every 1m]
        AM[Alertmanager<br/>Routing & Dedup]
        EMAIL[Email Notifications]
        SLACK[Slack Webhooks]
    end

    subgraph "Visualization"
        GRAF[Grafana Dashboards<br/>• Gateway Performance<br/>• Chat Analytics<br/>• Document Processing<br/>• System Health]
    end

    GW --> PROM
    AGENT --> PROM
    PROC --> PROM
    PG --> PROM
    ES --> PROM
    QD --> PROM

    PROM --> RULES
    RULES --> AM
    AM --> EMAIL
    AM --> SLACK

    PROM --> GRAF

    style PROM fill:#ff6b6b
    style GRAF fill:#4ecdc4
    style AM fill:#ffe66d
```

---

## 다이어그램 범례

### 색상 코드

- **파란색**: 사용자 인터페이스 컴포넌트
- **노란색**: API 게이트웨이 및 미들웨어
- **보라색**: 애플리케이션 로직 레이어
- **초록색**: 데이터 저장소
- **빨간색**: 모니터링 및 알림 시스템

### 연결선 유형

- **실선 화살표**: 동기 요청/응답
- **점선 화살표**: 비동기 이벤트
- **양방향 화살표**: WebSocket 연결

---

**문서 버전**: 1.0.0
**최종 수정일**: 2025-11-02
**작성자**: Epic RAG Agent Team
