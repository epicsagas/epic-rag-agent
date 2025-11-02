# Epic RAG Agent - React Frontend

Modern React TypeScript frontend for the Epic RAG Agent system with real-time chat interface and admin dashboard.

## Features

- **Real-time Chat Interface**: WebSocket-based streaming responses
- **Conversation Management**: Create, view, and manage conversations
- **Document Upload**: Drag-and-drop document upload with processing status
- **Document Management**: View, filter, and delete documents
- **RAG Configuration**: Edit chunking, retrieval, and generation settings
- **Authentication**: JWT-based authentication with persistent sessions
- **Responsive Design**: Mobile-friendly interface with Tailwind CSS

## Tech Stack

- **React 18.2+** with TypeScript
- **Vite 5.0+** for fast development and building
- **TanStack Query v5** for server state management
- **Zustand 4.4+** for global UI state
- **shadcn/ui + Radix UI** for accessible components
- **Tailwind CSS 3.4+** for styling
- **React Router 6** for navigation
- **Axios** for HTTP requests
- **React Markdown** for markdown rendering

## Project Structure

```
frontend/
├── src/
│   ├── components/
│   │   ├── chat/              # Chat interface components
│   │   │   ├── ChatInterface.tsx
│   │   │   ├── MessageList.tsx
│   │   │   ├── MessageItem.tsx
│   │   │   ├── MessageInput.tsx
│   │   │   ├── ConversationSidebar.tsx
│   │   │   └── ConnectionIndicator.tsx
│   │   └── admin/             # Admin dashboard components
│   │       ├── DocumentUpload.tsx
│   │       ├── DocumentList.tsx
│   │       └── ConfigEditor.tsx
│   ├── pages/
│   │   ├── LoginPage.tsx
│   │   ├── ChatPage.tsx
│   │   └── AdminPage.tsx
│   ├── services/
│   │   └── api.ts            # API client
│   ├── hooks/
│   │   └── useWebSocket.ts   # WebSocket hook
│   ├── stores/
│   │   └── authStore.ts      # Auth state management
│   ├── types/
│   │   ├── api.ts            # API types
│   │   ├── chat.ts           # Chat types
│   │   └── document.ts       # Document types
│   ├── App.tsx               # Root component with routing
│   ├── main.tsx              # Application entry point
│   └── index.css             # Global styles
├── public/
├── index.html
├── package.json
├── vite.config.ts
├── tsconfig.json
├── tailwind.config.js
├── Dockerfile
└── nginx.conf
```

## Getting Started

### Prerequisites

- Node.js 20+ and npm
- Epic RAG Agent backend services running (see main README)

### Development Setup

1. **Install dependencies**:
   ```bash
   cd frontend
   npm install
   ```

2. **Configure environment** (`.env`):
   ```bash
   VITE_API_URL=http://localhost:8080
   VITE_WS_URL=ws://localhost:8080
   ```

3. **Start development server**:
   ```bash
   npm run dev
   ```

4. **Open browser**:
   ```
   http://localhost:3000
   ```

### Production Build

```bash
npm run build
```

Built files will be in `dist/` directory.

### Docker Deployment

Build and run with Docker:

```bash
docker build -t epic-rag-frontend .
docker run -p 3001:80 epic-rag-frontend
```

Or use Docker Compose (from project root):

```bash
docker-compose up frontend
```

Access at: `http://localhost:3001`

## Key Components

### Chat Interface

**ChatInterface** (`components/chat/ChatInterface.tsx`)
- Main chat container with WebSocket integration
- Handles message streaming and conversation state
- Displays messages with source citations

**MessageList** (`components/chat/MessageList.tsx`)
- Scrollable message list with auto-scroll
- Handles empty states and streaming indicators

**MessageItem** (`components/chat/MessageItem.tsx`)
- Individual message rendering with markdown support
- Copy to clipboard functionality
- Expandable source citations
- Token usage and timing metrics

**MessageInput** (`components/chat/MessageInput.tsx`)
- Auto-resizing textarea
- Shift+Enter for new lines, Enter to send
- Disabled state during message processing

**ConversationSidebar** (`components/chat/ConversationSidebar.tsx`)
- Conversation list with search
- Create new conversations
- Delete conversations
- Mobile-responsive with toggle

### Admin Dashboard

**DocumentUpload** (`components/admin/DocumentUpload.tsx`)
- Drag-and-drop file upload
- File metadata input (title, description, tags)
- Upload progress and status feedback

**DocumentList** (`components/admin/DocumentList.tsx`)
- Paginated document table
- Filter by status and search
- Delete documents
- Display processing status and metadata

**ConfigEditor** (`components/admin/ConfigEditor.tsx`)
- Edit RAG configuration
- Chunking strategy settings
- Retrieval parameters
- Generation model settings
- Real-time validation

## API Integration

### REST API Endpoints

All endpoints use JWT authentication (except `/auth/login`).

**Authentication**:
- `POST /auth/login` - Login and get JWT token

**Conversations**:
- `GET /api/v1/conversations` - List conversations
- `POST /api/v1/conversations` - Create conversation
- `GET /api/v1/conversations/:id` - Get conversation
- `DELETE /api/v1/conversations/:id` - Delete conversation
- `GET /api/v1/conversations/:id/messages` - Get messages

**Documents**:
- `GET /api/v1/documents` - List documents
- `POST /api/v1/documents` - Upload document (multipart/form-data)
- `GET /api/v1/documents/:id` - Get document
- `DELETE /api/v1/documents/:id` - Delete document
- `GET /api/v1/documents/status/:jobId` - Get processing status

**Configuration**:
- `GET /api/v1/config/rag` - Get RAG config
- `PUT /api/v1/config/rag` - Update RAG config

**Analytics**:
- `GET /api/v1/analytics/usage` - Get usage statistics
- `GET /api/v1/analytics/quality/:id` - Get quality metrics

### WebSocket Protocol

Connect to: `ws://localhost:8080/ws/chat?token=<jwt_token>`

**Client Messages**:
```typescript
{ type: "ping" }

{
  type: "query",
  conversation_id: "uuid",
  message: "user question",
  context?: { search_type: "hybrid", top_k: 5 }
}
```

**Server Messages**:
```typescript
{ type: "pong", timestamp: "ISO-8601" }

{
  type: "response_start",
  message_id: "uuid",
  conversation_id: "uuid"
}

{
  type: "content_delta",
  message_id: "uuid",
  delta: "partial content chunk"
}

{
  type: "response_end",
  message_id: "uuid",
  metadata: {
    sources: [...],
    tokens: { prompt: 100, completion: 200, total: 300 },
    retrieval_time_ms: 50,
    generation_time_ms: 1500,
    model: "gpt-4"
  }
}

{
  type: "error",
  error_code: "RATE_LIMIT_EXCEEDED",
  message: "error description"
}
```

## State Management

### Server State (TanStack Query)

Used for API data caching and synchronization:
- Conversations list
- Messages history
- Documents list
- RAG configuration
- Analytics data

Query keys:
- `['conversations']`
- `['messages', conversationId]`
- `['documents', page, filters]`
- `['config']`

### UI State (Zustand)

Used for client-side state:
- Authentication (token, user)
- Chat UI state (active conversation, streaming)
- Form inputs

## Authentication Flow

1. User submits credentials on LoginPage
2. POST `/auth/login` → receive JWT token
3. Store token in Zustand with persistence (localStorage)
4. Axios interceptor adds token to all requests
5. Unauthorized (401) → clear token and redirect to login
6. WebSocket passes token via query parameter

## Testing

### Manual Testing

1. **Login**: Use demo credentials (admin / admin123)
2. **Create Conversation**: Click "New Chat"
3. **Send Message**: Type and send via WebSocket
4. **View Streaming**: Observe token-by-token response
5. **Check Sources**: Expand source citations
6. **Upload Document**: Go to Admin → Upload
7. **Configure RAG**: Go to Admin → Configuration

### Integration Testing

Ensure backend services are running:
```bash
# From project root
docker-compose up -d

# Check services
curl http://localhost:8080/health
curl http://localhost:8080/api/v1/conversations \
  -H "Authorization: Bearer <token>"
```

## Troubleshooting

### CORS Issues

Add frontend URL to gateway's `CORS_ALLOWED_ORIGINS`:
```bash
CORS_ALLOWED_ORIGINS=http://localhost:3000,http://localhost:3001
```

### WebSocket Connection Failed

1. Check gateway is running: `curl http://localhost:8080/health`
2. Verify token is valid (check browser console)
3. Check WebSocket URL matches backend
4. Review gateway logs: `docker logs epic-rag-gateway`

### API Requests Failing

1. Check authentication token in localStorage
2. Verify backend services are healthy
3. Check browser console for error details
4. Review network tab for request/response

### Build Errors

```bash
# Clear node_modules and reinstall
rm -rf node_modules package-lock.json
npm install

# Clear Vite cache
rm -rf node_modules/.vite
```

## Environment Variables

| Variable | Description | Default |
|----------|-------------|---------|
| `VITE_API_URL` | Backend API URL | `http://localhost:8080` |
| `VITE_WS_URL` | WebSocket URL | `ws://localhost:8080` |

## Browser Support

- Chrome/Edge 90+
- Firefox 88+
- Safari 14+

## Performance Optimization

- **Code Splitting**: React.lazy() for route-based splitting
- **Image Optimization**: Use WebP format for static assets
- **Caching**: TanStack Query caches API responses
- **Debouncing**: Search inputs debounced to reduce API calls
- **Virtual Scrolling**: Consider for large message lists
- **Bundle Analysis**: `npm run build -- --analyze`

## Contributing

When adding new features:

1. Follow existing component patterns
2. Add TypeScript types for all props/state
3. Use TanStack Query for server state
4. Use Zustand for UI state
5. Follow Tailwind CSS conventions
6. Add error handling and loading states
7. Test on mobile breakpoints

## License

See main project LICENSE file.
