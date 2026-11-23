import { useState, useEffect, useRef, useCallback } from 'react';
import { WebRTCConnection, ConnectionState } from '../services/webrtc';
import { ServerMessage } from '../services/signaling';
import { useSignaling, getSignalingClient } from './useSignaling';
import { useDeviceStore } from '../stores/deviceStore';
import { invoke } from '@tauri-apps/api/tauri';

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
          onStateChange: (newState) => {
            setState(newState);
            // 连接成功后初始化输入注入器
            if (newState === 'connected') {
              invoke('init_injector').catch((err) => {
                console.error('Failed to init injector:', err);
              });
            }
          },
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
        // 销毁输入注入器
        invoke('destroy_injector').catch((err) => {
          console.error('Failed to destroy injector:', err);
        });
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
      // 销毁输入注入器
      invoke('destroy_injector').catch((err) => {
        console.error('Failed to destroy injector:', err);
      });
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
      invoke('destroy_injector').catch(() => {});
      connectionRef.current?.close();
      connectionRef.current = null;
    };
  }, []);

  return { state, controllerDeviceId, disconnect };
}
