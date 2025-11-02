import { useState } from 'react';
import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { Save, RotateCcw } from 'lucide-react';
import { apiService } from '../../services/api';
import type { RAGConfig } from '../../types/api';

export default function ConfigEditor() {
  const queryClient = useQueryClient();
  const [hasChanges, setHasChanges] = useState(false);

  const { data: config, isLoading } = useQuery({
    queryKey: ['config'],
    queryFn: () => apiService.getConfig(),
  });

  const [localConfig, setLocalConfig] = useState<RAGConfig | null>(null);

  const updateMutation = useMutation({
    mutationFn: (newConfig: RAGConfig) => apiService.updateConfig(newConfig),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['config'] });
      setHasChanges(false);
    },
  });

  const currentConfig = localConfig || config;

  const handleChange = (section: keyof RAGConfig, key: string, value: any) => {
    if (!currentConfig) return;

    const updated = {
      ...currentConfig,
      [section]: {
        ...currentConfig[section],
        [key]: value,
      },
    };
    setLocalConfig(updated);
    setHasChanges(true);
  };

  const handleSave = async () => {
    if (localConfig) {
      await updateMutation.mutateAsync(localConfig);
    }
  };

  const handleReset = () => {
    setLocalConfig(null);
    setHasChanges(false);
  };

  if (isLoading) {
    return (
      <div className="bg-card rounded-lg border p-6">
        <div className="text-center text-muted-foreground">Loading configuration...</div>
      </div>
    );
  }

  if (!currentConfig) return null;

  return (
    <div className="bg-card rounded-lg border p-6">
      <div className="flex items-center justify-between mb-6">
        <h2 className="text-xl font-semibold text-foreground">RAG Configuration</h2>
        <div className="flex items-center gap-2">
          {hasChanges && (
            <button
              onClick={handleReset}
              className="flex items-center gap-2 px-4 py-2 border border-input rounded-lg hover:bg-accent transition-colors"
            >
              <RotateCcw className="w-4 h-4" />
              Reset
            </button>
          )}
          <button
            onClick={handleSave}
            disabled={!hasChanges || updateMutation.isPending}
            className="flex items-center gap-2 px-4 py-2 bg-primary text-primary-foreground rounded-lg hover:bg-primary/90 disabled:opacity-50 disabled:cursor-not-allowed transition-colors"
          >
            <Save className="w-4 h-4" />
            {updateMutation.isPending ? 'Saving...' : 'Save Changes'}
          </button>
        </div>
      </div>

      <div className="space-y-8">
        {/* Chunking Configuration */}
        <div>
          <h3 className="text-lg font-medium text-foreground mb-4 pb-2 border-b">
            Chunking Strategy
          </h3>
          <div className="grid grid-cols-2 gap-4">
            <div>
              <label className="block text-sm font-medium text-foreground mb-2">
                Chunk Size
              </label>
              <input
                type="number"
                value={currentConfig.chunking.chunk_size}
                onChange={(e) =>
                  handleChange('chunking', 'chunk_size', parseInt(e.target.value))
                }
                className="w-full px-4 py-2 border border-input rounded-lg bg-background text-foreground focus:outline-none focus:ring-2 focus:ring-ring"
              />
              <p className="mt-1 text-xs text-muted-foreground">
                Number of characters per chunk
              </p>
            </div>
            <div>
              <label className="block text-sm font-medium text-foreground mb-2">
                Chunk Overlap
              </label>
              <input
                type="number"
                value={currentConfig.chunking.chunk_overlap}
                onChange={(e) =>
                  handleChange('chunking', 'chunk_overlap', parseInt(e.target.value))
                }
                className="w-full px-4 py-2 border border-input rounded-lg bg-background text-foreground focus:outline-none focus:ring-2 focus:ring-ring"
              />
              <p className="mt-1 text-xs text-muted-foreground">
                Overlap between consecutive chunks
              </p>
            </div>
            <div>
              <label className="block text-sm font-medium text-foreground mb-2">
                Strategy
              </label>
              <select
                value={currentConfig.chunking.strategy}
                onChange={(e) => handleChange('chunking', 'strategy', e.target.value)}
                className="w-full px-4 py-2 border border-input rounded-lg bg-background text-foreground focus:outline-none focus:ring-2 focus:ring-ring"
              >
                <option value="recursive">Recursive</option>
                <option value="semantic">Semantic</option>
                <option value="fixed">Fixed Size</option>
              </select>
            </div>
          </div>
        </div>

        {/* Retrieval Configuration */}
        <div>
          <h3 className="text-lg font-medium text-foreground mb-4 pb-2 border-b">
            Retrieval Settings
          </h3>
          <div className="grid grid-cols-2 gap-4">
            <div>
              <label className="block text-sm font-medium text-foreground mb-2">
                Top K Results
              </label>
              <input
                type="number"
                value={currentConfig.retrieval.top_k}
                onChange={(e) =>
                  handleChange('retrieval', 'top_k', parseInt(e.target.value))
                }
                className="w-full px-4 py-2 border border-input rounded-lg bg-background text-foreground focus:outline-none focus:ring-2 focus:ring-ring"
              />
            </div>
            <div>
              <label className="block text-sm font-medium text-foreground mb-2">
                Min Relevance Score
              </label>
              <input
                type="number"
                step="0.01"
                value={currentConfig.retrieval.min_relevance_score}
                onChange={(e) =>
                  handleChange('retrieval', 'min_relevance_score', parseFloat(e.target.value))
                }
                className="w-full px-4 py-2 border border-input rounded-lg bg-background text-foreground focus:outline-none focus:ring-2 focus:ring-ring"
              />
            </div>
            <div>
              <label className="block text-sm font-medium text-foreground mb-2">
                Hybrid Search Weight
              </label>
              <input
                type="number"
                step="0.1"
                min="0"
                max="1"
                value={currentConfig.retrieval.hybrid_search_weight}
                onChange={(e) =>
                  handleChange('retrieval', 'hybrid_search_weight', parseFloat(e.target.value))
                }
                className="w-full px-4 py-2 border border-input rounded-lg bg-background text-foreground focus:outline-none focus:ring-2 focus:ring-ring"
              />
              <p className="mt-1 text-xs text-muted-foreground">
                Balance between keyword (0) and vector (1) search
              </p>
            </div>
            <div className="flex items-center">
              <input
                type="checkbox"
                checked={currentConfig.retrieval.enable_reranking}
                onChange={(e) =>
                  handleChange('retrieval', 'enable_reranking', e.target.checked)
                }
                className="w-4 h-4 border-input rounded text-primary focus:ring-2 focus:ring-ring"
              />
              <label className="ml-2 text-sm font-medium text-foreground">
                Enable Reranking
              </label>
            </div>
          </div>
        </div>

        {/* Generation Configuration */}
        <div>
          <h3 className="text-lg font-medium text-foreground mb-4 pb-2 border-b">
            Generation Parameters
          </h3>
          <div className="grid grid-cols-2 gap-4">
            <div>
              <label className="block text-sm font-medium text-foreground mb-2">
                Model
              </label>
              <select
                value={currentConfig.generation.model}
                onChange={(e) => handleChange('generation', 'model', e.target.value)}
                className="w-full px-4 py-2 border border-input rounded-lg bg-background text-foreground focus:outline-none focus:ring-2 focus:ring-ring"
              >
                <option value="gpt-4">GPT-4</option>
                <option value="gpt-3.5-turbo">GPT-3.5 Turbo</option>
                <option value="claude-3-opus">Claude 3 Opus</option>
                <option value="claude-3-sonnet">Claude 3 Sonnet</option>
              </select>
            </div>
            <div>
              <label className="block text-sm font-medium text-foreground mb-2">
                Temperature
              </label>
              <input
                type="number"
                step="0.1"
                min="0"
                max="2"
                value={currentConfig.generation.temperature}
                onChange={(e) =>
                  handleChange('generation', 'temperature', parseFloat(e.target.value))
                }
                className="w-full px-4 py-2 border border-input rounded-lg bg-background text-foreground focus:outline-none focus:ring-2 focus:ring-ring"
              />
            </div>
            <div>
              <label className="block text-sm font-medium text-foreground mb-2">
                Max Tokens
              </label>
              <input
                type="number"
                value={currentConfig.generation.max_tokens}
                onChange={(e) =>
                  handleChange('generation', 'max_tokens', parseInt(e.target.value))
                }
                className="w-full px-4 py-2 border border-input rounded-lg bg-background text-foreground focus:outline-none focus:ring-2 focus:ring-ring"
              />
            </div>
            <div className="col-span-2">
              <label className="block text-sm font-medium text-foreground mb-2">
                System Prompt
              </label>
              <textarea
                value={currentConfig.generation.system_prompt}
                onChange={(e) =>
                  handleChange('generation', 'system_prompt', e.target.value)
                }
                rows={4}
                className="w-full px-4 py-2 border border-input rounded-lg bg-background text-foreground focus:outline-none focus:ring-2 focus:ring-ring resize-none"
              />
            </div>
          </div>
        </div>
      </div>

      {updateMutation.isError && (
        <div className="mt-6 p-3 bg-destructive/10 border border-destructive/20 rounded-lg text-destructive text-sm">
          Failed to save configuration. Please try again.
        </div>
      )}

      {updateMutation.isSuccess && (
        <div className="mt-6 p-3 bg-green-500/10 border border-green-500/20 rounded-lg text-green-600 text-sm">
          Configuration saved successfully!
        </div>
      )}
    </div>
  );
}
