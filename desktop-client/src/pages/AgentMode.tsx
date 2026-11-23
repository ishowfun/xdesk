import React from 'react';
import { useNavigate } from 'react-router-dom';
import { useAgentMode } from '../hooks/useAgentMode';
import { useDeviceStore } from '../stores/deviceStore';
import { Button } from '../components/Button';

const stateLabel: Record<string, string> = {
  idle: '等待连接',
  connecting: '正在建立连接...',
  connected: '屏幕共享中',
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

export const AgentMode: React.FC = () => {
  const navigate = useNavigate();
  const { myDeviceId } = useDeviceStore();
  const { state, controllerDeviceId, disconnect } = useAgentMode();

  return (
    <div className="min-h-screen bg-gray-950 flex items-center justify-center">
      <div className="max-w-md w-full px-6">
        {/* 卡片 */}
        <div className="bg-gray-900 rounded-2xl border border-gray-800 p-8 text-center">
          {/* 状态图标 */}
          <div className="mb-6">
            {state === 'idle' && <span className="text-6xl">🖥️</span>}
            {state === 'connecting' && (
              <div className="text-6xl animate-pulse">⚡</div>
            )}
            {state === 'connected' && <span className="text-6xl">✅</span>}
            {state === 'failed' && <span className="text-6xl">❌</span>}
          </div>

          {/* 本机设备 ID */}
          <div className="mb-4">
            <p className="text-sm text-gray-500 mb-1">本机设备</p>
            <p className="text-xl font-mono text-blue-300">{myDeviceId}</p>
          </div>

          {/* 状态文本 */}
          <div className="mb-6">
            <p className={`text-lg font-medium ${stateColor[state]}`}>
              {stateLabel[state]}
            </p>
            {controllerDeviceId && (
              <p className="text-sm text-gray-400 mt-2">
                来自设备：<span className="font-mono">{controllerDeviceId}</span>
              </p>
            )}
          </div>

          {/* 操作按钮 */}
          <div className="flex flex-col gap-3">
            {state === 'connected' && (
              <Button variant="danger" onClick={disconnect}>
                断开连接
              </Button>
            )}
            {state === 'idle' && (
              <Button variant="secondary" onClick={() => navigate('/')}>
                返回设备列表
              </Button>
            )}
            {state === 'failed' && (
              <>
                <p className="text-sm text-red-400 mb-2">
                  连接失败，可能是屏幕共享权限未授予
                </p>
                <Button variant="secondary" onClick={() => navigate('/')}>
                  返回设备列表
                </Button>
              </>
            )}
          </div>

          {/* 提示 */}
          {state === 'idle' && (
            <div className="mt-6 p-4 bg-gray-800 rounded-lg text-left">
              <p className="text-xs text-gray-400 leading-relaxed">
                💡 <strong className="text-gray-300">提示：</strong>
                保持此页面打开，当有设备连接时会自动弹出屏幕共享选择窗口。
              </p>
            </div>
          )}
        </div>
      </div>
    </div>
  );
};
