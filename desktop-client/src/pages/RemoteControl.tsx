import React from 'react';
import { useParams, useNavigate } from 'react-router-dom';
import { Button } from '../components/Button';

export const RemoteControl: React.FC = () => {
  const { deviceId } = useParams<{ deviceId: string }>();
  const navigate = useNavigate();

  return (
    <div className="min-h-screen bg-gray-950 flex flex-col">
      {/* 工具栏 */}
      <div className="bg-gray-900 border-b border-gray-800 px-4 py-2 flex items-center justify-between">
        <div className="flex items-center gap-3">
          <span className="text-sm text-gray-400">远程控制</span>
          <span className="text-sm font-mono text-blue-300">{deviceId}</span>
        </div>
        <Button variant="danger" onClick={() => navigate('/')}>
          断开连接
        </Button>
      </div>

      {/* 视频区域（占位） */}
      <div className="flex-1 flex items-center justify-center">
        <div className="text-center text-gray-500">
          <p className="text-5xl mb-4">🖥️</p>
          <p className="text-lg font-medium text-gray-400">正在连接 {deviceId}...</p>
          <p className="text-sm mt-2">WebRTC 连接建立中</p>
          <p className="text-xs mt-4 text-gray-600">WebRTC P2P 功能待 Task 5 实现</p>
        </div>
      </div>
    </div>
  );
};
