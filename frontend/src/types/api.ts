export interface LoginRequest {
  username: string;
  password: string;
}

export interface LoginResponse {
  token: string;
  user: {
    id: string;
    username: string;
    role: string;
  };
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

export interface CreateConversationRequest {
  title: string;
  context?: Record<string, any>;
}

export interface Message {
  id: string;
  conversation_id: string;
  role: 'user' | 'assistant' | 'system';
  content: string;
  created_at: string;
  metadata?: MessageMetadata;
}

export interface MessageMetadata {
  sources?: Source[];
  tokens?: {
    prompt: number;
    completion: number;
    total: number;
  };
  retrieval_time_ms?: number;
  generation_time_ms?: number;
  model?: string;
}

export interface Source {
  document_id: string;
  document_title: string;
  chunk_id: string;
  content: string;
  relevance_score: number;
  metadata?: Record<string, any>;
}

export interface PaginationParams {
  page: number;
  limit: number;
}

export interface PaginatedResponse<T> {
  data: T[];
  pagination: {
    page: number;
    limit: number;
    total: number;
    total_pages: number;
  };
}

export type DocumentStatus = 'pending' | 'processing' | 'completed' | 'failed';

export interface Document {
  id: string;
  user_id: string;
  title: string;
  description?: string;
  file_name: string;
  file_size: number;
  mime_type: string;
  status: DocumentStatus;
  uploaded_at: string;
  processed_at?: string;
  chunk_count?: number;
  tags?: string[];
  metadata?: Record<string, any>;
  error_message?: string;
}

export interface DocumentUploadResponse {
  document_id: string;
  job_id: string;
  status: string;
}

export interface RAGConfig {
  chunking: {
    chunk_size: number;
    chunk_overlap: number;
    strategy: string;
  };
  retrieval: {
    top_k: number;
    min_relevance_score: number;
    hybrid_search_weight: number;
    enable_reranking: boolean;
  };
  generation: {
    model: string;
    temperature: number;
    max_tokens: number;
    system_prompt: string;
  };
}

export interface UsageStats {
  total_queries: number;
  total_tokens: number;
  avg_response_time_ms: number;
  queries_by_date: Array<{ date: string; count: number }>;
}

export interface QualityMetrics {
  conversation_id: string;
  avg_relevance_score: number;
  avg_response_time_ms: number;
  total_tokens: number;
  feedback_count: number;
  avg_feedback_score?: number;
}

export interface ApiError {
  error: string;
  message: string;
  details?: Record<string, any>;
}
