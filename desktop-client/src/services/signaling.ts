// WebSocket 信令客户端
// 对应服务器的 signaling/message.rs 消息协议

export type ClientMessage =
  | { type: 'register'; device_id: string; token: string; device_info: DeviceInfo }
  | { type: 'heartbeat'; device_id: string }
  | { type: 'offer'; target_device_id: string; sdp: string; ice_candidates: IceCandidate[] }
  | { type: 'answer'; target_device_id: string; sdp: string; ice_candidates: IceCandidate[] }
  | { type: 'ice_candidate'; target_device_id: string; candidate: IceCandidate }
  | { type: 'disconnect'; target_device_id: string };

export type ServerMessage =
  | { type: 'registered'; device_id: string }
  | { type: 'connection_request'; from_device_id: string; device_info: DeviceInfo }
  | { type: 'offer'; from_device_id: string; sdp: string; ice_candidates: IceCandidate[] }
  | { type: 'answer'; from_device_id: string; sdp: string; ice_candidates: IceCandidate[] }
  | { type: 'ice_candidate'; from_device_id: string; candidate: IceCandidate }
  | { type: 'peer_disconnected'; device_id: string }
  | { type: 'error'; code: number; message: string };

export interface DeviceInfo {
  platform: string;
  local_ip: string;
  nat_type: string;
}

export interface IceCandidate {
  candidate: string;
  sdp_mid: string | null;
  sdp_m_line_index: number | null;
}

type MessageHandler = (msg: ServerMessage) => void;

export class SignalingClient {
  private ws: WebSocket | null = null;
  private handlers: MessageHandler[] = [];
  private heartbeatTimer: ReturnType<typeof setInterval> | null = null;
  private deviceId: string | null = null;

  constructor(private readonly serverUrl: string) {}

  connect(deviceId: string, token: string): Promise<void> {
    this.deviceId = deviceId;

    return new Promise((resolve, reject) => {
      const wsUrl = this.serverUrl.replace(/^http/, 'ws') + '/ws/signaling';
      this.ws = new WebSocket(wsUrl);

      this.ws.onopen = () => {
        // 注册设备
        this.send({
          type: 'register',
          device_id: deviceId,
          token,
          device_info: {
            platform: navigator.platform,
            local_ip: '0.0.0.0',
            nat_type: 'unknown',
          },
        });
      };

      this.ws.onmessage = (event) => {
        try {
          const msg: ServerMessage = JSON.parse(event.data);
          if (msg.type === 'registered') {
            // 注册成功，启动心跳
            this.startHeartbeat();
            resolve();
          }
          this.handlers.forEach((h) => h(msg));
        } catch (e) {
          console.error('Invalid signaling message:', e);
        }
      };

      this.ws.onerror = () => reject(new Error('WebSocket connection failed'));
      this.ws.onclose = () => {
        this.stopHeartbeat();
      };
    });
  }

  send(msg: ClientMessage) {
    if (this.ws?.readyState === WebSocket.OPEN) {
      this.ws.send(JSON.stringify(msg));
    }
  }

  onMessage(handler: MessageHandler) {
    this.handlers.push(handler);
    return () => {
      this.handlers = this.handlers.filter((h) => h !== handler);
    };
  }

  disconnect() {
    this.stopHeartbeat();
    this.ws?.close();
    this.ws = null;
  }

  private startHeartbeat() {
    if (!this.deviceId) return;
    const id = this.deviceId;
    this.heartbeatTimer = setInterval(() => {
      this.send({ type: 'heartbeat', device_id: id });
    }, 30000);
  }

  private stopHeartbeat() {
    if (this.heartbeatTimer) {
      clearInterval(this.heartbeatTimer);
      this.heartbeatTimer = null;
    }
  }
}
