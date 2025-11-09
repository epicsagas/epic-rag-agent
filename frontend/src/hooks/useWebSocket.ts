import { useState, useEffect, useCallback, useRef } from 'react';
import type { ClientMessage, ServerMessage, ConnectionStatus, QueryContext } from '../types/chat';
import { useAuthStore } from '../stores/authStore';

interface UseWebSocketReturn {
  sendMessage: (content: string, context?: QueryContext) => void;
  connectionStatus: ConnectionStatus;
  lastMessage: ServerMessage | null;
  reconnect: () => void;
}

export const useWebSocket = (conversationId: string): UseWebSocketReturn => {
  const [ws, setWs] = useState<WebSocket | null>(null);
  const [connectionStatus, setConnectionStatus] = useState<ConnectionStatus>('connecting');
  const [lastMessage, setLastMessage] = useState<ServerMessage | null>(null);
  const reconnectTimeoutRef = useRef<ReturnType<typeof setTimeout>>();
  const heartbeatIntervalRef = useRef<ReturnType<typeof setInterval>>();
  const { token } = useAuthStore();

  const connect = useCallback(() => {
    if (!token) {
      setConnectionStatus('error');
      return;
    }

    const wsUrl = import.meta.env.VITE_WS_URL || 'ws://localhost:8080';
    const websocket = new WebSocket(`${wsUrl}/ws/chat?token=${token}`);

    websocket.onopen = () => {
      console.log('[WebSocket] Connected');
      setConnectionStatus('connected');
      setWs(websocket);

      // Start heartbeat
      heartbeatIntervalRef.current = setInterval(() => {
        if (websocket.readyState === WebSocket.OPEN) {
          const pingMessage: ClientMessage = { type: 'ping' };
          websocket.send(JSON.stringify(pingMessage));
        }
      }, 30000);
    };

    websocket.onmessage = (event) => {
      try {
        const message: ServerMessage = JSON.parse(event.data);
        console.log('[WebSocket] Received:', message.type);
        setLastMessage(message);
      } catch (error) {
        console.error('[WebSocket] Failed to parse message:', error);
      }
    };

    websocket.onerror = (error) => {
      console.error('[WebSocket] Error:', error);
      setConnectionStatus('error');
    };

    websocket.onclose = (event) => {
      console.log('[WebSocket] Closed:', event.code, event.reason);
      setConnectionStatus('disconnected');
      setWs(null);

      // Clear heartbeat
      if (heartbeatIntervalRef.current) {
        clearInterval(heartbeatIntervalRef.current);
      }

      // Attempt reconnection after 3 seconds
      if (event.code !== 1000) {
        // Not a normal closure
        reconnectTimeoutRef.current = setTimeout(() => {
          console.log('[WebSocket] Reconnecting...');
          setConnectionStatus('connecting');
          connect();
        }, 3000);
      }
    };

    return websocket;
  }, [token]);

  useEffect(() => {
    const websocket = connect();

    return () => {
      if (websocket) {
        websocket.close(1000, 'Component unmounted');
      }
      if (reconnectTimeoutRef.current) {
        clearTimeout(reconnectTimeoutRef.current);
      }
      if (heartbeatIntervalRef.current) {
        clearInterval(heartbeatIntervalRef.current);
      }
    };
  }, [connect]);

  const sendMessage = useCallback(
    (content: string, context?: QueryContext) => {
      if (!ws || ws.readyState !== WebSocket.OPEN) {
        console.error('[WebSocket] Cannot send message: not connected');
        return;
      }

      const message: ClientMessage = {
        type: 'query',
        conversation_id: conversationId,
        message: content,
        context,
      };

      console.log('[WebSocket] Sending message:', message);
      ws.send(JSON.stringify(message));
    },
    [ws, conversationId]
  );

  const reconnect = useCallback(() => {
    if (ws) {
      ws.close();
    }
    setConnectionStatus('connecting');
    connect();
  }, [ws, connect]);

  return {
    sendMessage,
    connectionStatus,
    lastMessage,
    reconnect,
  };
};
