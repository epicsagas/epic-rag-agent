import { useState } from 'react';
import ReactMarkdown from 'react-markdown';
import { Copy, Check, ChevronDown, ChevronUp } from 'lucide-react';
import type { Message } from '../../types/api';

interface MessageItemProps {
  message: Message;
  isStreaming?: boolean;
}

export default function MessageItem({ message, isStreaming = false }: MessageItemProps) {
  const [copied, setCopied] = useState(false);
  const [showSources, setShowSources] = useState(false);

  const isUser = message.role === 'user';
  const hasSources = message.metadata?.sources && message.metadata.sources.length > 0;

  const handleCopy = async () => {
    await navigator.clipboard.writeText(message.content);
    setCopied(true);
    setTimeout(() => setCopied(false), 2000);
  };

  return (
    <div className={`flex ${isUser ? 'justify-end' : 'justify-start'} gap-3`}>
      {!isUser && (
        <div className="w-8 h-8 rounded-full bg-primary flex items-center justify-center text-primary-foreground text-sm font-medium flex-shrink-0">
          AI
        </div>
      )}

      <div className={`flex flex-col max-w-[70%] ${isUser ? 'items-end' : 'items-start'}`}>
        <div
          className={`rounded-lg px-4 py-3 ${
            isUser
              ? 'bg-primary text-primary-foreground'
              : 'bg-muted text-foreground border border-border'
          }`}
        >
          <div className="prose prose-sm max-w-none dark:prose-invert">
            <ReactMarkdown>{message.content}</ReactMarkdown>
          </div>

          {isStreaming && (
            <span className="inline-block w-2 h-4 ml-1 bg-current animate-pulse" />
          )}
        </div>

        <div className="flex items-center gap-2 mt-2 text-xs text-muted-foreground">
          <span>{new Date(message.created_at).toLocaleTimeString()}</span>

          {!isUser && !isStreaming && (
            <button
              onClick={handleCopy}
              className="p-1 hover:bg-accent rounded transition-colors"
              title="Copy message"
            >
              {copied ? (
                <Check className="w-3 h-3" />
              ) : (
                <Copy className="w-3 h-3" />
              )}
            </button>
          )}

          {hasSources && (
            <button
              onClick={() => setShowSources(!showSources)}
              className="flex items-center gap-1 px-2 py-1 hover:bg-accent rounded transition-colors"
            >
              <span>{message.metadata!.sources!.length} sources</span>
              {showSources ? (
                <ChevronUp className="w-3 h-3" />
              ) : (
                <ChevronDown className="w-3 h-3" />
              )}
            </button>
          )}
        </div>

        {showSources && hasSources && (
          <div className="mt-2 w-full space-y-2">
            {message.metadata!.sources!.map((source, index) => (
              <div
                key={index}
                className="text-xs p-3 bg-card border border-border rounded-lg"
              >
                <div className="flex items-center justify-between mb-1">
                  <span className="font-medium text-foreground">
                    {source.document_title}
                  </span>
                  <span className="text-muted-foreground">
                    Score: {source.relevance_score.toFixed(2)}
                  </span>
                </div>
                <p className="text-muted-foreground line-clamp-2">
                  {source.content}
                </p>
              </div>
            ))}
          </div>
        )}

        {message.metadata?.tokens && !isStreaming && (
          <div className="mt-1 text-xs text-muted-foreground">
            Tokens: {message.metadata.tokens.total} • Time: {message.metadata.generation_time_ms}ms
          </div>
        )}
      </div>

      {isUser && (
        <div className="w-8 h-8 rounded-full bg-secondary flex items-center justify-center text-secondary-foreground text-sm font-medium flex-shrink-0">
          U
        </div>
      )}
    </div>
  );
}
