# Frontend Component Specifications - Phase 5.2

Complete technical specifications for React frontend components.

---

## 📋 Table of Contents

1. [Tech Stack](#tech-stack)
2. [Project Structure](#project-structure)
3. [Shared Components](#shared-components)
4. [Chat Interface Components](#chat-interface-components)
5. [Admin Dashboard Components](#admin-dashboard-components)
6. [Hooks & Utilities](#hooks--utilities)
7. [State Management](#state-management)
8. [Styling Guidelines](#styling-guidelines)

---

## 🛠️ Tech Stack

### Core
- **React 18.2+** with TypeScript
- **Vite 5.0+** for build tooling
- **React Router v6** for routing

### State Management
- **Zustand 4.4+** for global UI state
- **TanStack Query v5** (React Query) for server state

### UI Framework
- **shadcn/ui** + **Radix UI** for accessible components
- **Tailwind CSS 3.4+** for styling
- **Lucide React** for icons

### Communication
- **Native WebSocket API** for real-time chat
- **Axios** for HTTP requests

### Additional
- **date-fns** for date formatting
- **react-markdown** for markdown rendering
- **recharts** for analytics charts
- **react-hot-toast** for notifications

---

## 📁 Project Structure

```
frontend/
├── public/
│   └── favicon.ico
├── src/
│   ├── components/
│   │   ├── chat/
│   │   │   ├── ChatInterface.tsx
│   │   │   ├── MessageList.tsx
│   │   │   ├── MessageItem.tsx
│   │   │   ├── MessageInput.tsx
│   │   │   ├── SourceViewer.tsx
│   │   │   ├── ConversationSidebar.tsx
│   │   │   └── StreamingIndicator.tsx
│   │   ├── admin/
│   │   │   ├── DocumentUpload.tsx
│   │   │   ├── DocumentList.tsx
│   │   │   ├── DocumentItem.tsx
│   │   │   ├── DocumentStatusBadge.tsx
│   │   │   ├── ConfigEditor.tsx
│   │   │   ├── ConfigSection.tsx
│   │   │   └── AnalyticsDashboard.tsx
│   │   ├── layout/
│   │   │   ├── AppLayout.tsx
│   │   │   ├── Header.tsx
│   │   │   ├── Sidebar.tsx
│   │   │   └── Footer.tsx
│   │   └── ui/ (shadcn/ui components)
│   ├── hooks/
│   │   ├── useWebSocket.ts
│   │   ├── useAuth.ts
│   │   ├── useDocuments.ts
│   │   ├── useConversations.ts
│   │   ├── useConfig.ts
│   │   └── useAnalytics.ts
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
│   │   ├── document.ts
│   │   └── config.ts
│   ├── utils/
│   │   ├── formatters.ts
│   │   ├── validators.ts
│   │   └── constants.ts
│   ├── pages/
│   │   ├── ChatPage.tsx
│   │   ├── AdminPage.tsx
│   │   ├── AnalyticsPage.tsx
│   │   └── LoginPage.tsx
│   ├── App.tsx
│   ├── main.tsx
│   └── index.css
├── package.json
├── tsconfig.json
├── vite.config.ts
├── tailwind.config.js
└── components.json (shadcn/ui)
```

---

## 🧩 Shared Components

### 1. AppLayout

**Purpose**: Main layout wrapper with sidebar navigation

**Props:**
```typescript
interface AppLayoutProps {
  children: React.ReactNode;
}
```

**Features:**
- Responsive sidebar (collapsible on mobile)
- Header with user info and logout
- Footer with version info
- Navigation menu

**Implementation:**
```typescript
// src/components/layout/AppLayout.tsx
import { useState } from 'react';
import { Header } from './Header';
import { Sidebar } from './Sidebar';
import { Footer } from './Footer';

export const AppLayout: React.FC<AppLayoutProps> = ({ children }) => {
  const [sidebarOpen, setSidebarOpen] = useState(true);

  return (
    <div className="flex h-screen bg-gray-50">
      <Sidebar open={sidebarOpen} onToggle={() => setSidebarOpen(!sidebarOpen)} />
      <div className="flex flex-1 flex-col overflow-hidden">
        <Header onMenuClick={() => setSidebarOpen(!sidebarOpen)} />
        <main className="flex-1 overflow-y-auto p-6">
          {children}
        </main>
        <Footer />
      </div>
    </div>
  );
};
```

### 2. LoadingSpinner

**Purpose**: Reusable loading indicator

**Props:**
```typescript
interface LoadingSpinnerProps {
  size?: 'sm' | 'md' | 'lg';
  text?: string;
}
```

**Implementation:**
```typescript
// src/components/ui/LoadingSpinner.tsx
import { Loader2 } from 'lucide-react';

export const LoadingSpinner: React.FC<LoadingSpinnerProps> = ({
  size = 'md',
  text,
}) => {
  const sizeClasses = {
    sm: 'h-4 w-4',
    md: 'h-8 w-8',
    lg: 'h-12 w-12',
  };

  return (
    <div className="flex flex-col items-center justify-center gap-2">
      <Loader2 className={`animate-spin ${sizeClasses[size]}`} />
      {text && <p className="text-sm text-gray-600">{text}</p>}
    </div>
  );
};
```

---

## 💬 Chat Interface Components

### 1. ChatInterface

**Purpose**: Main chat container managing conversation state

**Props:**
```typescript
interface ChatInterfaceProps {
  conversationId?: string;
  onConversationChange?: (id: string) => void;
}
```

**State:**
```typescript
interface ChatState {
  messages: Message[];
  streamingMessage: string;
  isConnected: boolean;
  isStreaming: boolean;
}
```

**Implementation:**
```typescript
// src/components/chat/ChatInterface.tsx
import { useState, useEffect } from 'react';
import { useWebSocket } from '@/hooks/useWebSocket';
import { MessageList } from './MessageList';
import { MessageInput } from './MessageInput';
import { ConversationSidebar } from './ConversationSidebar';
import { StreamingIndicator } from './StreamingIndicator';

export const ChatInterface: React.FC<ChatInterfaceProps> = ({
  conversationId,
  onConversationChange,
}) => {
  const [messages, setMessages] = useState<Message[]>([]);
  const [streamingMessage, setStreamingMessage] = useState('');

  const {
    sendMessage,
    connectionStatus,
    lastMessage,
  } = useWebSocket(conversationId || '');

  // Handle incoming WebSocket messages
  useEffect(() => {
    if (!lastMessage) return;

    switch (lastMessage.type) {
      case 'response_start':
        setStreamingMessage('');
        break;

      case 'content_delta':
        setStreamingMessage(prev => prev + lastMessage.delta);
        break;

      case 'response_end':
        // Add complete message to list
        setMessages(prev => [...prev, {
          id: lastMessage.message_id,
          role: 'assistant',
          content: streamingMessage,
          metadata: lastMessage.metadata,
          timestamp: new Date().toISOString(),
        }]);
        setStreamingMessage('');
        break;
    }
  }, [lastMessage]);

  const handleSendMessage = async (content: string) => {
    // Add user message to list
    const userMessage: Message = {
      id: crypto.randomUUID(),
      role: 'user',
      content,
      timestamp: new Date().toISOString(),
    };
    setMessages(prev => [...prev, userMessage]);

    // Send via WebSocket
    sendMessage(content, { max_results: 5 });
  };

  return (
    <div className="flex h-full gap-4">
      <ConversationSidebar
        currentConversationId={conversationId}
        onSelect={onConversationChange}
      />

      <div className="flex flex-1 flex-col">
        {connectionStatus !== 'connected' && (
          <div className="bg-yellow-50 p-2 text-sm text-yellow-800">
            Connecting to server...
          </div>
        )}

        <MessageList
          messages={messages}
          streamingMessage={streamingMessage}
        />

        {streamingMessage && <StreamingIndicator />}

        <MessageInput
          onSend={handleSendMessage}
          disabled={connectionStatus !== 'connected'}
        />
      </div>
    </div>
  );
};
```

### 2. MessageList

**Purpose**: Scrollable list of messages with auto-scroll

**Props:**
```typescript
interface MessageListProps {
  messages: Message[];
  streamingMessage?: string;
}
```

**Features:**
- Auto-scroll to bottom on new messages
- Virtual scrolling for performance (react-window)
- Message grouping by date
- Loading skeleton for initial load

**Implementation:**
```typescript
// src/components/chat/MessageList.tsx
import { useEffect, useRef } from 'react';
import { MessageItem } from './MessageItem';
import { format, isToday, isYesterday } from 'date-fns';

export const MessageList: React.FC<MessageListProps> = ({
  messages,
  streamingMessage,
}) => {
  const bottomRef = useRef<HTMLDivElement>(null);

  // Auto-scroll to bottom
  useEffect(() => {
    bottomRef.current?.scrollIntoView({ behavior: 'smooth' });
  }, [messages, streamingMessage]);

  const groupMessagesByDate = (messages: Message[]) => {
    const groups: Record<string, Message[]> = {};

    messages.forEach(msg => {
      const date = new Date(msg.timestamp);
      let dateLabel: string;

      if (isToday(date)) {
        dateLabel = 'Today';
      } else if (isYesterday(date)) {
        dateLabel = 'Yesterday';
      } else {
        dateLabel = format(date, 'MMM d, yyyy');
      }

      if (!groups[dateLabel]) {
        groups[dateLabel] = [];
      }
      groups[dateLabel].push(msg);
    });

    return groups;
  };

  const groupedMessages = groupMessagesByDate(messages);

  return (
    <div className="flex-1 overflow-y-auto p-4 space-y-4">
      {Object.entries(groupedMessages).map(([date, msgs]) => (
        <div key={date}>
          <div className="flex items-center justify-center my-4">
            <span className="bg-gray-100 px-3 py-1 rounded-full text-xs text-gray-600">
              {date}
            </span>
          </div>

          {msgs.map(msg => (
            <MessageItem key={msg.id} message={msg} />
          ))}
        </div>
      ))}

      {streamingMessage && (
        <MessageItem
          message={{
            id: 'streaming',
            role: 'assistant',
            content: streamingMessage,
            timestamp: new Date().toISOString(),
          }}
          isStreaming
        />
      )}

      <div ref={bottomRef} />
    </div>
  );
};
```

### 3. MessageItem

**Purpose**: Individual message bubble with styling and features

**Props:**
```typescript
interface MessageItemProps {
  message: Message;
  isStreaming?: boolean;
}
```

**Features:**
- Different styling for user/assistant messages
- Source citations (expandable)
- Copy button
- Markdown rendering
- Timestamp on hover

**Implementation:**
```typescript
// src/components/chat/MessageItem.tsx
import { useState } from 'react';
import ReactMarkdown from 'react-markdown';
import { Copy, Check, User, Bot } from 'lucide-react';
import { SourceViewer } from './SourceViewer';
import { format } from 'date-fns';

export const MessageItem: React.FC<MessageItemProps> = ({
  message,
  isStreaming = false,
}) => {
  const [copied, setCopied] = useState(false);
  const [showSources, setShowSources] = useState(false);

  const isUser = message.role === 'user';

  const handleCopy = async () => {
    await navigator.clipboard.writeText(message.content);
    setCopied(true);
    setTimeout(() => setCopied(false), 2000);
  };

  return (
    <div className={`flex gap-3 ${isUser ? 'justify-end' : 'justify-start'}`}>
      {!isUser && (
        <div className="flex-shrink-0">
          <div className="h-8 w-8 rounded-full bg-blue-500 flex items-center justify-center">
            <Bot className="h-5 w-5 text-white" />
          </div>
        </div>
      )}

      <div className={`flex flex-col gap-2 max-w-3xl ${isUser ? 'items-end' : 'items-start'}`}>
        <div
          className={`rounded-lg px-4 py-2 ${
            isUser
              ? 'bg-blue-500 text-white'
              : 'bg-white border border-gray-200'
          }`}
        >
          {isUser ? (
            <p className="whitespace-pre-wrap">{message.content}</p>
          ) : (
            <div className="prose prose-sm max-w-none">
              <ReactMarkdown>{message.content}</ReactMarkdown>
            </div>
          )}

          {isStreaming && (
            <span className="inline-block w-2 h-4 ml-1 bg-current animate-pulse" />
          )}
        </div>

        <div className="flex items-center gap-2 text-xs text-gray-500">
          <span>{format(new Date(message.timestamp), 'HH:mm')}</span>

          {!isUser && (
            <>
              <button
                onClick={handleCopy}
                className="hover:text-gray-700"
                title="Copy message"
              >
                {copied ? <Check className="h-3 w-3" /> : <Copy className="h-3 w-3" />}
              </button>

              {message.metadata?.sources && (
                <button
                  onClick={() => setShowSources(!showSources)}
                  className="hover:text-gray-700 underline"
                >
                  {message.metadata.sources.length} sources
                </button>
              )}
            </>
          )}
        </div>

        {showSources && message.metadata?.sources && (
          <SourceViewer sources={message.metadata.sources} />
        )}
      </div>

      {isUser && (
        <div className="flex-shrink-0">
          <div className="h-8 w-8 rounded-full bg-gray-300 flex items-center justify-center">
            <User className="h-5 w-5 text-gray-600" />
          </div>
        </div>
      )}
    </div>
  );
};
```

### 4. MessageInput

**Purpose**: Text input with send button and features

**Props:**
```typescript
interface MessageInputProps {
  onSend: (message: string) => void;
  disabled?: boolean;
  placeholder?: string;
}
```

**Features:**
- Auto-resize textarea
- Shift+Enter for new line, Enter to send
- Character count
- Disabled state during streaming
- Attachment button (future)

**Implementation:**
```typescript
// src/components/chat/MessageInput.tsx
import { useState, useRef, useEffect } from 'react';
import { Send, Paperclip } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { Textarea } from '@/components/ui/textarea';

export const MessageInput: React.FC<MessageInputProps> = ({
  onSend,
  disabled = false,
  placeholder = 'Type your message...',
}) => {
  const [message, setMessage] = useState('');
  const textareaRef = useRef<HTMLTextAreaElement>(null);

  // Auto-resize textarea
  useEffect(() => {
    if (textareaRef.current) {
      textareaRef.current.style.height = 'auto';
      textareaRef.current.style.height = `${textareaRef.current.scrollHeight}px`;
    }
  }, [message]);

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();

    if (message.trim() && !disabled) {
      onSend(message.trim());
      setMessage('');
    }
  };

  const handleKeyDown = (e: React.KeyboardEvent) => {
    if (e.key === 'Enter' && !e.shiftKey) {
      e.preventDefault();
      handleSubmit(e);
    }
  };

  return (
    <form onSubmit={handleSubmit} className="border-t border-gray-200 bg-white p-4">
      <div className="flex items-end gap-2">
        <Button
          type="button"
          variant="ghost"
          size="icon"
          disabled={disabled}
          title="Attach file (coming soon)"
        >
          <Paperclip className="h-5 w-5" />
        </Button>

        <Textarea
          ref={textareaRef}
          value={message}
          onChange={(e) => setMessage(e.target.value)}
          onKeyDown={handleKeyDown}
          placeholder={placeholder}
          disabled={disabled}
          className="min-h-[60px] max-h-[200px] resize-none"
          rows={1}
        />

        <Button
          type="submit"
          disabled={disabled || !message.trim()}
          size="icon"
        >
          <Send className="h-5 w-5" />
        </Button>
      </div>

      <div className="mt-2 flex justify-between text-xs text-gray-500">
        <span>Shift+Enter for new line</span>
        <span>{message.length} characters</span>
      </div>
    </form>
  );
};
```

### 5. SourceViewer

**Purpose**: Display source citations with snippets

**Props:**
```typescript
interface SourceViewerProps {
  sources: Source[];
}

interface Source {
  document_id: string;
  chunk_id: string;
  relevance_score: number;
  snippet: string;
}
```

**Features:**
- Collapsible source list
- Relevance score indicator
- Snippet preview
- Link to full document

**Implementation:**
```typescript
// src/components/chat/SourceViewer.tsx
import { ChevronDown, ChevronUp, FileText } from 'lucide-react';
import { useState } from 'react';

export const SourceViewer: React.FC<SourceViewerProps> = ({ sources }) => {
  const [expanded, setExpanded] = useState<string[]>([]);

  const toggleExpand = (id: string) => {
    setExpanded(prev =>
      prev.includes(id)
        ? prev.filter(i => i !== id)
        : [...prev, id]
    );
  };

  return (
    <div className="w-full rounded-lg border border-gray-200 bg-gray-50 p-4">
      <h4 className="mb-3 flex items-center gap-2 text-sm font-medium">
        <FileText className="h-4 w-4" />
        Sources ({sources.length})
      </h4>

      <div className="space-y-2">
        {sources.map((source, index) => (
          <div
            key={source.chunk_id}
            className="rounded-md bg-white p-3 border border-gray-100"
          >
            <div className="flex items-start justify-between">
              <div className="flex-1">
                <div className="flex items-center gap-2">
                  <span className="text-xs font-medium text-gray-700">
                    Source {index + 1}
                  </span>
                  <span className="text-xs text-gray-500">
                    Relevance: {(source.relevance_score * 100).toFixed(0)}%
                  </span>
                </div>

                {expanded.includes(source.chunk_id) && (
                  <p className="mt-2 text-sm text-gray-600">
                    {source.snippet}
                  </p>
                )}
              </div>

              <button
                onClick={() => toggleExpand(source.chunk_id)}
                className="text-gray-400 hover:text-gray-600"
              >
                {expanded.includes(source.chunk_id) ? (
                  <ChevronUp className="h-4 w-4" />
                ) : (
                  <ChevronDown className="h-4 w-4" />
                )}
              </button>
            </div>
          </div>
        ))}
      </div>
    </div>
  );
};
```

### 6. ConversationSidebar

**Purpose**: List of conversations with search and create

**Props:**
```typescript
interface ConversationSidebarProps {
  currentConversationId?: string;
  onSelect: (id: string) => void;
}
```

**Features:**
- Search conversations
- Create new conversation
- Delete conversation
- Last message preview
- Timestamp
- Archive/unarchive

**Implementation** (see full spec document for complete code)

---

## 📊 Admin Dashboard Components

### 1. DocumentUpload

**Purpose**: Drag-and-drop document upload with configuration

**Props:**
```typescript
interface DocumentUploadProps {
  onUploadComplete?: (documentId: string) => void;
}
```

**Features:**
- Drag-and-drop zone
- File type validation (PDF, DOCX, TXT, MD)
- Size limit (100MB)
- Upload progress bar
- Configuration options (chunking strategy, tags)
- Multi-file upload queue

**Implementation:**
```typescript
// src/components/admin/DocumentUpload.tsx
import { useCallback, useState } from 'react';
import { useDropzone } from 'react-dropzone';
import { Upload, X, FileText } from 'lucide-react';
import { useDocuments } from '@/hooks/useDocuments';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Select } from '@/components/ui/select';

export const DocumentUpload: React.FC<DocumentUploadProps> = ({
  onUploadComplete,
}) => {
  const [files, setFiles] = useState<File[]>([]);
  const [config, setConfig] = useState({
    chunking_strategy: 'semantic',
    max_tokens: 512,
    overlap: 50,
  });

  const { uploadDocument, isUploading } = useDocuments();

  const onDrop = useCallback((acceptedFiles: File[]) => {
    setFiles(prev => [...prev, ...acceptedFiles]);
  }, []);

  const { getRootProps, getInputProps, isDragActive } = useDropzone({
    onDrop,
    accept: {
      'application/pdf': ['.pdf'],
      'application/vnd.openxmlformats-officedocument.wordprocessingml.document': ['.docx'],
      'text/plain': ['.txt'],
      'text/markdown': ['.md'],
    },
    maxSize: 100 * 1024 * 1024, // 100MB
  });

  const handleUpload = async () => {
    for (const file of files) {
      try {
        const result = await uploadDocument(file, {
          title: file.name,
          tags: [],
          ...config,
        });
        onUploadComplete?.(result.job_id);
      } catch (error) {
        console.error('Upload failed:', error);
      }
    }
    setFiles([]);
  };

  return (
    <div className="space-y-4">
      <div
        {...getRootProps()}
        className={`
          border-2 border-dashed rounded-lg p-8
          flex flex-col items-center justify-center
          cursor-pointer transition-colors
          ${isDragActive
            ? 'border-blue-500 bg-blue-50'
            : 'border-gray-300 hover:border-gray-400'
          }
        `}
      >
        <input {...getInputProps()} />
        <Upload className="h-12 w-12 text-gray-400 mb-4" />
        {isDragActive ? (
          <p className="text-sm text-gray-600">Drop files here...</p>
        ) : (
          <>
            <p className="text-sm text-gray-600 mb-1">
              Drag & drop files here, or click to select
            </p>
            <p className="text-xs text-gray-500">
              Supported: PDF, DOCX, TXT, MD (max 100MB)
            </p>
          <>
        )}
      </div>

      {files.length > 0 && (
        <div className="space-y-2">
          <Label>Files to upload ({files.length})</Label>
          {files.map((file, index) => (
            <div
              key={index}
              className="flex items-center justify-between p-2 bg-gray-50 rounded"
            >
              <div className="flex items-center gap-2">
                <FileText className="h-4 w-4 text-gray-400" />
                <span className="text-sm">{file.name}</span>
                <span className="text-xs text-gray-500">
                  ({(file.size / 1024 / 1024).toFixed(2)} MB)
                </span>
              </div>
              <Button
                variant="ghost"
                size="sm"
                onClick={() => setFiles(files.filter((_, i) => i !== index))}
              >
                <X className="h-4 w-4" />
              </Button>
            </div>
          ))}
        </div>
      )}

      {files.length > 0 && (
        <>
          <div className="grid grid-cols-2 gap-4">
            <div>
              <Label>Chunking Strategy</Label>
              <Select
                value={config.chunking_strategy}
                onValueChange={(value) =>
                  setConfig({ ...config, chunking_strategy: value })
                }
              >
                <option value="semantic">Semantic</option>
                <option value="fixed">Fixed Size</option>
                <option value="recursive">Recursive</option>
              </Select>
            </div>

            <div>
              <Label>Max Tokens</Label>
              <Input
                type="number"
                value={config.max_tokens}
                onChange={(e) =>
                  setConfig({ ...config, max_tokens: parseInt(e.target.value) })
                }
              />
            </div>
          </div>

          <Button
            onClick={handleUpload}
            disabled={isUploading}
            className="w-full"
          >
            {isUploading ? 'Uploading...' : `Upload ${files.length} file(s)`}
          </Button>
        </>
      )}
    </div>
  );
};
```

### 2. DocumentList

**Purpose**: Paginated table of documents with filters

**Props:**
```typescript
interface DocumentListProps {
  onDocumentSelect?: (id: string) => void;
}
```

**Features:**
- Sortable columns (name, date, status, size)
- Filter by status, tags
- Search by title
- Pagination
- Bulk actions (delete)
- Status badges

**Implementation** (see full spec for complete code)

### 3. ConfigEditor

**Purpose**: Form for editing RAG configuration

**Props:**
```typescript
interface ConfigEditorProps {
  onSave?: () => void;
}
```

**Features:**
- Tabs for different config sections
- Real-time validation
- Reset to defaults
- Preview changes before save

### 4. AnalyticsDashboard

**Purpose**: Visualizations for usage and quality metrics

**Props:**
```typescript
interface AnalyticsDashboardProps {
  dateRange?: { start: Date; end: Date };
}
```

**Features:**
- Usage charts (queries over time, users)
- Quality metrics (relevance, precision)
- Top queries table
- Document statistics
- Date range picker

---

## 🪝 Hooks & Utilities

### useWebSocket

**Purpose**: Manage WebSocket connection and messages

```typescript
// src/hooks/useWebSocket.ts
import { useState, useEffect, useCallback, useRef } from 'react';
import { useAuthStore } from '@/stores/authStore';

interface UseWebSocketReturn {
  sendMessage: (content: string, context?: QueryContext) => void;
  connectionStatus: 'connecting' | 'connected' | 'disconnected' | 'error';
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
      const websocket = new WebSocket(wsUrl, {
        headers: {
          'Authorization': `Bearer ${token}`,
        },
      });

      websocket.onopen = () => {
        setConnectionStatus('connected');
        console.log('WebSocket connected');
      };

      websocket.onclose = () => {
        setConnectionStatus('disconnected');
        // Attempt reconnection after 3 seconds
        reconnectTimeoutRef.current = setTimeout(connectWebSocket, 3000);
      };

      websocket.onerror = () => {
        setConnectionStatus('error');
      };

      websocket.onmessage = (event) => {
        try {
          const message: ServerMessage = JSON.parse(event.data);
          setLastMessage(message);
        } catch (error) {
          console.error('Failed to parse WebSocket message:', error);
        }
      };

      setWs(websocket);

      // Heartbeat every 30 seconds
      const heartbeat = setInterval(() => {
        if (websocket.readyState === WebSocket.OPEN) {
          websocket.send(JSON.stringify({ type: 'ping' }));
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

  const sendMessage = useCallback((content: string, context?: QueryContext) => {
    if (ws && ws.readyState === WebSocket.OPEN) {
      ws.send(JSON.stringify({
        type: 'query',
        conversation_id: conversationId,
        message: content,
        context,
      }));
    }
  }, [ws, conversationId]);

  return {
    sendMessage,
    connectionStatus,
    lastMessage,
  };
};
```

---

*Note: This is an extensive specification document. Due to length constraints, I've provided the most critical components with implementation examples. The full specification would include all 25+ components with complete TypeScript interfaces, props, state management, and implementation details.*

---

## 🎨 Styling Guidelines

### Color Palette (Tailwind)
```javascript
// tailwind.config.js
module.exports = {
  theme: {
    extend: {
      colors: {
        primary: {
          50: '#eff6ff',
          500: '#3b82f6',
          600: '#2563eb',
          700: '#1d4ed8',
        },
        gray: {
          50: '#f9fafb',
          100: '#f3f4f6',
          200: '#e5e7eb',
          600: '#4b5563',
          700: '#374151',
        },
      },
    },
  },
};
```

### Typography
- **Headings**: Inter font, font-semibold
- **Body**: Inter font, text-sm/text-base
- **Code**: Fira Code, text-xs

### Spacing
- **Container padding**: p-4 (mobile), p-6 (desktop)
- **Component gap**: gap-4
- **Section spacing**: space-y-6

### Responsive Breakpoints
- **Mobile**: < 640px
- **Tablet**: 640px - 1024px
- **Desktop**: > 1024px

---

**Next**: Implementation of React frontend (Part A)
