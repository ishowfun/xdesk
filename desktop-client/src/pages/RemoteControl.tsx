import React, { useEffect, useRef, useCallback } from 'react';
import { useParams, useNavigate } from 'react-router-dom';
import { useWebRTC } from '../hooks/useWebRTC';
import { useInputCapture } from '../hooks/useInputCapture';
import { Button } from '../components/Button';

const stateLabel: Record<string, string> = {
  idle: '未连接',
  connecting: '连接中...',
  connected: '已连接',
  disconnected: '已断开',
  failed: '连接失败',
};

const stateColor: Record<string, string> = {
  idle: 'text-gray-400',
  connecting: 'text-yellow-400',
  connected: 'text-green-400',
  disconnected: 'text-gray-400',
  failed: 'text-red-400',
};

export const RemoteControl: React.FC = () => {
  const { deviceId } = useParams<{ deviceId: string }>();
  const navigate = useNavigate();
  const videoRef = useRef<HTMLVideoElement>(null);
  const { state, remoteStream, connect, disconnect, sendInput } = useWebRTC(deviceId!);

  // 输入捕获（连接成功后启用）
  const handleInputEvent = useCallback((event: import('../types/input').InputEvent) => {
    sendInput(event);
  }, [sendInput]);

  useInputCapture({
    videoRef,
    enabled: state === 'connected',
    onInputEvent: handleInputEvent,
  });

  // 挂载时自动发起连接
  useEffect(() => {
    connect().catch(console.error);
    return () => { disconnect(); };
  }, [connect, disconnect]);

  // 将远端流绑定到 video 元素
  useEffect(() => {
    if (videoRef.current && remoteStream) {
      videoRef.current.srcObject = remoteStream;
    }
  }, [remoteStream]);

  const handleDisconnect = () => {
    disconnect();
    navigate('/');
  };

  return (
    <div className="min-h-screen bg-black flex flex-col">
      {/* 工具栏 */}
      <div className="bg-gray-900 border-b border-gray-800 px-4 py-2 flex items-center justify-between">
        <div className="flex items-center gap-3">
          <span className="text-sm text-gray-400">远程控制</span>
          <span className="text-sm font-mono text-blue-300">{deviceId}</span>
          <span className={`text-xs font-medium ${stateColor[state]}`}>
            ● {stateLabel[state]}
          </span>
        </div>
        <div className="flex items-center gap-2">
          {state === 'failed' && (
            <Button variant="secondary" onClick={() => connect()}>
              重试
            </Button>
          )}
          <Button variant="danger" onClick={handleDisconnect}>
            断开连接
          </Button>
        </div>
      </div>

      {/* 视频区域 */}
      <div className="flex-1 relative flex items-center justify-center">
        {remoteStream ? (
          <video
            ref={videoRef}
            autoPlay
            playsInline
            className="max-w-full max-h-full object-contain cursor-none"
            tabIndex={0}
          />
        ) : (
          <div className="text-center text-gray-500">
            {state === 'connecting' ? (
              <>
                <div className="animate-spin text-4xl mb-4">⟳</div>
                <p className="text-gray-400">正在连接 {deviceId}...</p>
              </>
            ) : state === 'failed' ? (
              <>
                <p className="text-5xl mb-3">❌</p>
                <p className="text-red-400">连接失败</p>
                <p className="text-sm text-gray-500 mt-1">请确认目标设备在线</p>
              </>
            ) : (
              <>
                <p className="text-5xl mb-3">🖥️</p>
                <p>等待视频流...</p>
              </>
            )}
          </div>
        )}
      </div>
    </div>
  );
};
