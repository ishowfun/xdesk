// WebRTC P2P 连接管理
import type { SignalingClient, IceCandidate } from './signaling';
import type { InputEvent } from '../types/input';

const ICE_SERVERS = [
  { urls: 'stun:localhost:3478' }, // 本地 STUN 服务器
];

export type ConnectionState = 'idle' | 'connecting' | 'connected' | 'disconnected' | 'failed';

export class WebRTCConnection {
  private pc: RTCPeerConnection | null = null;
  private remoteStream: MediaStream | null = null;
  private localStream: MediaStream | null = null;
  private dataChannel: RTCDataChannel | null = null;
  private onStateChange: (state: ConnectionState) => void;
  private onRemoteStream: (stream: MediaStream) => void;

  constructor(
    private readonly signaling: SignalingClient,
    _myDeviceId: string,
    callbacks: {
      onStateChange: (state: ConnectionState) => void;
      onRemoteStream: (stream: MediaStream) => void;
    }
  ) {
    this.onStateChange = callbacks.onStateChange;
    this.onRemoteStream = callbacks.onRemoteStream;
  }

  // 作为控制端：发起连接到目标设备
  async initiateConnection(targetDeviceId: string): Promise<void> {
    this.pc = new RTCPeerConnection({ iceServers: ICE_SERVERS });
    this.onStateChange('connecting');

    // 创建 DataChannel（控制端发送输入事件）
    this.dataChannel = this.pc.createDataChannel('input', { ordered: true });
    this.dataChannel.onopen = () => {
      console.log('DataChannel opened');
    };
    this.dataChannel.onerror = (err) => {
      console.error('DataChannel error:', err);
    };

    // 收集本地 ICE candidates
    const candidates: IceCandidate[] = [];
    this.pc.onicecandidate = (event) => {
      if (event.candidate) {
        const c = event.candidate;
        candidates.push({
          candidate: c.candidate,
          sdp_mid: c.sdpMid,
          sdp_m_line_index: c.sdpMLineIndex,
        });
      }
    };

    // 接收远端视频流
    this.pc.ontrack = (event) => {
      this.remoteStream = event.streams[0];
      this.onRemoteStream(this.remoteStream);
    };

    // 连接状态变化
    this.pc.onconnectionstatechange = () => {
      switch (this.pc?.connectionState) {
        case 'connected':
          this.onStateChange('connected');
          break;
        case 'disconnected':
        case 'closed':
          this.onStateChange('disconnected');
          break;
        case 'failed':
          this.onStateChange('failed');
          break;
      }
    };

    // 创建 Offer
    const offer = await this.pc.createOffer();
    await this.pc.setLocalDescription(offer);

    // 等待 ICE gathering 完成
    await this.waitForIceGathering();

    // 通过信令发送 Offer
    this.signaling.send({
      type: 'offer',
      target_device_id: targetDeviceId,
      sdp: offer.sdp!,
      ice_candidates: candidates,
    });
  }

  // 作为被控端：处理收到的 Offer，发送 Answer
  async handleOffer(
    fromDeviceId: string,
    sdp: string,
    remoteCandidates: IceCandidate[]
  ): Promise<void> {
    this.pc = new RTCPeerConnection({ iceServers: ICE_SERVERS });
    this.onStateChange('connecting');

    // 被控端：监听 DataChannel（接收输入事件）
    this.pc.ondatachannel = (event) => {
      this.dataChannel = event.channel;
      this.dataChannel.onmessage = async (e) => {
        try {
          const inputEvent = JSON.parse(e.data) as InputEvent;
          console.log('Received input event:', inputEvent);

          // 通过 Tauri 调用 rust-core 注入输入
          const { invoke } = await import('@tauri-apps/api/tauri');
          await invoke('inject_input', { event: inputEvent });
        } catch (err) {
          console.error('Failed to inject input:', err);
        }
      };
      this.dataChannel.onerror = (err) => {
        console.error('DataChannel error:', err);
      };
    };

    // 被控端：获取屏幕共享流并添加到 PeerConnection
    try {
      const stream = await navigator.mediaDevices.getDisplayMedia({
        video: true,
        audio: false,
      } as DisplayMediaStreamOptions);

      this.localStream = stream;

      // 添加视频轨道到 PeerConnection
      stream.getTracks().forEach((track) => {
        this.pc!.addTrack(track, stream);
      });
    } catch (err) {
      console.error('Failed to get display media:', err);
      this.onStateChange('failed');
      throw err;
    }

    const localCandidates: IceCandidate[] = [];
    this.pc.onicecandidate = (event) => {
      if (event.candidate) {
        localCandidates.push({
          candidate: event.candidate.candidate,
          sdp_mid: event.candidate.sdpMid,
          sdp_m_line_index: event.candidate.sdpMLineIndex,
        });
      }
    };

    this.pc.onconnectionstatechange = () => {
      switch (this.pc?.connectionState) {
        case 'connected':
          this.onStateChange('connected');
          break;
        case 'disconnected':
        case 'closed':
          this.onStateChange('disconnected');
          this.stopLocalStream();
          break;
        case 'failed':
          this.onStateChange('failed');
          this.stopLocalStream();
          break;
      }
    };

    // 设置远端描述
    await this.pc.setRemoteDescription({ type: 'offer', sdp });

    // 添加远端 ICE candidates
    for (const c of remoteCandidates) {
      await this.pc.addIceCandidate({
        candidate: c.candidate,
        sdpMid: c.sdp_mid ?? undefined,
        sdpMLineIndex: c.sdp_m_line_index ?? undefined,
      });
    }

    // 创建 Answer
    const answer = await this.pc.createAnswer();
    await this.pc.setLocalDescription(answer);
    await this.waitForIceGathering();

    // 发送 Answer
    this.signaling.send({
      type: 'answer',
      target_device_id: fromDeviceId,
      sdp: answer.sdp!,
      ice_candidates: localCandidates,
    });
  }

  // 处理收到的 Answer
  async handleAnswer(sdp: string, remoteCandidates: IceCandidate[]): Promise<void> {
    if (!this.pc) return;
    await this.pc.setRemoteDescription({ type: 'answer', sdp });
    for (const c of remoteCandidates) {
      await this.pc.addIceCandidate({
        candidate: c.candidate,
        sdpMid: c.sdp_mid ?? undefined,
        sdpMLineIndex: c.sdp_m_line_index ?? undefined,
      });
    }
  }

  // 发送输入事件（控制端调用）
  sendInput(event: InputEvent): void {
    if (this.dataChannel && this.dataChannel.readyState === 'open') {
      this.dataChannel.send(JSON.stringify(event));
    } else {
      console.warn('DataChannel not ready, dropping input event');
    }
  }

  close() {
    this.dataChannel?.close();
    this.dataChannel = null;
    this.stopLocalStream();
    this.pc?.close();
    this.pc = null;
    this.remoteStream = null;
    this.onStateChange('disconnected');
  }

  private stopLocalStream() {
    if (this.localStream) {
      this.localStream.getTracks().forEach((track) => track.stop());
      this.localStream = null;
    }
  }

  private waitForIceGathering(): Promise<void> {
    return new Promise((resolve) => {
      if (!this.pc || this.pc.iceGatheringState === 'complete') {
        resolve();
        return;
      }
      const handler = () => {
        if (this.pc?.iceGatheringState === 'complete') {
          this.pc.removeEventListener('icegatheringstatechange', handler);
          resolve();
        }
      };
      this.pc.addEventListener('icegatheringstatechange', handler);
      // 超时保护
      setTimeout(resolve, 5000);
    });
  }
}
