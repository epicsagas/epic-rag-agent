import { useEffect, useRef } from 'react';
import type { Message } from '../../types/api';
import MessageItem from './MessageItem';

interface MessageListProps {
  messages: Message[];
  streamingMessage?: string;
  isStreaming?: boolean;
}

export default function MessageList({ messages, streamingMessage = '', isStreaming = false }: MessageListProps) {
  const messagesEndRef = useRef<HTMLDivElement>(null);

  const scrollToBottom = () => {
    messagesEndRef.current?.scrollIntoView({ behavior: 'smooth' });
  };

  useEffect(() => {
    scrollToBottom();
  }, [messages, streamingMessage]);

  return (
    <div className="h-full overflow-y-auto px-6 py-4 space-y-6">
      {messages.length === 0 && !isStreaming && (
        <div className="h-full flex items-center justify-center text-muted-foreground">
          <div className="text-center space-y-2">
            <p className="text-lg font-medium">No messages yet</p>
            <p className="text-sm">Start a conversation by typing a message below</p>
          </div>
        </div>
      )}

      {messages.map((message) => (
        <MessageItem key={message.id} message={message} />
      ))}

      {isStreaming && streamingMessage && (
        <MessageItem
          message={{
            id: 'streaming',
            conversation_id: '',
            role: 'assistant',
            content: streamingMessage,
            created_at: new Date().toISOString(),
          }}
          isStreaming
        />
      )}

      <div ref={messagesEndRef} />
    </div>
  );
}
