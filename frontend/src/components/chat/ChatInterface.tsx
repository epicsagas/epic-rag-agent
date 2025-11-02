import { useState, useEffect } from 'react';
import { useWebSocket } from '../../hooks/useWebSocket';
import type { Message } from '../../types/api';
import MessageList from './MessageList';
import MessageInput from './MessageInput';
import ConnectionIndicator from './ConnectionIndicator';

interface ChatInterfaceProps {
  conversationId: string;
  initialMessages: Message[];
}

export default function ChatInterface({ conversationId, initialMessages }: ChatInterfaceProps) {
  const [messages, setMessages] = useState<Message[]>(initialMessages);
  const [streamingMessage, setStreamingMessage] = useState('');
  const [currentMessageId, setCurrentMessageId] = useState<string | null>(null);
  const { sendMessage, connectionStatus, lastMessage } = useWebSocket(conversationId);

  useEffect(() => {
    if (!lastMessage) return;

    switch (lastMessage.type) {
      case 'response_start':
        setCurrentMessageId(lastMessage.message_id);
        setStreamingMessage('');
        break;

      case 'content_delta':
        setStreamingMessage((prev) => prev + lastMessage.delta);
        break;

      case 'response_end':
        if (currentMessageId) {
          setMessages((prev) => [
            ...prev,
            {
              id: lastMessage.message_id,
              conversation_id: conversationId,
              role: 'assistant',
              content: streamingMessage,
              created_at: new Date().toISOString(),
              metadata: lastMessage.metadata,
            },
          ]);
          setStreamingMessage('');
          setCurrentMessageId(null);
        }
        break;

      case 'error':
        console.error('WebSocket error:', lastMessage.message, lastMessage.error_code);
        setStreamingMessage('');
        setCurrentMessageId(null);
        break;
    }
  }, [lastMessage, conversationId, currentMessageId, streamingMessage]);

  const handleSend = (content: string) => {
    const userMessage: Message = {
      id: crypto.randomUUID(),
      conversation_id: conversationId,
      role: 'user',
      content,
      created_at: new Date().toISOString(),
    };

    setMessages((prev) => [...prev, userMessage]);
    sendMessage(content);
  };

  return (
    <div className="flex flex-col h-full bg-background">
      <div className="border-b px-6 py-4 flex items-center justify-between bg-card">
        <h2 className="text-xl font-semibold text-foreground">Chat</h2>
        <ConnectionIndicator status={connectionStatus} />
      </div>

      <div className="flex-1 overflow-hidden">
        <MessageList
          messages={messages}
          streamingMessage={streamingMessage}
          isStreaming={!!currentMessageId}
        />
      </div>

      <div className="border-t p-4 bg-card">
        <MessageInput
          onSend={handleSend}
          disabled={connectionStatus !== 'connected' || !!currentMessageId}
        />
      </div>
    </div>
  );
}
