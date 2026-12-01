import React, { useState, useEffect } from 'react';
import { useNavigate } from 'react-router-dom';

interface SettingsData {
  serverUrl: string;
  autoConnect: boolean;
  enableShortcuts: boolean;
  qualityPreset: 'low' | 'medium' | 'high';
}

export const Settings: React.FC = () => {
  const navigate = useNavigate();
  const [settings, setSettings] = useState<SettingsData>({
    serverUrl: 'http://8.154.33.65:25599',
    autoConnect: false,
    enableShortcuts: true,
    qualityPreset: 'medium',
  });

  const [saved, setSaved] = useState(false);

  useEffect(() => {
    // 从 localStorage 加载设置
    const savedSettings = localStorage.getItem('xdesk_settings');
    if (savedSettings) {
      setSettings(JSON.parse(savedSettings));
    } else {
      // 首次加载，确保 xdesk_server_url 有默认值
      localStorage.setItem('xdesk_server_url', 'http://8.154.33.65:25599');
    }
  }, []);

  const handleSave = () => {
    // 保存到 localStorage
    localStorage.setItem('xdesk_settings', JSON.stringify(settings));
    // 同时更新 API client 的 server URL
    localStorage.setItem('xdesk_server_url', settings.serverUrl);
    setSaved(true);
    setTimeout(() => setSaved(false), 2000);
  };

  const handleReset = () => {
    const defaultSettings: SettingsData = {
      serverUrl: 'http://8.154.33.65:25599',
      autoConnect: false,
      enableShortcuts: true,
      qualityPreset: 'medium',
    };
    setSettings(defaultSettings);
  };

  return (
    <div className="min-h-screen bg-gray-50 p-8">
      <div className="max-w-4xl mx-auto">
        {/* Header */}
        <div className="mb-8 flex items-center justify-between">
          <h1 className="text-3xl font-bold text-gray-900">设置</h1>
          <button
            onClick={() => navigate('/')}
            className="px-4 py-2 text-sm text-gray-600 hover:text-gray-900"
          >
            返回
          </button>
        </div>

        <div className="space-y-6">
          {/* 服务器配置 */}
          <div className="bg-white rounded-lg shadow p-6">
            <h2 className="text-xl font-semibold mb-4">服务器配置</h2>
            <div className="space-y-4">
              <div>
                <label className="block text-sm font-medium text-gray-700 mb-2">
                  服务器地址
                </label>
                <input
                  type="text"
                  value={settings.serverUrl}
                  onChange={(e) =>
                    setSettings({ ...settings, serverUrl: e.target.value })
                  }
                  className="w-full px-4 py-2 border border-gray-300 rounded-lg focus:ring-2 focus:ring-blue-500 focus:border-transparent"
                  placeholder="http://localhost:8080"
                />
                <p className="mt-1 text-sm text-gray-500">
                  XDesk 服务器的 HTTP 地址（用于 API 和 WebSocket 信令）
                </p>
              </div>
              <div className="flex items-center">
                <input
                  type="checkbox"
                  id="autoConnect"
                  checked={settings.autoConnect}
                  onChange={(e) =>
                    setSettings({ ...settings, autoConnect: e.target.checked })
                  }
                  className="h-4 w-4 text-blue-600 focus:ring-blue-500 border-gray-300 rounded"
                />
                <label htmlFor="autoConnect" className="ml-2 text-sm text-gray-700">
                  启动时自动连接服务器
                </label>
              </div>
            </div>
          </div>

          {/* 连接设置 */}
          <div className="bg-white rounded-lg shadow p-6">
            <h2 className="text-xl font-semibold mb-4">连接设置</h2>
            <div className="space-y-4">
              <div>
                <label className="block text-sm font-medium text-gray-700 mb-2">
                  画质预设
                </label>
                <select
                  value={settings.qualityPreset}
                  onChange={(e) =>
                    setSettings({
                      ...settings,
                      qualityPreset: e.target.value as 'low' | 'medium' | 'high',
                    })
                  }
                  className="w-full px-4 py-2 border border-gray-300 rounded-lg focus:ring-2 focus:ring-blue-500 focus:border-transparent"
                >
                  <option value="low">流畅（低画质）</option>
                  <option value="medium">平衡（中画质）</option>
                  <option value="high">清晰（高画质）</option>
                </select>
                <p className="mt-1 text-sm text-gray-500">
                  控制远程桌面的视频质量和带宽占用
                </p>
              </div>
            </div>
          </div>

          {/* 快捷键设置 */}
          <div className="bg-white rounded-lg shadow p-6">
            <h2 className="text-xl font-semibold mb-4">快捷键</h2>
            <div className="space-y-4">
              <div className="flex items-center">
                <input
                  type="checkbox"
                  id="enableShortcuts"
                  checked={settings.enableShortcuts}
                  onChange={(e) =>
                    setSettings({ ...settings, enableShortcuts: e.target.checked })
                  }
                  className="h-4 w-4 text-blue-600 focus:ring-blue-500 border-gray-300 rounded"
                />
                <label htmlFor="enableShortcuts" className="ml-2 text-sm text-gray-700">
                  启用全局快捷键
                </label>
              </div>
              <div className="mt-4 space-y-2 text-sm text-gray-600">
                <div className="flex justify-between py-2 border-b">
                  <span>显示/隐藏主窗口</span>
                  <span className="font-mono bg-gray-100 px-2 py-1 rounded">
                    Ctrl+Alt+X
                  </span>
                </div>
                <div className="flex justify-between py-2 border-b">
                  <span>开启被控端模式</span>
                  <span className="font-mono bg-gray-100 px-2 py-1 rounded">
                    Ctrl+Alt+A
                  </span>
                </div>
                <div className="flex justify-between py-2">
                  <span>断开当前连接</span>
                  <span className="font-mono bg-gray-100 px-2 py-1 rounded">
                    Ctrl+Alt+D
                  </span>
                </div>
                <p className="text-xs text-gray-500 mt-2">
                  注意：快捷键功能需要应用在后台运行
                </p>
              </div>
            </div>
          </div>

          {/* 关于 */}
          <div className="bg-white rounded-lg shadow p-6">
            <h2 className="text-xl font-semibold mb-4">关于 XDesk</h2>
            <div className="space-y-3 text-sm text-gray-600">
              <div className="flex justify-between py-2 border-b">
                <span>版本</span>
                <span className="font-medium">0.1.0 (MVP)</span>
              </div>
              <div className="flex justify-between py-2 border-b">
                <span>技术栈</span>
                <span className="font-medium">Tauri + React + Rust + WebRTC</span>
              </div>
              <div className="flex justify-between py-2 border-b">
                <span>许可证</span>
                <span className="font-medium">MIT License</span>
              </div>
              <div className="py-2">
                <p className="text-gray-500">
                  XDesk 是一个自托管的远程桌面解决方案，支持 Windows、macOS 和 Android
                  平台。使用 WebRTC P2P 技术实现低延迟、高画质的远程控制体验。
                </p>
              </div>
              <div className="pt-2">
                <a
                  href="https://github.com/xdesk/xdesk"
                  target="_blank"
                  rel="noopener noreferrer"
                  className="text-blue-600 hover:text-blue-700 hover:underline"
                >
                  GitHub 仓库 →
                </a>
              </div>
            </div>
          </div>

          {/* 操作按钮 */}
          <div className="flex gap-4">
            <button
              onClick={handleSave}
              className="flex-1 bg-blue-600 text-white px-6 py-3 rounded-lg hover:bg-blue-700 transition-colors font-medium"
            >
              {saved ? '✓ 已保存' : '保存设置'}
            </button>
            <button
              onClick={handleReset}
              className="px-6 py-3 border border-gray-300 text-gray-700 rounded-lg hover:bg-gray-50 transition-colors font-medium"
            >
              恢复默认
            </button>
          </div>
        </div>
      </div>
    </div>
  );
};
