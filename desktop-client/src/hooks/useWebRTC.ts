import { useState, useEffect, useRef, useCallback } from 'react';
import { WebRTCConnection, ConnectionState } from '../services/webrtc';
import { ServerMessage } from '../services/signaling';
import { useSignaling, getSignalingClient } from './useSignaling';

export function useWebRTC(targetDeviceId: string) {
  const [state, setState] = useState<ConnectionState>('idle');
  const [remoteStream, setRemoteStream] = useState<MediaStream | null>(null);
  const connectionRef = useRef<WebRTCConnection | null>(null);

  const handleMessage = useCallback(
    (msg: ServerMessage) => {
      const conn = connectionRef.current;
      if (!conn) return;

      if (msg.type === 'answer') {
        conn.handleAnswer(msg.sdp, msg.ice_candidates);
      } else if (msg.type === 'peer_disconnected') {
        setState('disconnected');
        conn.close();
      }
    },
    []
  );

  useSignaling(handleMessage);

  const connect = useCallback(async () => {
    const client = getSignalingClient();
    const conn = new WebRTCConnection(client, targetDeviceId, {
      onStateChange: setState,
      onRemoteStream: setRemoteStream,
    });
    connectionRef.current = conn;
    await conn.initiateConnection(targetDeviceId);
  }, [targetDeviceId]);

  const disconnect = useCallback(() => {
    connectionRef.current?.close();
    connectionRef.current = null;
    setState('idle');
    setRemoteStream(null);
    getSignalingClient().send({ type: 'disconnect', target_device_id: targetDeviceId });
  }, [targetDeviceId]);

  const sendInput = useCallback((event: import('../types/input').InputEvent) => {
    connectionRef.current?.sendInput(event);
  }, []);

  useEffect(() => {
    return () => {
      connectionRef.current?.close();
      connectionRef.current = null;
    };
  }, []);

  return { state, remoteStream, connect, disconnect, sendInput };
}
