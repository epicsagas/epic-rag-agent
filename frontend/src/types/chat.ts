export type ConnectionStatus = 'connecting' | 'connected' | 'disconnected' | 'error';

export interface QueryContext {
  search_type?: 'hybrid' | 'vector' | 'keyword';
  top_k?: number;
  filters?: Record<string, any>;
}

export type ClientMessage =
  | { type: 'ping' }
  | {
      type: 'query';
      conversation_id: string;
      message: string;
      context?: QueryContext;
    };

export type ServerMessage =
  | { type: 'pong'; timestamp: string }
  | {
      type: 'response_start';
      message_id: string;
      conversation_id: string;
    }
  | {
      type: 'content_delta';
      message_id: string;
      delta: string;
    }
  | {
      type: 'response_end';
      message_id: string;
      metadata: ResponseMetadata;
    }
  | {
      type: 'error';
      error_code: string;
      message: string;
    };

export interface ResponseMetadata {
  sources: Array<{
    document_id: string;
    document_title: string;
    chunk_id: string;
    content: string;
    relevance_score: number;
  }>;
  tokens: {
    prompt: number;
    completion: number;
    total: number;
  };
  retrieval_time_ms: number;
  generation_time_ms: number;
  model: string;
}
