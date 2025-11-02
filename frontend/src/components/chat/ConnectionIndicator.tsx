import type { ConnectionStatus } from '../../types/chat';

interface ConnectionIndicatorProps {
  status: ConnectionStatus;
}

export default function ConnectionIndicator({ status }: ConnectionIndicatorProps) {
  const statusConfig = {
    connecting: {
      color: 'bg-yellow-500',
      text: 'Connecting...',
    },
    connected: {
      color: 'bg-green-500',
      text: 'Connected',
    },
    disconnected: {
      color: 'bg-gray-500',
      text: 'Disconnected',
    },
    error: {
      color: 'bg-red-500',
      text: 'Connection Error',
    },
  };

  const config = statusConfig[status];

  return (
    <div className="flex items-center gap-2">
      <div className={`w-2 h-2 rounded-full ${config.color} animate-pulse`} />
      <span className="text-sm text-muted-foreground">{config.text}</span>
    </div>
  );
}
