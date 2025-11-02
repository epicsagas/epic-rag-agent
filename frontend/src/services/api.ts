import axios, { AxiosInstance, AxiosError } from 'axios';
import type {
  LoginRequest,
  LoginResponse,
  Conversation,
  CreateConversationRequest,
  Message,
  PaginationParams,
  PaginatedResponse,
  Document,
  DocumentUploadResponse,
  RAGConfig,
  UsageStats,
  QualityMetrics,
  ApiError,
} from '../types/api';
import type { DocumentUploadData } from '../types/document';
import { useAuthStore } from '../stores/authStore';

class ApiService {
  private client: AxiosInstance;

  constructor() {
    this.client = axios.create({
      baseURL: import.meta.env.VITE_API_URL || 'http://localhost:8080',
      timeout: 30000,
      headers: {
        'Content-Type': 'application/json',
      },
    });

    this.client.interceptors.request.use(
      (config) => {
        const token = useAuthStore.getState().token;
        if (token) {
          config.headers.Authorization = `Bearer ${token}`;
        }
        return config;
      },
      (error) => Promise.reject(error)
    );

    this.client.interceptors.response.use(
      (response) => response,
      (error: AxiosError<ApiError>) => {
        if (error.response?.status === 401) {
          useAuthStore.getState().logout();
          window.location.href = '/login';
        }
        return Promise.reject(error);
      }
    );
  }

  // Auth
  async login(username: string, password: string): Promise<LoginResponse> {
    const response = await this.client.post<LoginResponse>('/auth/login', {
      username,
      password,
    });
    return response.data;
  }

  // Conversations
  async getConversations(
    params: PaginationParams
  ): Promise<PaginatedResponse<Conversation>> {
    const response = await this.client.get<PaginatedResponse<Conversation>>(
      '/api/v1/conversations',
      { params }
    );
    return response.data;
  }

  async getConversation(id: string): Promise<Conversation> {
    const response = await this.client.get<Conversation>(
      `/api/v1/conversations/${id}`
    );
    return response.data;
  }

  async createConversation(
    data: CreateConversationRequest
  ): Promise<Conversation> {
    const response = await this.client.post<Conversation>(
      '/api/v1/conversations',
      data
    );
    return response.data;
  }

  async deleteConversation(id: string): Promise<void> {
    await this.client.delete(`/api/v1/conversations/${id}`);
  }

  async getMessages(
    conversationId: string,
    params: PaginationParams
  ): Promise<PaginatedResponse<Message>> {
    const response = await this.client.get<PaginatedResponse<Message>>(
      `/api/v1/conversations/${conversationId}/messages`,
      { params }
    );
    return response.data;
  }

  // Documents
  async getDocuments(
    params: PaginationParams & { status?: string; tags?: string }
  ): Promise<PaginatedResponse<Document>> {
    const response = await this.client.get<PaginatedResponse<Document>>(
      '/api/v1/documents',
      { params }
    );
    return response.data;
  }

  async getDocument(id: string): Promise<Document> {
    const response = await this.client.get<Document>(
      `/api/v1/documents/${id}`
    );
    return response.data;
  }

  async uploadDocument(
    data: DocumentUploadData
  ): Promise<DocumentUploadResponse> {
    const formData = new FormData();
    formData.append('file', data.file);
    formData.append('title', data.title);
    if (data.description) {
      formData.append('description', data.description);
    }
    if (data.tags && data.tags.length > 0) {
      formData.append('tags', JSON.stringify(data.tags));
    }

    const response = await this.client.post<DocumentUploadResponse>(
      '/api/v1/documents',
      formData,
      {
        headers: {
          'Content-Type': 'multipart/form-data',
        },
      }
    );
    return response.data;
  }

  async deleteDocument(id: string): Promise<void> {
    await this.client.delete(`/api/v1/documents/${id}`);
  }

  async getDocumentStatus(jobId: string): Promise<{ status: string; progress?: number }> {
    const response = await this.client.get<{ status: string; progress?: number }>(
      `/api/v1/documents/status/${jobId}`
    );
    return response.data;
  }

  // Configuration
  async getConfig(): Promise<RAGConfig> {
    const response = await this.client.get<RAGConfig>('/api/v1/config/rag');
    return response.data;
  }

  async updateConfig(config: RAGConfig): Promise<RAGConfig> {
    const response = await this.client.put<RAGConfig>(
      '/api/v1/config/rag',
      config
    );
    return response.data;
  }

  // Analytics
  async getUsageStats(
    startDate?: string,
    endDate?: string
  ): Promise<UsageStats> {
    const response = await this.client.get<UsageStats>(
      '/api/v1/analytics/usage',
      {
        params: { start_date: startDate, end_date: endDate },
      }
    );
    return response.data;
  }

  async getQualityMetrics(conversationId: string): Promise<QualityMetrics> {
    const response = await this.client.get<QualityMetrics>(
      `/api/v1/analytics/quality/${conversationId}`
    );
    return response.data;
  }
}

export const apiService = new ApiService();
