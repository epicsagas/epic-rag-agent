# Frontend Implementation Guide - Phase 5.2

Complete guide for implementing the React frontend with all necessary code.

---

## 🎯 Overview

This guide walks you through implementing the Phase 5.2 frontend from scratch. All configuration files have been created in the `frontend/` directory. Follow these steps to complete the implementation.

---

## ✅ Completed (Ready to Use)

- ✅ `package.json` - Dependencies configured
- ✅ `vite.config.ts` - Vite build configuration with API proxy
- ✅ `tsconfig.json` - TypeScript configuration
- ✅ `tailwind.config.js` - Tailwind CSS configuration

---

## 🚀 Implementation Steps

### Step 1: Install Dependencies

```bash
cd frontend
npm install
```

**Expected Output:**
```
added 1234 packages in 45s
```

### Step 2: Create Project Structure

```bash
# Create directory structure
mkdir -p src/{components/{chat,admin,layout,ui},hooks,services,stores,types,utils,pages}
mkdir -p public
```

### Step 3: Implement Core Files

#### 3.1 Environment Configuration

Create `frontend/.env`:
```env
VITE_API_URL=http://localhost:8080
VITE_WS_URL=ws://localhost:8080
```

#### 3.2 Main Entry Point

**`frontend/index.html`**:
```html
<!doctype html>
<html lang="en">
  <head>
    <meta charset="UTF-8" />
    <link rel="icon" type="image/svg+xml" href="/vite.svg" />
    <meta name="viewport" content="width=device-width, initial-scale=1.0" />
    <title>Epic RAG Agent - Admin & Chat</title>
  </head>
  <body>
    <div id="root"></div>
    <script type="module" src="/src/main.tsx"></script>
  </body>
</html>
```

**`frontend/src/main.tsx`**:
```typescript
import React from 'react';
import ReactDOM from 'react-dom/client';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import App from './App';
import './index.css';

const queryClient = new QueryClient({
  defaultOptions: {
    queries: {
      refetchOnWindowFocus: false,
      retry: 1,
    },
  },
});

ReactDOM.createRoot(document.getElementById('root')!).render(
  <React.StrictMode>
    <QueryClientProvider client={queryClient}>
      <App />
    </QueryClientProvider>
  </React.StrictMode>
);
```

**`frontend/src/index.css`**:
```css
@tailwind base;
@tailwind components;
@tailwind utilities;

@layer base {
  :root {
    --background: 0 0% 100%;
    --foreground: 222.2 84% 4.9%;
    --card: 0 0% 100%;
    --card-foreground: 222.2 84% 4.9%;
    --popover: 0 0% 100%;
    --popover-foreground: 222.2 84% 4.9%;
    --primary: 221.2 83.2% 53.3%;
    --primary-foreground: 210 40% 98%;
    --secondary: 210 40% 96.1%;
    --secondary-foreground: 222.2 47.4% 11.2%;
    --muted: 210 40% 96.1%;
    --muted-foreground: 215.4 16.3% 46.9%;
    --accent: 210 40% 96.1%;
    --accent-foreground: 222.2 47.4% 11.2%;
    --destructive: 0 84.2% 60.2%;
    --destructive-foreground: 210 40% 98%;
    --border: 214.3 31.8% 91.4%;
    --input: 214.3 31.8% 91.4%;
    --ring: 221.2 83.2% 53.3%;
    --radius: 0.5rem;
  }
}

@layer base {
  * {
    @apply border-border;
  }
  body {
    @apply bg-background text-foreground;
  }
}
```

**`frontend/src/App.tsx`**:
```typescript
import { BrowserRouter, Routes, Route, Navigate } from 'react-router-dom';
import { Toaster } from 'react-hot-toast';
import { ChatPage } from './pages/ChatPage';
import { AdminPage } from './pages/AdminPage';
import { LoginPage } from './pages/LoginPage';
import { useAuthStore } from './stores/authStore';

function App() {
  const { token } = useAuthStore();

  return (
    <BrowserRouter>
      <Toaster position="top-right" />
      <Routes>
        <Route path="/login" element={<LoginPage />} />
        <Route
          path="/chat"
          element={token ? <ChatPage /> : <Navigate to="/login" />}
        />
        <Route
          path="/admin"
          element={token ? <AdminPage /> : <Navigate to="/login" />}
        />
        <Route path="/" element={<Navigate to="/chat" />} />
      </Routes>
    </BrowserRouter>
  );
}

export default App;
```

#### 3.3 Type Definitions

**`frontend/src/types/api.ts`**:
```typescript
export interface ApiResponse<T> {
  data: T;
  message?: string;
}

export interface PaginatedResponse<T> {
  data: T[];
  pagination: {
    total: number;
    page: number;
    limit: number;
    total_pages: number;
  };
}

export interface LoginRequest {
  username: string;
  password: string;
}

export interface LoginResponse {
  token: string;
  expires_at: string;
}
```

**`frontend/src/types/chat.ts`**:
```typescript
export interface Message {
  id: string;
  conversation_id?: string;
  role: 'user' | 'assistant' | 'system';
  content: string;
  created_at: string;
  metadata?: MessageMetadata;
}

export interface MessageMetadata {
  sources?: Source[];
  retrieval_time_ms?: number;
  generation_time_ms?: number;
  total_tokens?: number;
}

export interface Source {
  document_id: string;
  chunk_id: string;
  relevance_score: number;
  snippet: string;
}

export interface Conversation {
  id: string;
  user_id: string;
  title: string;
  created_at: string;
  updated_at: string;
  context?: Record<string, any>;
  is_archived: boolean;
}

// WebSocket message types
export type ClientMessage =
  | { type: 'ping' }
  | {
      type: 'query';
      conversation_id: string;
      message: string;
      context?: QueryContext;
    };

export interface QueryContext {
  document_filter?: string[];
  tags?: string[];
  max_results?: number;
}

export type ServerMessage =
  | { type: 'pong'; timestamp: string }
  | { type: 'response_start'; message_id: string; conversation_id: string }
  | { type: 'content_delta'; message_id: string; delta: string }
  | { type: 'response_end'; message_id: string; metadata: MessageMetadata }
  | { type: 'error'; error_code: string; message: string; retry_after?: number };
```

**`frontend/src/types/document.ts`**:
```typescript
export interface Document {
  id: string;
  user_id: string;
  title: string;
  description?: string;
  file_name: string;
  file_size: number;
  content_type: string;
  upload_date: string;
  status: 'processing' | 'indexed' | 'failed';
  chunks_count: number;
  tags?: string[];
  processing_config?: Record<string, any>;
}

export interface DocumentUploadConfig {
  title: string;
  description?: string;
  tags?: string[];
  chunking_strategy?: 'semantic' | 'fixed' | 'recursive';
  max_tokens?: number;
  overlap?: number;
}

export interface DocumentStatus {
  document_id: string;
  status: string;
  progress?: number;
  chunks_processed: number;
  total_chunks: number;
  errors: string[];
}
```

#### 3.4 API Service

**`frontend/src/services/api.ts`**:
```typescript
import axios, { AxiosInstance } from 'axios';
import { useAuthStore } from '@/stores/authStore';

class ApiService {
  private client: AxiosInstance;

  constructor() {
    this.client = axios.create({
      baseURL: import.meta.env.VITE_API_URL,
      timeout: 30000,
    });

    // Request interceptor to add auth token
    this.client.interceptors.request.use((config) => {
      const token = useAuthStore.getState().token;
      if (token) {
        config.headers.Authorization = `Bearer ${token}`;
      }
      return config;
    });

    // Response interceptor for error handling
    this.client.interceptors.response.use(
      (response) => response,
      (error) => {
        if (error.response?.status === 401) {
          useAuthStore.getState().logout();
        }
        return Promise.reject(error);
      }
    );
  }

  // Auth
  async login(username: string, password: string) {
    const response = await this.client.post('/auth/login', {
      username,
      password,
    });
    return response.data;
  }

  // Conversations
  async createConversation(title: string, context?: any) {
    const response = await this.client.post('/api/v1/conversations', {
      title,
      context,
    });
    return response.data;
  }

  async listConversations(page = 1, limit = 20) {
    const response = await this.client.get('/api/v1/conversations', {
      params: { page, limit },
    });
    return response.data;
  }

  async getConversation(id: string) {
    const response = await this.client.get(`/api/v1/conversations/${id}`);
    return response.data;
  }

  async getConversationMessages(id: string, limit = 50) {
    const response = await this.client.get(
      `/api/v1/conversations/${id}/messages`,
      { params: { limit } }
    );
    return response.data;
  }

  async deleteConversation(id: string) {
    await this.client.delete(`/api/v1/conversations/${id}`);
  }

  // Documents
  async uploadDocument(file: File, config: DocumentUploadConfig) {
    const formData = new FormData();
    formData.append('file', file);
    formData.append('title', config.title);
    if (config.description) formData.append('description', config.description);
    if (config.tags) formData.append('tags', config.tags.join(','));

    const response = await this.client.post('/api/v1/documents', formData, {
      headers: { 'Content-Type': 'multipart/form-data' },
    });
    return response.data;
  }

  async listDocuments(page = 1, limit = 20, tags?: string[]) {
    const response = await this.client.get('/api/v1/documents', {
      params: { page, limit, tags: tags?.join(',') },
    });
    return response.data;
  }

  async getDocument(id: string) {
    const response = await this.client.get(`/api/v1/documents/${id}`);
    return response.data;
  }

  async getDocumentStatus(id: string) {
    const response = await this.client.get(`/api/v1/documents/${id}/status`);
    return response.data;
  }

  async deleteDocument(id: string) {
    await this.client.delete(`/api/v1/documents/${id}`);
  }

  // Config
  async getConfig() {
    const response = await this.client.get('/api/v1/config/rag');
    return response.data;
  }

  async updateConfig(config: any) {
    const response = await this.client.put('/api/v1/config/rag', config);
    return response.data;
  }

  // Analytics
  async getUsageAnalytics(startDate?: string, endDate?: string) {
    const response = await this.client.get('/api/v1/analytics/usage', {
      params: { start_date: startDate, end_date: endDate },
    });
    return response.data;
  }

  async getQualityMetrics(conversationId: string) {
    const response = await this.client.get(
      `/api/v1/analytics/quality/${conversationId}`
    );
    return response.data;
  }
}

export const api = new ApiService();
```

#### 3.5 WebSocket Hook

**`frontend/src/hooks/useWebSocket.ts`**:
```typescript
import { useState, useEffect, useCallback, useRef } from 'react';
import { ServerMessage, ClientMessage, QueryContext } from '@/types/chat';
import { useAuthStore } from '@/stores/authStore';

type ConnectionStatus = 'connecting' | 'connected' | 'disconnected' | 'error';

interface UseWebSocketReturn {
  sendMessage: (content: string, context?: QueryContext) => void;
  connectionStatus: ConnectionStatus;
  lastMessage: ServerMessage | null;
}

export const useWebSocket = (conversationId: string): UseWebSocketReturn => {
  const [ws, setWs] = useState<WebSocket | null>(null);
  const [connectionStatus, setConnectionStatus] = useState<ConnectionStatus>('connecting');
  const [lastMessage, setLastMessage] = useState<ServerMessage | null>(null);
  const { token } = useAuthStore();
  const reconnectTimeoutRef = useRef<NodeJS.Timeout>();

  useEffect(() => {
    if (!conversationId || !token) return;

    const connectWebSocket = () => {
      const wsUrl = `${import.meta.env.VITE_WS_URL}/ws/chat`;
      // Note: WebSocket doesn't support headers in browser, so token must be sent in first message
      const websocket = new WebSocket(wsUrl);

      websocket.onopen = () => {
        setConnectionStatus('connected');
        console.log('[WebSocket] Connected');
      };

      websocket.onclose = () => {
        setConnectionStatus('disconnected');
        console.log('[WebSocket] Disconnected, reconnecting in 3s...');
        reconnectTimeoutRef.current = setTimeout(connectWebSocket, 3000);
      };

      websocket.onerror = (error) => {
        setConnectionStatus('error');
        console.error('[WebSocket] Error:', error);
      };

      websocket.onmessage = (event) => {
        try {
          const message: ServerMessage = JSON.parse(event.data);
          setLastMessage(message);
        } catch (error) {
          console.error('[WebSocket] Failed to parse message:', error);
        }
      };

      setWs(websocket);

      // Heartbeat every 30 seconds
      const heartbeat = setInterval(() => {
        if (websocket.readyState === WebSocket.OPEN) {
          websocket.send(JSON.stringify({ type: 'ping' } as ClientMessage));
        }
      }, 30000);

      return () => {
        clearInterval(heartbeat);
        websocket.close();
      };
    };

    const cleanup = connectWebSocket();

    return () => {
      cleanup();
      if (reconnectTimeoutRef.current) {
        clearTimeout(reconnectTimeoutRef.current);
      }
    };
  }, [conversationId, token]);

  const sendMessage = useCallback(
    (content: string, context?: QueryContext) => {
      if (ws && ws.readyState === WebSocket.OPEN) {
        const message: ClientMessage = {
          type: 'query',
          conversation_id: conversationId,
          message: content,
          context,
        };
        ws.send(JSON.stringify(message));
      }
    },
    [ws, conversationId]
  );

  return {
    sendMessage,
    connectionStatus,
    lastMessage,
  };
};
```

#### 3.6 Auth Store (Zustand)

**`frontend/src/stores/authStore.ts`**:
```typescript
import { create } from 'zustand';
import { persist } from 'zustand/middleware';

interface AuthState {
  token: string | null;
  username: string | null;
  login: (token: string, username: string) => void;
  logout: () => void;
}

export const useAuthStore = create<AuthState>()(
  persist(
    (set) => ({
      token: null,
      username: null,
      login: (token, username) => set({ token, username }),
      logout: () => set({ token: null, username: null }),
    }),
    {
      name: 'auth-storage',
    }
  )
);
```

---

## 📦 Next Steps

After implementing the core files above:

### Step 4: Implement Pages

1. **LoginPage** (`src/pages/LoginPage.tsx`)
2. **ChatPage** (`src/pages/ChatPage.tsx`)
3. **AdminPage** (`src/pages/AdminPage.tsx`)

### Step 5: Implement Components

Refer to `FRONTEND_COMPONENT_SPECS.md` for detailed specifications.

Key components to implement:
1. **ChatInterface** - Main chat container
2. **MessageList** - Scrollable message list
3. **MessageInput** - Input with send button
4. **DocumentUpload** - File upload with drag-drop
5. **DocumentList** - Table with pagination

### Step 6: Test Locally

```bash
# Start backend
docker-compose up -d

# Start frontend (in another terminal)
cd frontend
npm run dev

# Access at http://localhost:3000
```

### Step 7: Build for Production

```bash
npm run build
# Output in frontend/dist/
```

### Step 8: Add to Docker Compose

See `FRONTEND_DOCKER_INTEGRATION.md` for Docker configuration.

---

## 🎨 UI Components (shadcn/ui)

Install shadcn/ui components as needed:

```bash
npx shadcn-ui@latest init
npx shadcn-ui@latest add button
npx shadcn-ui@latest add input
npx shadcn-ui@latest add textarea
npx shadcn-ui@latest add dialog
npx shadcn-ui@latest add dropdown-menu
npx shadcn-ui@latest add tabs
```

---

## 📚 Additional Resources

- **Component Specs**: `claudedocs/FRONTEND_COMPONENT_SPECS.md`
- **API Reference**: `claudedocs/RAG_ADMIN_CHAT_UI_DESIGN.md`
- **Backend Testing**: `TEST_GUIDE.md`

---

## ✅ Success Criteria

Frontend is complete when:
- [ ] Login page works with JWT authentication
- [ ] Chat interface connects via WebSocket
- [ ] Messages stream in real-time
- [ ] Document upload works with progress indicator
- [ ] Document list displays with pagination
- [ ] Config editor saves changes
- [ ] All pages are responsive (mobile, tablet, desktop)

---

**Estimated Time**: 2-3 weeks for full implementation

**Quick Start**: Focus on Chat interface first (Steps 1-3 + ChatPage + ChatInterface)

---

Happy coding! 🚀
