export type DocumentStatus = 'pending' | 'processing' | 'completed' | 'failed';

export interface DocumentFilter {
  status?: DocumentStatus;
  tags?: string[];
  search?: string;
}

export interface DocumentUploadData {
  file: File;
  title: string;
  description?: string;
  tags?: string[];
}
