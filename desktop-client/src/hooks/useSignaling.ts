import { useEffect, useRef, useCallback } from 'react';
import { SignalingClient, ServerMessage } from '../services/signaling';
import { useAuthStore } from '../stores/authStore';
import { useDeviceStore } from '../stores/deviceStore';

// 开发时 Vite proxy 转发，生产时读 localStorage
const getServerUrl = () => {
  if (import.meta.env.DEV) {
    return 'http://localhost:1420';  // Vite proxy 会转发 /ws 路径
  }
  return localStorage.getItem('xdesk_server_url') || 'http://8.154.33.65:25599';
};

// 单例信令客户端
let signalingInstance: SignalingClient | null = null;

export function getSignalingClient(): SignalingClient {
  if (!signalingInstance) {
    signalingInstance = new SignalingClient(getServerUrl());
  }
  return signalingInstance;
}

export function useSignaling(onMessage?: (msg: ServerMessage) => void) {
  const { token } = useAuthStore();
  const { myDeviceId } = useDeviceStore();
  const cleanupRef = useRef<(() => void) | null>(null);

  useEffect(() => {
    if (!token || !myDeviceId) return;

    const client = getSignalingClient();

    client.connect(myDeviceId, token).catch((err) => {
      console.error('Signaling connection failed:', err);
    });

    return () => {
      // 不在此处断开，保持全局连接
    };
  }, [token, myDeviceId]);

  useEffect(() => {
    if (!onMessage) return;
    const client = getSignalingClient();
    const cleanup = client.onMessage(onMessage);
    cleanupRef.current = cleanup;
    return () => cleanup();
  }, [onMessage]);

  const sendMessage = useCallback((msg: Parameters<SignalingClient['send']>[0]) => {
    getSignalingClient().send(msg);
  }, []);

  return { sendMessage };
}
