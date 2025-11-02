import { useState } from 'react';
import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { Trash2, FileText, Search, Filter } from 'lucide-react';
import { apiService } from '../../services/api';
import type { Document, DocumentStatus } from '../../types/api';

export default function DocumentList() {
  const [page, setPage] = useState(1);
  const [search, setSearch] = useState('');
  const [statusFilter, setStatusFilter] = useState<DocumentStatus | ''>('');
  const queryClient = useQueryClient();

  const { data, isLoading } = useQuery({
    queryKey: ['documents', page, statusFilter],
    queryFn: () =>
      apiService.getDocuments({
        page,
        limit: 20,
        status: statusFilter || undefined,
      }),
  });

  const deleteMutation = useMutation({
    mutationFn: (id: string) => apiService.deleteDocument(id),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['documents'] });
    },
  });

  const handleDelete = async (id: string) => {
    if (confirm('Delete this document?')) {
      await deleteMutation.mutateAsync(id);
    }
  };

  const filteredDocuments = data?.data.filter((doc: Document) =>
    search ? doc.title.toLowerCase().includes(search.toLowerCase()) : true
  ) || [];

  const getStatusBadge = (status: DocumentStatus) => {
    const config = {
      pending: 'bg-yellow-500/10 text-yellow-600 border-yellow-500/20',
      processing: 'bg-blue-500/10 text-blue-600 border-blue-500/20',
      completed: 'bg-green-500/10 text-green-600 border-green-500/20',
      failed: 'bg-red-500/10 text-red-600 border-red-500/20',
    };
    return config[status] || config.pending;
  };

  return (
    <div className="bg-card rounded-lg border p-6">
      <div className="flex items-center justify-between mb-6">
        <h2 className="text-xl font-semibold text-foreground">Documents</h2>
        <div className="flex items-center gap-2">
          <div className="relative">
            <Search className="absolute left-3 top-1/2 -translate-y-1/2 w-4 h-4 text-muted-foreground" />
            <input
              type="text"
              value={search}
              onChange={(e) => setSearch(e.target.value)}
              placeholder="Search documents..."
              className="pl-10 pr-4 py-2 border border-input rounded-lg bg-background text-foreground focus:outline-none focus:ring-2 focus:ring-ring"
            />
          </div>
          <select
            value={statusFilter}
            onChange={(e) => setStatusFilter(e.target.value as DocumentStatus | '')}
            className="px-4 py-2 border border-input rounded-lg bg-background text-foreground focus:outline-none focus:ring-2 focus:ring-ring"
          >
            <option value="">All Status</option>
            <option value="pending">Pending</option>
            <option value="processing">Processing</option>
            <option value="completed">Completed</option>
            <option value="failed">Failed</option>
          </select>
        </div>
      </div>

      {isLoading ? (
        <div className="text-center py-12 text-muted-foreground">
          Loading documents...
        </div>
      ) : filteredDocuments.length === 0 ? (
        <div className="text-center py-12 text-muted-foreground">
          <FileText className="w-12 h-12 mx-auto mb-4 opacity-50" />
          <p>No documents found</p>
        </div>
      ) : (
        <>
          <div className="overflow-x-auto">
            <table className="w-full">
              <thead>
                <tr className="border-b text-left">
                  <th className="pb-3 text-sm font-medium text-muted-foreground">Title</th>
                  <th className="pb-3 text-sm font-medium text-muted-foreground">Status</th>
                  <th className="pb-3 text-sm font-medium text-muted-foreground">Size</th>
                  <th className="pb-3 text-sm font-medium text-muted-foreground">Chunks</th>
                  <th className="pb-3 text-sm font-medium text-muted-foreground">Uploaded</th>
                  <th className="pb-3 text-sm font-medium text-muted-foreground">Tags</th>
                  <th className="pb-3 text-sm font-medium text-muted-foreground"></th>
                </tr>
              </thead>
              <tbody>
                {filteredDocuments.map((doc: Document) => (
                  <tr key={doc.id} className="border-b last:border-0">
                    <td className="py-4">
                      <div>
                        <p className="font-medium text-foreground">{doc.title}</p>
                        {doc.description && (
                          <p className="text-sm text-muted-foreground line-clamp-1">
                            {doc.description}
                          </p>
                        )}
                      </div>
                    </td>
                    <td className="py-4">
                      <span
                        className={`inline-block px-2 py-1 text-xs font-medium rounded border ${getStatusBadge(
                          doc.status
                        )}`}
                      >
                        {doc.status}
                      </span>
                    </td>
                    <td className="py-4 text-sm text-muted-foreground">
                      {(doc.file_size / 1024 / 1024).toFixed(2)} MB
                    </td>
                    <td className="py-4 text-sm text-muted-foreground">
                      {doc.chunk_count || '-'}
                    </td>
                    <td className="py-4 text-sm text-muted-foreground">
                      {new Date(doc.uploaded_at).toLocaleDateString()}
                    </td>
                    <td className="py-4">
                      <div className="flex flex-wrap gap-1">
                        {doc.tags?.slice(0, 2).map((tag, i) => (
                          <span
                            key={i}
                            className="px-2 py-0.5 text-xs bg-secondary text-secondary-foreground rounded"
                          >
                            {tag}
                          </span>
                        ))}
                        {doc.tags && doc.tags.length > 2 && (
                          <span className="px-2 py-0.5 text-xs text-muted-foreground">
                            +{doc.tags.length - 2}
                          </span>
                        )}
                      </div>
                    </td>
                    <td className="py-4">
                      <button
                        onClick={() => handleDelete(doc.id)}
                        className="p-2 hover:bg-destructive/20 rounded-lg transition-colors"
                        title="Delete document"
                      >
                        <Trash2 className="w-4 h-4 text-destructive" />
                      </button>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>

          {data && data.pagination.total_pages > 1 && (
            <div className="flex items-center justify-center gap-2 mt-6">
              <button
                onClick={() => setPage((p) => Math.max(1, p - 1))}
                disabled={page === 1}
                className="px-4 py-2 border border-input rounded-lg hover:bg-accent disabled:opacity-50 disabled:cursor-not-allowed transition-colors"
              >
                Previous
              </button>
              <span className="text-sm text-muted-foreground">
                Page {page} of {data.pagination.total_pages}
              </span>
              <button
                onClick={() => setPage((p) => Math.min(data.pagination.total_pages, p + 1))}
                disabled={page === data.pagination.total_pages}
                className="px-4 py-2 border border-input rounded-lg hover:bg-accent disabled:opacity-50 disabled:cursor-not-allowed transition-colors"
              >
                Next
              </button>
            </div>
          )}
        </>
      )}
    </div>
  );
}
