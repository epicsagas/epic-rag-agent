import { useState, useEffect } from 'react';
import { useParams, useNavigate } from 'react-router-dom';
import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { apiService } from '../services/api';
import ConversationSidebar from '../components/chat/ConversationSidebar';
import ChatInterface from '../components/chat/ChatInterface';

export default function ChatPage() {
  const { conversationId } = useParams<{ conversationId: string }>();
  const navigate = useNavigate();
  const queryClient = useQueryClient();
  const [currentConversationId, setCurrentConversationId] = useState<string | null>(
    conversationId || null
  );

  const createMutation = useMutation({
    mutationFn: (title: string) =>
      apiService.createConversation({ title }),
    onSuccess: (data) => {
      queryClient.invalidateQueries({ queryKey: ['conversations'] });
      setCurrentConversationId(data.id);
      navigate(`/chat/${data.id}`);
    },
  });

  const { data: messages } = useQuery({
    queryKey: ['messages', currentConversationId],
    queryFn: () =>
      currentConversationId
        ? apiService.getMessages(currentConversationId, { page: 1, limit: 100 })
        : Promise.resolve({ data: [], pagination: { page: 1, limit: 100, total: 0, total_pages: 0 } }),
    enabled: !!currentConversationId,
  });

  useEffect(() => {
    if (conversationId && conversationId !== currentConversationId) {
      setCurrentConversationId(conversationId);
    }
  }, [conversationId]);

  const handleNewConversation = async () => {
    await createMutation.mutateAsync('New Conversation');
  };

  const handleSelectConversation = (id: string) => {
    setCurrentConversationId(id);
    navigate(`/chat/${id}`);
  };

  return (
    <div className="h-screen flex bg-background">
      <ConversationSidebar
        currentConversationId={currentConversationId || undefined}
        onSelectConversation={handleSelectConversation}
        onNewConversation={handleNewConversation}
      />

      <div className="flex-1 flex flex-col">
        {currentConversationId ? (
          <ChatInterface
            conversationId={currentConversationId}
            initialMessages={messages?.data || []}
          />
        ) : (
          <div className="h-full flex items-center justify-center text-muted-foreground">
            <div className="text-center space-y-4">
              <h2 className="text-2xl font-semibold text-foreground">
                Welcome to Epic RAG Agent
              </h2>
              <p className="text-lg">Start a new conversation to begin</p>
              <button
                onClick={handleNewConversation}
                className="px-6 py-3 bg-primary text-primary-foreground rounded-lg hover:bg-primary/90 transition-colors"
              >
                Start New Chat
              </button>
            </div>
          </div>
        )}
      </div>
    </div>
  );
}
