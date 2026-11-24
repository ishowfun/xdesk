import React, { useEffect, useState } from 'react';
import { useNavigate } from 'react-router-dom';
import { useAuthStore } from '../stores/authStore';
import { useDeviceStore } from '../stores/deviceStore';
import { Button } from '../components/Button';
import type { Device } from '../types';

const platformIcon = (platform: Device['platform']) => {
  switch (platform) {
    case 'windows': return '🪟';
    case 'macos': return '🍎';
    case 'android': return '🤖';
    default: return '💻';
  }
};

const DeviceCard: React.FC<{ device: Device; onConnect: (d: Device) => void }> = ({
  device,
  onConnect,
}) => (
  <div className="bg-gray-800 rounded-xl p-4 border border-gray-700 flex items-center justify-between hover:border-gray-600 transition-colors">
    <div className="flex items-center gap-3">
      <span className="text-2xl">{platformIcon(device.platform)}</span>
      <div>
        <p className="font-medium text-white">{device.device_name}</p>
        <p className="text-sm text-gray-400 font-mono">{device.device_id}</p>
      </div>
    </div>
    <Button variant="primary" onClick={() => onConnect(device)}>
      连接
    </Button>
  </div>
);

export const DeviceList: React.FC = () => {
  const navigate = useNavigate();
  const { logout } = useAuthStore();
  const { devices, myDeviceId, fetchDevices, registerMyDevice } = useDeviceStore();

  const [loading, setLoading] = useState(false);
  const [setupName, setSetupName] = useState('');
  const [showSetup, setShowSetup] = useState(false);

  useEffect(() => {
    fetchDevices().catch(console.error);
  }, [fetchDevices]);

  const handleConnect = (device: Device) => {
    navigate(`/remote/${device.device_id}`);
  };

  const handleRegisterDevice = async () => {
    if (!setupName.trim()) return;
    setLoading(true);
    try {
      await registerMyDevice(setupName.trim());
      setShowSetup(false);
      await fetchDevices();
    } catch {
      alert('设备注册失败，请重试');
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="min-h-screen bg-gray-950">
      {/* 顶栏 */}
      <header className="bg-gray-900 border-b border-gray-800 px-6 py-4 flex items-center justify-between">
        <div className="flex items-center gap-3">
          <span className="text-xl font-bold text-white">XDesk</span>
          {myDeviceId && (
            <span className="text-xs bg-blue-900/50 text-blue-300 px-2 py-1 rounded font-mono">
              本机: {myDeviceId}
            </span>
          )}
        </div>
        <div className="flex items-center gap-3">
          {!myDeviceId && (
            <Button variant="secondary" onClick={() => setShowSetup(true)}>
              注册本机
            </Button>
          )}
          {myDeviceId && (
            <Button variant="primary" onClick={() => navigate('/agent')}>
              被控端模式
            </Button>
          )}
          <Button variant="secondary" onClick={() => navigate('/settings')}>
            ⚙️ 设置
          </Button>
          <Button variant="secondary" onClick={() => { logout(); navigate('/login'); }}>
            退出
          </Button>
        </div>
      </header>

      <main className="max-w-2xl mx-auto px-6 py-8">
        <h2 className="text-lg font-semibold text-white mb-4">我的设备</h2>

        {/* 注册本机弹窗 */}
        {showSetup && (
          <div className="bg-gray-900 border border-gray-700 rounded-xl p-5 mb-6">
            <h3 className="font-medium text-white mb-3">注册本机设备</h3>
            <div className="flex gap-3">
              <input
                className="flex-1 bg-gray-800 border border-gray-600 rounded-lg px-3 py-2 text-white placeholder-gray-500 focus:outline-none focus:ring-2 focus:ring-blue-500"
                placeholder="设备名称（如：办公室 PC）"
                value={setupName}
                onChange={(e) => setSetupName(e.target.value)}
                onKeyDown={(e) => e.key === 'Enter' && handleRegisterDevice()}
              />
              <Button loading={loading} onClick={handleRegisterDevice}>确认</Button>
              <Button variant="secondary" onClick={() => setShowSetup(false)}>取消</Button>
            </div>
          </div>
        )}

        {/* 设备列表 */}
        {devices.length === 0 ? (
          <div className="text-center py-16 text-gray-500">
            <p className="text-4xl mb-3">📱</p>
            <p>暂无设备，请先注册本机</p>
          </div>
        ) : (
          <div className="flex flex-col gap-3">
            {devices.map((device) => (
              <DeviceCard key={device.id} device={device} onConnect={handleConnect} />
            ))}
          </div>
        )}
      </main>
    </div>
  );
};
