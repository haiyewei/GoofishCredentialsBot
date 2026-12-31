import { useQueryClient } from '@tanstack/react-query';
import { useEffect, useState } from 'react';

/** 订阅后端 /ws 推送并刷新对应 React Query 缓存；返回当前连接状态 */
export function useWebSocketPush() {
  const queryClient = useQueryClient();
  const [connected, setConnected] = useState(false);

  useEffect(() => {
    let closed = false;
    let ws: WebSocket | null = null;
    let retry: number | undefined;

    const connect = () => {
      const proto = window.location.protocol === 'https:' ? 'wss' : 'ws';
      ws = new WebSocket(`${proto}://${window.location.host}/ws`);
      ws.onopen = () => {
        if (!closed) setConnected(true);
      };
      ws.onmessage = (ev) => {
        try {
          const data = JSON.parse(ev.data) as { event: string };
          switch (data.event) {
            case 'account.status':
              queryClient.invalidateQueries({ queryKey: ['accounts'] });
              queryClient.invalidateQueries({ queryKey: ['dashboard'] });
              break;
            case 'conversation.message':
              queryClient.invalidateQueries({ queryKey: ['conversations'] });
              queryClient.invalidateQueries({ queryKey: ['messages'] });
              break;
            case 'order.updated':
              queryClient.invalidateQueries({ queryKey: ['orders'] });
              queryClient.invalidateQueries({ queryKey: ['dashboard'] });
              break;
            case 'workflow.execution':
              queryClient.invalidateQueries({ queryKey: ['workflows'] });
              queryClient.invalidateQueries({ queryKey: ['executions'] });
              break;
            case 'delivery.completed':
              queryClient.invalidateQueries({ queryKey: ['delivery-logs'] });
              queryClient.invalidateQueries({ queryKey: ['autosell'] });
              break;
            default:
              break;
          }
        } catch {
          // ignore malformed message
        }
      };
      ws.onclose = () => {
        setConnected(false);
        if (!closed) retry = window.setTimeout(connect, 3000);
      };
      ws.onerror = () => {
        setConnected(false);
      };
    };

    connect();
    return () => {
      closed = true;
      if (retry) window.clearTimeout(retry);
      ws?.close();
    };
  }, [queryClient]);

  return connected;
}
