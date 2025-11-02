# RAG 관리자 및 Chat UI 설계 문서

## 📋 문서 개요

**프로젝트**: Epic RAG Agent - 관리자 인터페이스 및 채팅 UI 추가
**설계 일자**: 2025-11-02
**기존 시스템**: Phase 1-4 완료 (Python LangGraph + Rust Gateway/Processor + Monitoring)
**설계 범위**: RAG 문서 관리 인터페이스 + 실시간 채팅 UI

---

## 🎯 설계 목표

기존 Epic RAG Agent 시스템에 다음 기능을 추가:

1. **RAG 관리자 인터페이스**: 문서 업로드/삭제, 청킹 전략 설정, 시스템 모니터링
2. **실시간 채팅 UI**: 스트리밍 응답 지원, 대화 이력 관리, 멀티턴 대화
3. **분석 대시보드**: 사용량 통계, 검색 품질 메트릭, 사용자 행동 분석

---

## 🏗️ 시스템 아키텍처

### 기존 시스템 (Phase 1-4)

```
┌─────────────────────────────────────────────────────────────┐
│                     Existing Architecture                    │
├─────────────────────────────────────────────────────────────┤
│                                                               │
│  ┌──────────────┐    ┌──────────────┐    ┌──────────────┐  │
│  │   Rust API   │───▶│   Python     │───▶│ Elasticsearch│  │
│  │   Gateway    │    │  LangGraph   │    │   (BM25)     │  │
│  │  (Phase 2)   │    │   Agent      │    └──────────────┘  │
│  │              │    │  (Phase 1)   │                       │
│  │ - JWT Auth   │    │              │    ┌──────────────┐  │
│  │ - Rate Limit │    │ - Hybrid     │───▶│   Qdrant     │  │
│  │ - CORS       │    │   Search     │    │  (Vectors)   │  │
│  └──────────────┘    │ - LLM Chain  │    └──────────────┘  │
│                      └──────────────┘                       │
│         │                                                    │
│         ▼                                                    │
│  ┌──────────────┐                                           │
│  │   Rust Doc   │                                           │
│  │  Processor   │                                           │
│  │  (Phase 3)   │                                           │
│  │              │                                           │
│  │ - Chunking   │                                           │
│  │ - Embedding  │                                           │
│  │ - Indexing   │                                           │
│  └──────────────┘                                           │
│                                                               │
│  ┌─────────────────────────────────────────────┐            │
│  │  Monitoring Stack (Phase 4)                 │            │
│  │  - Prometheus + Grafana + Alertmanager      │            │
│  └─────────────────────────────────────────────┘            │
└─────────────────────────────────────────────────────────────┘
```

### 신규 아키텍처 (Phase 5: Admin + Chat UI)

```
┌───────────────────────────────────────────────────────────────────┐
│                    Extended Architecture (Phase 5)                 │
├───────────────────────────────────────────────────────────────────┤
│                                                                     │
│  ┌─────────────────────────────────────────────────────────┐      │
│  │              Frontend (React + TypeScript)              │      │
│  │                                                          │      │
│  │  ┌────────────────────┐      ┌────────────────────┐    │      │
│  │  │   Admin Dashboard  │      │    Chat Interface  │    │      │
│  │  │                    │      │                    │    │      │
│  │  │ • 문서 업로드/삭제   │      │ • 실시간 대화       │    │      │
│  │  │ • 청킹 전략 설정     │      │ • 스트리밍 응답      │    │      │
│  │  │ • 시스템 모니터링    │      │ • 대화 이력         │    │      │
│  │  │ • 사용량 분석       │      │ • 멀티턴 컨텍스트   │    │      │
│  │  └────────────────────┘      └────────────────────┘    │      │
│  │                                                          │      │
│  │  State: Zustand + TanStack Query                        │      │
│  │  UI: shadcn/ui + Tailwind CSS                           │      │
│  └──────────────┬───────────────────────┬──────────────────┘      │
│                 │ REST API              │ WebSocket               │
│                 ▼                       ▼                          │
│  ┌──────────────────────────────────────────────────────────┐     │
│  │              Rust API Gateway (Extended)                 │     │
│  │                                                           │     │
│  │  ┌──────────────────┐  ┌──────────────────────────┐     │     │
│  │  │  REST Endpoints  │  │  WebSocket Handler       │     │     │
│  │  │                  │  │                          │     │     │
│  │  │ /api/v1/         │  │ /ws/chat                 │     │     │
│  │  │  - documents     │  │  - Streaming responses   │     │     │
│  │  │  - conversations │  │  - Real-time updates     │     │     │
│  │  │  - config/rag    │  │  - Heartbeat/reconnect   │     │     │
│  │  │  - analytics     │  │                          │     │     │
│  │  └──────────────────┘  └──────────────────────────┘     │     │
│  │                                                           │     │
│  │  Middleware: JWT + CORS + Rate Limiting                  │     │
│  └────────┬─────────────────────────┬────────────────────────┘    │
│           │                         │                              │
│           ▼                         ▼                              │
│  ┌──────────────────┐    ┌───────────────────────┐               │
│  │   PostgreSQL     │    │   Python LangGraph    │               │
│  │                  │    │       Agent           │               │
│  │ • Conversations  │    │                       │               │
│  │ • Sessions       │    │ • Hybrid Search       │               │
│  │ • User metadata  │    │ • LLM Orchestration   │               │
│  │ • Analytics      │    │ • Response Streaming  │               │
│  └──────────────────┘    └───────────────────────┘               │
│                                                                     │
└─────────────────────────────────────────────────────────────────────┘
```

---

## 📡 API 설계

### 1. 문서 관리 API

#### 1.1 문서 업로드

```http
POST /api/v1/documents
Content-Type: multipart/form-data
Authorization: Bearer <JWT_TOKEN>

Request:
- file: <binary>
- metadata: {
    "title": "string",
    "description": "string",
    "tags": ["tag1", "tag2"],
    "chunking_strategy": "semantic" | "fixed" | "recursive",
    "max_tokens": 512,
    "overlap": 50
  }

Response (202 Accepted):
{
  "job_id": "uuid-v4",
  "status": "processing",
  "estimated_completion": "2025-11-02T12:30:00Z"
}
```

#### 1.2 문서 목록 조회

```http
GET /api/v1/documents?page=1&limit=20&tags=tag1,tag2
Authorization: Bearer <JWT_TOKEN>

Response (200 OK):
{
  "documents": [
    {
      "id": "uuid",
      "title": "Document Title",
      "description": "Description",
      "upload_date": "2025-11-02T10:00:00Z",
      "status": "indexed" | "processing" | "failed",
      "chunks_count": 42,
      "tags": ["tag1", "tag2"],
      "file_size": 1024000
    }
  ],
  "pagination": {
    "total": 100,
    "page": 1,
    "limit": 20,
    "total_pages": 5
  }
}
```

#### 1.3 문서 삭제

```http
DELETE /api/v1/documents/{document_id}
Authorization: Bearer <JWT_TOKEN>

Response (200 OK):
{
  "message": "Document deleted successfully",
  "deleted_chunks": 42
}
```

#### 1.4 문서 처리 상태 조회

```http
GET /api/v1/documents/{document_id}/status
Authorization: Bearer <JWT_TOKEN>

Response (200 OK):
{
  "document_id": "uuid",
  "status": "processing",
  "progress": 65.5,
  "chunks_processed": 28,
  "total_chunks": 42,
  "errors": []
}
```

### 2. 대화 관리 API

#### 2.1 대화 세션 생성

```http
POST /api/v1/conversations
Authorization: Bearer <JWT_TOKEN>

Request:
{
  "title": "New Conversation",
  "context": {
    "document_filter": ["doc-id-1", "doc-id-2"],
    "tags": ["tag1"],
    "max_results": 5
  }
}

Response (201 Created):
{
  "conversation_id": "uuid-v4",
  "created_at": "2025-11-02T12:00:00Z",
  "title": "New Conversation"
}
```

#### 2.2 대화 이력 조회

```http
GET /api/v1/conversations/{conversation_id}/messages?limit=50
Authorization: Bearer <JWT_TOKEN>

Response (200 OK):
{
  "conversation_id": "uuid",
  "messages": [
    {
      "id": "msg-uuid",
      "role": "user" | "assistant",
      "content": "Message content",
      "timestamp": "2025-11-02T12:01:00Z",
      "metadata": {
        "sources": ["doc-id-1", "doc-id-2"],
        "retrieval_time_ms": 120,
        "generation_time_ms": 1500
      }
    }
  ]
}
```

#### 2.3 대화 삭제

```http
DELETE /api/v1/conversations/{conversation_id}
Authorization: Bearer <JWT_TOKEN>

Response (204 No Content)
```

### 3. RAG 설정 API

#### 3.1 RAG 설정 조회

```http
GET /api/v1/config/rag
Authorization: Bearer <JWT_TOKEN>

Response (200 OK):
{
  "chunking": {
    "default_strategy": "semantic",
    "max_tokens": 512,
    "overlap": 50,
    "preserve_sentences": true
  },
  "retrieval": {
    "max_results": 5,
    "similarity_threshold": 0.7,
    "bm25_weight": 0.4,
    "vector_weight": 0.6,
    "rerank_enabled": true
  },
  "generation": {
    "model": "gpt-4-turbo",
    "temperature": 0.7,
    "max_tokens": 2000,
    "stream": true
  }
}
```

#### 3.2 RAG 설정 업데이트

```http
PUT /api/v1/config/rag
Authorization: Bearer <JWT_TOKEN>

Request:
{
  "retrieval": {
    "max_results": 7,
    "similarity_threshold": 0.75
  }
}

Response (200 OK):
{
  "message": "Configuration updated successfully",
  "updated_fields": ["retrieval.max_results", "retrieval.similarity_threshold"]
}
```

### 4. 분석 API

#### 4.1 사용량 통계

```http
GET /api/v1/analytics/usage?start_date=2025-11-01&end_date=2025-11-02
Authorization: Bearer <JWT_TOKEN>

Response (200 OK):
{
  "period": {
    "start": "2025-11-01T00:00:00Z",
    "end": "2025-11-02T00:00:00Z"
  },
  "metrics": {
    "total_queries": 1250,
    "unique_users": 42,
    "avg_response_time_ms": 1800,
    "documents_indexed": 15,
    "total_chunks": 630,
    "error_rate": 0.02
  },
  "top_queries": [
    {"query": "What is RAG?", "count": 35},
    {"query": "How to implement vector search?", "count": 28}
  ]
}
```

#### 4.2 검색 품질 메트릭

```http
GET /api/v1/analytics/quality?conversation_id={id}
Authorization: Bearer <JWT_TOKEN>

Response (200 OK):
{
  "conversation_id": "uuid",
  "quality_metrics": {
    "avg_relevance_score": 0.82,
    "source_diversity": 0.65,
    "answer_completeness": 0.78,
    "retrieval_precision": 0.85
  },
  "retrieval_stats": {
    "avg_chunks_retrieved": 5.2,
    "avg_retrieval_time_ms": 120,
    "bm25_contribution": 0.42,
    "vector_contribution": 0.58
  }
}
```

### 5. WebSocket 프로토콜 (실시간 채팅)

#### 5.1 연결 수립

```
WebSocket URL: ws://localhost:8080/ws/chat
Authorization: Bearer <JWT_TOKEN> (via query param or initial message)
```

#### 5.2 메시지 프로토콜

**Client → Server (Query)**

```json
{
  "type": "query",
  "conversation_id": "uuid-v4",
  "message": "What is retrieval augmented generation?",
  "context": {
    "document_filter": ["doc-id-1"],
    "max_results": 5
  }
}
```

**Server → Client (Streaming Response)**

```json
// 1. Start signal
{
  "type": "response_start",
  "message_id": "msg-uuid",
  "conversation_id": "uuid-v4"
}

// 2. Content chunks (streamed)
{
  "type": "content_delta",
  "message_id": "msg-uuid",
  "delta": "Retrieval Augmented Generation (RAG) is...",
  "metadata": {
    "sources_retrieved": 5
  }
}

// 3. End signal
{
  "type": "response_end",
  "message_id": "msg-uuid",
  "metadata": {
    "sources": [
      {
        "document_id": "doc-id-1",
        "chunk_id": "chunk-42",
        "relevance_score": 0.92,
        "snippet": "RAG combines retrieval..."
      }
    ],
    "total_tokens": 1250,
    "retrieval_time_ms": 120,
    "generation_time_ms": 1500
  }
}
```

**Server → Client (Error)**

```json
{
  "type": "error",
  "error_code": "RATE_LIMIT_EXCEEDED",
  "message": "Rate limit exceeded. Try again in 60 seconds.",
  "retry_after": 60
}
```

**Heartbeat (Keep-alive)**

```json
// Client → Server (every 30s)
{"type": "ping"}

// Server → Client
{"type": "pong", "timestamp": "2025-11-02T12:00:00Z"}
```

---

## 💾 데이터베이스 스키마

### PostgreSQL Schema

```sql
-- 대화 세션 테이블
CREATE TABLE conversations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id VARCHAR(255) NOT NULL,
    title VARCHAR(500) NOT NULL,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    context JSONB,
    is_archived BOOLEAN DEFAULT FALSE,
    INDEX idx_user_id (user_id),
    INDEX idx_created_at (created_at DESC)
);

-- 메시지 테이블
CREATE TABLE messages (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    conversation_id UUID NOT NULL REFERENCES conversations(id) ON DELETE CASCADE,
    role VARCHAR(20) NOT NULL CHECK (role IN ('user', 'assistant', 'system')),
    content TEXT NOT NULL,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    metadata JSONB,
    INDEX idx_conversation_id (conversation_id),
    INDEX idx_created_at (created_at)
);

-- 문서 메타데이터 테이블
CREATE TABLE documents (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id VARCHAR(255) NOT NULL,
    title VARCHAR(500) NOT NULL,
    description TEXT,
    file_name VARCHAR(500) NOT NULL,
    file_size BIGINT NOT NULL,
    content_type VARCHAR(100) NOT NULL,
    upload_date TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    status VARCHAR(50) NOT NULL DEFAULT 'processing',
    chunks_count INTEGER DEFAULT 0,
    tags TEXT[],
    processing_config JSONB,
    INDEX idx_user_id (user_id),
    INDEX idx_status (status),
    INDEX idx_tags (tags) USING GIN
);

-- 사용량 통계 테이블 (시계열)
CREATE TABLE usage_stats (
    id BIGSERIAL PRIMARY KEY,
    timestamp TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    user_id VARCHAR(255),
    event_type VARCHAR(50) NOT NULL,
    conversation_id UUID,
    document_id UUID,
    metrics JSONB NOT NULL,
    INDEX idx_timestamp (timestamp DESC),
    INDEX idx_user_id (user_id),
    INDEX idx_event_type (event_type)
);

-- 검색 품질 메트릭 테이블
CREATE TABLE quality_metrics (
    id BIGSERIAL PRIMARY KEY,
    message_id UUID NOT NULL REFERENCES messages(id) ON DELETE CASCADE,
    conversation_id UUID NOT NULL REFERENCES conversations(id) ON DELETE CASCADE,
    relevance_score FLOAT,
    source_diversity FLOAT,
    retrieval_precision FLOAT,
    chunks_retrieved INTEGER,
    retrieval_time_ms INTEGER,
    generation_time_ms INTEGER,
    metadata JSONB,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    INDEX idx_message_id (message_id),
    INDEX idx_conversation_id (conversation_id)
);
```

---

## 🎨 프론트엔드 아키텍처

### 기술 스택

| 레이어 | 기술 | 용도 |
|--------|------|------|
| Framework | React 18 + TypeScript | UI 컴포넌트 개발 |
| State Management | Zustand | 전역 상태 (UI, auth) |
| Server State | TanStack Query (React Query) | API 데이터 캐싱/동기화 |
| Routing | React Router v6 | SPA 라우팅 |
| UI Components | shadcn/ui + Radix UI | 접근 가능한 UI 컴포넌트 |
| Styling | Tailwind CSS | 유틸리티 기반 스타일링 |
| WebSocket | native WebSocket API | 실시간 통신 |
| Build Tool | Vite | 빠른 개발 빌드 |

### 디렉토리 구조

```
frontend/
├── src/
│   ├── components/
│   │   ├── admin/
│   │   │   ├── DocumentUpload.tsx
│   │   │   ├── DocumentList.tsx
│   │   │   ├── ConfigEditor.tsx
│   │   │   └── AnalyticsDashboard.tsx
│   │   ├── chat/
│   │   │   ├── ChatInterface.tsx
│   │   │   ├── MessageList.tsx
│   │   │   ├── MessageInput.tsx
│   │   │   ├── SourceViewer.tsx
│   │   │   └── ConversationSidebar.tsx
│   │   ├── common/
│   │   │   ├── Header.tsx
│   │   │   ├── Sidebar.tsx
│   │   │   └── LoadingSpinner.tsx
│   │   └── ui/ (shadcn/ui components)
│   ├── hooks/
│   │   ├── useWebSocket.ts
│   │   ├── useAuth.ts
│   │   ├── useDocuments.ts
│   │   └── useConversations.ts
│   ├── services/
│   │   ├── api.ts
│   │   ├── websocket.ts
│   │   └── auth.ts
│   ├── stores/
│   │   ├── authStore.ts
│   │   ├── chatStore.ts
│   │   └── uiStore.ts
│   ├── types/
│   │   ├── api.ts
│   │   ├── chat.ts
│   │   └── document.ts
│   ├── utils/
│   │   ├── formatters.ts
│   │   └── validators.ts
│   ├── pages/
│   │   ├── AdminPage.tsx
│   │   ├── ChatPage.tsx
│   │   ├── AnalyticsPage.tsx
│   │   └── LoginPage.tsx
│   ├── App.tsx
│   └── main.tsx
├── public/
├── package.json
├── vite.config.ts
└── tsconfig.json
```

### 주요 컴포넌트 설계

#### 1. ChatInterface Component

```typescript
// src/components/chat/ChatInterface.tsx
interface ChatInterfaceProps {
  conversationId: string;
}

interface Message {
  id: string;
  role: 'user' | 'assistant';
  content: string;
  timestamp: string;
  sources?: Source[];
  metadata?: MessageMetadata;
}

interface Source {
  document_id: string;
  chunk_id: string;
  relevance_score: number;
  snippet: string;
}

const ChatInterface: React.FC<ChatInterfaceProps> = ({ conversationId }) => {
  const [messages, setMessages] = useState<Message[]>([]);
  const [streamingMessage, setStreamingMessage] = useState<string>('');
  const { sendMessage, connectionStatus } = useWebSocket(conversationId);

  // Message rendering with streaming support
  // Source citation display
  // Real-time updates

  return (
    <div className="flex flex-col h-screen">
      <MessageList messages={messages} streamingMessage={streamingMessage} />
      <MessageInput onSend={sendMessage} disabled={connectionStatus !== 'connected'} />
    </div>
  );
};
```

#### 2. DocumentUpload Component

```typescript
// src/components/admin/DocumentUpload.tsx
interface UploadConfig {
  chunking_strategy: 'semantic' | 'fixed' | 'recursive';
  max_tokens: number;
  overlap: number;
}

const DocumentUpload: React.FC = () => {
  const [file, setFile] = useState<File | null>(null);
  const [config, setConfig] = useState<UploadConfig>({
    chunking_strategy: 'semantic',
    max_tokens: 512,
    overlap: 50
  });

  const uploadMutation = useMutation({
    mutationFn: (data: FormData) => api.uploadDocument(data),
    onSuccess: (response) => {
      // Poll job status
      queryClient.invalidateQueries(['documents']);
    }
  });

  return (
    <div className="upload-container">
      <FileDropzone onFileSelect={setFile} />
      <ConfigPanel config={config} onChange={setConfig} />
      <Button onClick={handleUpload}>Upload</Button>
    </div>
  );
};
```

#### 3. useWebSocket Hook

```typescript
// src/hooks/useWebSocket.ts
interface WebSocketMessage {
  type: 'query' | 'response_start' | 'content_delta' | 'response_end' | 'error';
  [key: string]: any;
}

interface UseWebSocketReturn {
  sendMessage: (content: string, context?: any) => void;
  connectionStatus: 'connecting' | 'connected' | 'disconnected' | 'error';
  lastMessage: WebSocketMessage | null;
}

export const useWebSocket = (conversationId: string): UseWebSocketReturn => {
  const [ws, setWs] = useState<WebSocket | null>(null);
  const [connectionStatus, setConnectionStatus] = useState<'connecting' | 'connected' | 'disconnected' | 'error'>('connecting');
  const { token } = useAuthStore();

  useEffect(() => {
    const websocket = new WebSocket(`ws://localhost:8080/ws/chat?token=${token}`);

    websocket.onopen = () => setConnectionStatus('connected');
    websocket.onclose = () => setConnectionStatus('disconnected');
    websocket.onerror = () => setConnectionStatus('error');

    websocket.onmessage = (event) => {
      const message: WebSocketMessage = JSON.parse(event.data);
      handleMessage(message);
    };

    setWs(websocket);

    // Heartbeat every 30s
    const heartbeat = setInterval(() => {
      if (websocket.readyState === WebSocket.OPEN) {
        websocket.send(JSON.stringify({ type: 'ping' }));
      }
    }, 30000);

    return () => {
      clearInterval(heartbeat);
      websocket.close();
    };
  }, [conversationId, token]);

  const sendMessage = (content: string, context?: any) => {
    if (ws && ws.readyState === WebSocket.OPEN) {
      ws.send(JSON.stringify({
        type: 'query',
        conversation_id: conversationId,
        message: content,
        context
      }));
    }
  };

  return { sendMessage, connectionStatus, lastMessage };
};
```

---

## 🔐 보안 설계

### 1. 인증 및 권한

| 항목 | 구현 방법 |
|------|-----------|
| 인증 | JWT Bearer Token (기존 Gateway 활용) |
| 토큰 만료 | 24시간 (환경변수로 설정 가능) |
| 권한 관리 | RBAC (Role-Based Access Control): admin, user, viewer |
| WebSocket 인증 | Initial handshake에서 JWT 검증 |
| CORS | Allowed origins: `http://localhost:3000` (개발), `https://yourdomain.com` (프로덕션) |

### 2. 데이터 보안

- **파일 업로드 검증**: MIME type 체크, 파일 크기 제한 (100MB), 악성 파일 스캔
- **SQL Injection 방지**: Prepared statements (sqlx 사용)
- **XSS 방지**: React 자동 이스케이핑 + DOMPurify for user-generated content
- **Rate Limiting**:
  - API: 60 req/min per user
  - WebSocket: 30 messages/min per connection
  - Document upload: 10 uploads/hour per user

### 3. 통신 보안

- **HTTPS/WSS**: 프로덕션 환경에서 TLS 1.3 사용
- **API 키 관리**: 환경변수로 관리, `.env` 파일은 `.gitignore`에 추가
- **Secrets 관리**: Kubernetes Secrets 또는 AWS Secrets Manager 사용

---

## 🚀 배포 아키텍처

### Docker Compose 확장

```yaml
# docker-compose.yml에 추가
services:
  # Frontend (React SPA)
  frontend:
    build:
      context: ./frontend
      dockerfile: Dockerfile
    container_name: epic-rag-frontend
    ports:
      - "3000:3000"
    environment:
      - VITE_API_URL=http://localhost:8080
      - VITE_WS_URL=ws://localhost:8080/ws/chat
    depends_on:
      - gateway
    networks:
      - epic-rag-network
    restart: unless-stopped

  # PostgreSQL (대화/문서 메타데이터)
  postgres:
    image: postgres:16-alpine
    container_name: epic-rag-postgres
    ports:
      - "5432:5432"
    environment:
      - POSTGRES_DB=epic_rag
      - POSTGRES_USER=rag_user
      - POSTGRES_PASSWORD=${POSTGRES_PASSWORD:-changeme}
    volumes:
      - ./data/postgres:/var/lib/postgresql/data
      - ./scripts/init-db.sql:/docker-entrypoint-initdb.d/init.sql
    networks:
      - epic-rag-network
    healthcheck:
      test: ["CMD-SHELL", "pg_isready -U rag_user -d epic_rag"]
      interval: 10s
      timeout: 5s
      retries: 5
    restart: unless-stopped

  # Gateway에 환경변수 추가
  gateway:
    environment:
      - DATABASE_URL=postgres://rag_user:${POSTGRES_PASSWORD:-changeme}@postgres:5432/epic_rag
```

### Kubernetes Deployment (선택사항)

```yaml
# k8s/frontend-deployment.yaml
apiVersion: apps/v1
kind: Deployment
metadata:
  name: epic-rag-frontend
spec:
  replicas: 2
  selector:
    matchLabels:
      app: epic-rag-frontend
  template:
    metadata:
      labels:
        app: epic-rag-frontend
    spec:
      containers:
      - name: frontend
        image: epic-rag-frontend:latest
        ports:
        - containerPort: 3000
        env:
        - name: VITE_API_URL
          value: "http://epic-rag-gateway:8080"
        - name: VITE_WS_URL
          value: "ws://epic-rag-gateway:8080/ws/chat"
        resources:
          requests:
            memory: "256Mi"
            cpu: "100m"
          limits:
            memory: "512Mi"
            cpu: "500m"
---
apiVersion: v1
kind: Service
metadata:
  name: epic-rag-frontend
spec:
  type: LoadBalancer
  ports:
  - port: 80
    targetPort: 3000
  selector:
    app: epic-rag-frontend
```

---

## 📊 모니터링 및 로깅

### Prometheus 메트릭 (Gateway에 추가)

```rust
// 추가할 메트릭들
lazy_static! {
    static ref WEBSOCKET_CONNECTIONS: IntGauge = register_int_gauge!(
        "epic_rag_websocket_connections_active",
        "Number of active WebSocket connections"
    ).unwrap();

    static ref CHAT_MESSAGES_TOTAL: IntCounterVec = register_int_counter_vec!(
        "epic_rag_chat_messages_total",
        "Total number of chat messages",
        &["type"] // "query" or "response"
    ).unwrap();

    static ref DOCUMENT_UPLOADS_TOTAL: IntCounter = register_int_counter!(
        "epic_rag_document_uploads_total",
        "Total number of document uploads"
    ).unwrap();

    static ref RESPONSE_STREAMING_DURATION: Histogram = register_histogram!(
        "epic_rag_response_streaming_duration_seconds",
        "Duration of response streaming"
    ).unwrap();
}
```

### Grafana 대시보드 추가

- **Chat Performance Dashboard**: 응답 시간, 스트리밍 지연, WebSocket 연결 상태
- **Document Management Dashboard**: 업로드 속도, 처리 큐 길이, 인덱싱 성공률
- **User Analytics Dashboard**: 활성 사용자, 쿼리 분포, 대화 길이 분포

---

## 🧪 테스트 전략

### 백엔드 테스트

| 테스트 타입 | 도구 | 범위 |
|-------------|------|------|
| Unit Tests | `cargo test` | API 핸들러, WebSocket 로직, DB 쿼리 |
| Integration Tests | `cargo test --test integration` | API 엔드포인트 E2E, DB 트랜잭션 |
| Load Tests | k6, Grafana k6 | WebSocket 동시 연결, API rate limits |

```rust
// tests/websocket_test.rs
#[tokio::test]
async fn test_websocket_streaming() {
    let app = create_test_app().await;
    let client = reqwest::Client::new();

    // Connect to WebSocket
    let ws = client.get("ws://localhost:8080/ws/chat")
        .header("Authorization", "Bearer test_token")
        .send()
        .await
        .unwrap()
        .upgrade()
        .await
        .unwrap();

    // Send query
    ws.send(r#"{"type": "query", "message": "test"}"#).await.unwrap();

    // Verify streaming responses
    let msg1 = ws.next().await.unwrap();
    assert_eq!(msg1["type"], "response_start");

    let msg2 = ws.next().await.unwrap();
    assert_eq!(msg2["type"], "content_delta");
}
```

### 프론트엔드 테스트

| 테스트 타입 | 도구 | 범위 |
|-------------|------|------|
| Unit Tests | Vitest + React Testing Library | 컴포넌트 단위 테스트 |
| Integration Tests | Playwright | 사용자 플로우 E2E |
| Visual Regression | Chromatic (선택사항) | UI 변경 사항 추적 |

```typescript
// src/components/chat/__tests__/ChatInterface.test.tsx
import { render, screen, waitFor } from '@testing-library/react';
import { ChatInterface } from '../ChatInterface';

describe('ChatInterface', () => {
  it('should display streaming response', async () => {
    const mockWebSocket = createMockWebSocket();
    render(<ChatInterface conversationId="test-id" />);

    // Send message
    const input = screen.getByPlaceholderText('Type your message...');
    fireEvent.change(input, { target: { value: 'test query' } });
    fireEvent.submit(input);

    // Mock streaming response
    mockWebSocket.emit('message', { type: 'content_delta', delta: 'Hello' });

    await waitFor(() => {
      expect(screen.getByText(/Hello/)).toBeInTheDocument();
    });
  });
});
```

---

## 📝 구현 우선순위 및 로드맵

### Phase 5.1: 기반 인프라 (2주)

- [ ] PostgreSQL 스키마 설계 및 마이그레이션
- [ ] Gateway에 WebSocket 지원 추가 (axum-tungstenite)
- [ ] 기본 REST API 엔드포인트 구현 (documents, conversations)
- [ ] JWT 인증 미들웨어 확장
- [ ] Docker Compose 업데이트 (frontend, postgres 추가)

### Phase 5.2: 채팅 인터페이스 (2-3주)

- [ ] React 프로젝트 셋업 (Vite + TypeScript)
- [ ] WebSocket 통신 레이어 구현 (useWebSocket hook)
- [ ] 채팅 UI 컴포넌트 개발 (MessageList, MessageInput)
- [ ] 스트리밍 응답 렌더링
- [ ] 대화 이력 관리 (로컬 스토리지 + API 동기화)
- [ ] Source citation 표시 기능

### Phase 5.3: 관리자 대시보드 (2-3주)

- [ ] 문서 업로드 인터페이스 (drag-and-drop)
- [ ] 문서 목록 및 상태 모니터링
- [ ] RAG 설정 편집기 (chunking, retrieval, generation)
- [ ] 사용량 분석 대시보드 (charts with recharts)
- [ ] 검색 품질 메트릭 시각화

### Phase 5.4: 통합 및 최적화 (1-2주)

- [ ] E2E 테스트 작성 (Playwright)
- [ ] 성능 최적화 (WebSocket reconnection, lazy loading)
- [ ] Prometheus 메트릭 추가 및 Grafana 대시보드
- [ ] 프로덕션 배포 설정 (Kubernetes manifests)
- [ ] 문서화 (API docs, user guide)

**총 예상 기간**: 7-10주

---

## 🔄 향후 확장 계획

### Phase 6: 고급 기능 (선택사항)

1. **멀티모달 지원**: 이미지, 오디오 파일 처리 및 검색
2. **협업 기능**: 대화 공유, 팀 워크스페이스
3. **RAG 성능 개선**: Query rewriting, HyDE (Hypothetical Document Embeddings)
4. **Fine-tuning 인터페이스**: 커스텀 임베딩 모델 학습
5. **A/B 테스팅**: 다양한 RAG 전략 비교 실험
6. **모바일 앱**: React Native 또는 Progressive Web App

---

## 📚 참고 자료

### 기술 문서

- [Axum WebSocket Guide](https://docs.rs/axum/latest/axum/extract/ws/index.html)
- [React Query Documentation](https://tanstack.com/query/latest)
- [shadcn/ui Components](https://ui.shadcn.com/)
- [PostgreSQL JSONB Best Practices](https://www.postgresql.org/docs/current/datatype-json.html)

### 디자인 참고

- [ChatGPT UI Patterns](https://chat.openai.com/)
- [Perplexity.ai Citation Display](https://www.perplexity.ai/)
- [Notion AI Interface](https://www.notion.so/product/ai)

---

## 📞 문의 및 피드백

설계 문서에 대한 질문이나 개선 제안이 있으시면 GitHub Issues에 등록해 주세요.

**문서 버전**: 1.0.0
**최종 수정일**: 2025-11-02
**작성자**: Epic RAG Agent Team
