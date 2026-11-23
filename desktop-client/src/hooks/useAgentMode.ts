import { useState, useEffect, useRef, useCallback } from 'react';
import { WebRTCConnection, ConnectionState } from '../services/webrtc';
import { ServerMessage } from '../services/signaling';
import { useSignaling, getSignalingClient } from './useSignaling';
import { useDeviceStore } from '../stores/deviceStore';

export function useAgentMode() {
  const [state, setState] = useState<ConnectionState>('idle');
  const [controllerDeviceId, setControllerDeviceId] = useState<string | null>(null);
  const connectionRef = useRef<WebRTCConnection | null>(null);
  const { myDeviceId } = useDeviceStore();

  const handleMessage = useCallback(
    (msg: ServerMessage) => {
      // 被控端接收 Offer 消息
      if (msg.type === 'offer') {
        const client = getSignalingClient();
        const conn = new WebRTCConnection(client, myDeviceId!, {
          onStateChange: setState,
          onRemoteStream: () => {}, // 被控端不需要接收视频流
        });
        connectionRef.current = conn;
        setControllerDeviceId(msg.from_device_id);

        // 处理 Offer 并发送 Answer
        conn.handleOffer(msg.from_device_id, msg.sdp, msg.ice_candidates).catch((err) => {
          console.error('Failed to handle offer:', err);
          setState('failed');
        });
      } else if (msg.type === 'peer_disconnected') {
        connectionRef.current?.close();
        connectionRef.current = null;
        setControllerDeviceId(null);
        setState('idle');
      }
    },
    [myDeviceId]
  );

  useSignaling(handleMessage);

  const disconnect = useCallback(() => {
    if (connectionRef.current && controllerDeviceId) {
      getSignalingClient().send({
        type: 'disconnect',
        target_device_id: controllerDeviceId,
      });
      connectionRef.current.close();
      connectionRef.current = null;
      setControllerDeviceId(null);
      setState('idle');
    }
  }, [controllerDeviceId]);

  useEffect(() => {
    return () => {
      connectionRef.current?.close();
      connectionRef.current = null;
    };
  }, []);

  return { state, controllerDeviceId, disconnect };
}
