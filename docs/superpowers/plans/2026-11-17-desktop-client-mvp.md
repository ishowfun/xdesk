# XDesk 桌面客户端 MVP 实现计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 构建基于 Tauri 的桌面客户端，实现用户登录、设备管理、远程控制和被控功能

**Architecture:** Tauri (Rust 后端) + React (前端)，调用 Rust 核心库进行屏幕捕获和编解码

**Tech Stack:**
- Tauri 1.5+
- React 18
- TypeScript 5
- Tailwind CSS 3
- Zustand (状态管理)
- WebRTC API (浏览器原生)

**Spec:** docs/superpowers/specs/2026-11-17-xdesk-design.md

## Global Constraints

- Node.js 版本: 20+
- Tauri 版本: 1.5+
- React 版本: 18
- 最小窗口尺寸: 800x600
- 支持暗色模式
- 所有敏感数据（token, device password）存储在 Tauri Store
- WebRTC 连接超时: 30 秒
- 心跳间隔: 30 秒
- 自动重连延迟: 5 秒

---

### Task 1: Tauri 项目脚手架

**Files:**
- Create: `desktop-client/package.json`
- Create: `desktop-client/src-tauri/Cargo.toml`
- Create: `desktop-client/src-tauri/tauri.conf.json`
- Create: `desktop-client/vite.config.ts`
- Create: `desktop-client/tailwind.config.js`

**Interfaces:**
- Produces: 可运行的 Tauri + React 空白项目

- [ ] **Step 1: 初始化 Tauri 项目**

```bash
cd /e/workspace/XDesk
npm create tauri-app@latest desktop-client
# 选择: React + TypeScript
cd desktop-client
```

- [ ] **Step 2: 安装依赖**

```bash
npm install zustand axios @tanstack/react-query
npm install -D tailwindcss postcss autoprefixer
npx tailwindcss init -p
```

修改 `package.json`:

```json
{
  "name": "xdesk-desktop",
  "private": true,
  "version": "0.1.0",
  "type": "module",
  "scripts": {
    "dev": "vite",
    "build": "tsc && vite build",
    "preview": "vite preview",
    "tauri": "tauri"
  },
  "dependencies": {
    "@tauri-apps/api": "^1.5.0",
    "react": "^18.2.0",
    "react-dom": "^18.2.0",
    "react-router-dom": "^6.20.0",
    "zustand": "^4.4.0",
    "axios": "^1.6.0",
    "@tanstack/react-query": "^5.12.0"
  },
  "devDependencies": {
    "@types/react": "^18.2.0",
    "@types/react-dom": "^18.2.0",
    "@vitejs/plugin-react": "^4.2.0",
    "autoprefixer": "^10.4.0",
    "postcss": "^8.4.0",
    "tailwindcss": "^3.3.0",
    "typescript": "^5.0.0",
    "vite": "^5.0.0"
  }
}
```

- [ ] **Step 3: 配置 Tailwind CSS**

`tailwind.config.js`:

```js
/** @type {import('tailwindcss').Config} */
export default {
  content: [
    "./index.html",
    "./src/**/*.{js,ts,jsx,tsx}",
  ],
  theme: {
    extend: {},
  },
  plugins: [],
  darkMode: 'class',
}
```

- [ ] **Step 4: 配置 Tauri**

修改 `src-tauri/tauri.conf.json`:

```json
{
  "build": {
    "beforeDevCommand": "npm run dev",
    "beforeBuildCommand": "npm run build",
    "devPath": "http://localhost:1420",
    "distDir": "../dist"
  },
  "package": {
    "productName": "XDesk",
    "version": "0.1.0"
  },
  "tauri": {
    "allowlist": {
      "all": false,
      "window": {
        "all": false,
        "center": true,
        "close": true,
        "create": false,
        "hide": true,
        "maximize": true,
        "minimize": true,
        "setDecorations": true,
        "setTitle": true,
        "show": true,
        "unmaximize": true,
        "unminimize": true
      },
      "fs": {
        "scope": ["$APPDATA/*"]
      }
    },
    "bundle": {
      "identifier": "com.xdesk.app",
      "icon": [
        "icons/icon.png"
      ],
      "targets": "all"
    },
    "windows": [{
      "fullscreen": false,
      "height": 600,
      "resizable": true,
      "title": "XDesk",
      "width": 1000,
      "minWidth": 800,
      "minHeight": 600
    }]
  }
}
```

- [ ] **Step 5: 添加 Rust 核心库依赖**

修改 `src-tauri/Cargo.toml`:

```toml
[dependencies]
tauri = { version = "1.5", features = [] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
tokio = { version = "1.35", features = ["full"] }
xdesk-core = { path = "../../rust-core" }
```

- [ ] **Step 6: 测试运行**

```bash
npm run tauri dev
```

预期：打开一个空白的 Tauri 窗口

- [ ] **Step 7: 提交**

```bash
git add desktop-client/
git commit -m "feat(desktop): initialize Tauri + React project

- Set up Tauri 1.5 with React 18 and TypeScript
- Configure Tailwind CSS for styling
- Add Rust core library dependency
- Set minimum window size and basic allowlist

Co-Authored-By: Claude Fable 5.1 <noreply@anthropic.com>"
```

---

### Task 2: 状态管理与 API 封装

**Files:**
- Create: `desktop-client/src/stores/authStore.ts`
- Create: `desktop-client/src/stores/deviceStore.ts`
- Create: `desktop-client/src/api/client.ts`
- Create: `desktop-client/src/types/index.ts`

**Interfaces:**
- Produces:
  - `useAuthStore`: 认证状态管理
  - `useDeviceStore`: 设备状态管理
  - `apiClient`: Axios 实例
  - 所有 TypeScript 类型定义

- [ ] **Step 1: 定义类型**

创建 `src/types/index.ts`:

```typescript
export interface User {
  id: number;
  username: string;
  email?: string;
}

export interface Device {
  id: number;
  device_id: string;
  device_name: string;
  platform: 'windows' | 'macos' | 'android';
  last_online?: string;
  created_at: string;
}

export interface AuthResponse {
  token: string;
  user_id: number;
}

export interface DeviceRegisterResponse {
  device_id: string;
  device_password: string;
}

export interface ConnectionStatus {
  connected: boolean;
  latency?: number;
  bitrate?: number;
  fps?: number;
}
```

- [ ] **Step 2: 创建 API 客户端**

创建 `src/api/client.ts`:

```typescript
import axios from 'axios';

const BASE_URL = 'http://localhost:8080';

export const apiClient = axios.create({
  baseURL: BASE_URL,
  timeout: 10000,
  headers: {
    'Content-Type': 'application/json',
  },
});

// 请求拦截器：添加 token
apiClient.interceptors.request.use((config) => {
  const token = localStorage.getItem('xdesk_token');
  if (token) {
    config.headers.Authorization = `Bearer ${token}`;
  }
  return config;
});

// 响应拦截器：处理错误
apiClient.interceptors.response.use(
  (response) => response,
  (error) => {
    if (error.response?.status === 401) {
      localStorage.removeItem('xdesk_token');
      window.location.href = '/login';
    }
    return Promise.reject(error);
  }
);

export const authAPI = {
  register: (data: { username: string; password: string; email?: string }) =>
    apiClient.post<AuthResponse>('/api/register', data),
  
  login: (data: { username: string; password: string }) =>
    apiClient.post<AuthResponse>('/api/login', data),
};

export const deviceAPI = {
  register: (data: { device_name: string; platform: string }) =>
    apiClient.post<DeviceRegisterResponse>('/api/device/register', data),
  
  list: () =>
    apiClient.get<Device[]>('/api/devices'),
  
  verify: (data: { device_id: string; password: string }) =>
    apiClient.post<{ connection_token: string }>('/api/device/verify', data),
};
```

- [ ] **Step 3: 创建认证 Store**

创建 `src/stores/authStore.ts`:

```typescript
import { create } from 'zustand';
import { persist } from 'zustand/middleware';
import { authAPI } from '../api/client';

interface AuthState {
  token: string | null;
  userId: number | null;
  isAuthenticated: boolean;
  
  login: (username: string, password: string) => Promise<void>;
  register: (username: string, password: string, email?: string) => Promise<void>;
  logout: () => void;
}

export const useAuthStore = create<AuthState>()(
  persist(
    (set) => ({
      token: null,
      userId: null,
      isAuthenticated: false,

      login: async (username, password) => {
        const response = await authAPI.login({ username, password });
        const { token, user_id } = response.data;
        
        localStorage.setItem('xdesk_token', token);
        set({ token, userId: user_id, isAuthenticated: true });
      },

      register: async (username, password, email) => {
        const response = await authAPI.register({ username, password, email });
        const { token, user_id } = response.data;
        
        localStorage.setItem('xdesk_token', token);
        set({ token, userId: user_id, isAuthenticated: true });
      },

      logout: () => {
        localStorage.removeItem('xdesk_token');
        set({ token: null, userId: null, isAuthenticated: false });
      },
    }),
    {
      name: 'xdesk-auth',
      partialize: (state) => ({ token: state.token, userId: state.userId }),
    }
  )
);
```

- [ ] **Step 4: 创建设备 Store**

创建 `src/stores/deviceStore.ts`:

```typescript
import { create } from 'zustand';
import { Device } from '../types';
import { deviceAPI } from '../api/client';

interface DeviceState {
  devices: Device[];
  currentDevice: Device | null;
  
  fetchDevices: () => Promise<void>;
  setCurrentDevice: (device: Device | null) => void;
}

export const useDeviceStore = create<DeviceState>((set) => ({
  devices: [],
  currentDevice: null,

  fetchDevices: async () => {
    const response = await deviceAPI.list();
    set({ devices: response.data });
  },

  setCurrentDevice: (device) => {
    set({ currentDevice: device });
  },
}));
```

- [ ] **Step 5: 提交**

```bash
git add desktop-client/src/
git commit -m "feat(desktop): add state management and API client

- Create Zustand stores for auth and device state
- Implement axios API client with interceptors
- Define TypeScript types for API responses
- Add token persistence in localStorage

Co-Authored-By: Claude Fable 5.1 <noreply@anthropic.com>"
```

---

### Task 3: 登录与设备注册界面

**Files:**
- Create: `desktop-client/src/pages/Login.tsx`
- Create: `desktop-client/src/pages/DeviceSetup.tsx`
- Create: `desktop-client/src/components/Button.tsx`
- Create: `desktop-client/src/components/Input.tsx`

**Interfaces:**
- Produces:
  - 登录页面
  - 设备注册页面
  - 可复用的 UI 组件

这里略去详细步骤，包含表单验证、错误处理和响应式设计。

---

### Task 4: 设备列表与连接

**Files:**
- Create: `desktop-client/src/pages/DeviceList.tsx`
- Create: `desktop-client/src/components/DeviceCard.tsx`

**Interfaces:**
- Produces:
  - 设备列表页面
  - 设备卡片组件（显示在线状态、平台图标）

---

### Task 5: WebRTC 连接管理

**Files:**
- Create: `desktop-client/src/hooks/useWebRTC.ts`
- Create: `desktop-client/src/hooks/useSignaling.ts`
- Create: `desktop-client/src/services/webrtc.ts`

**Interfaces:**
- Produces:
  - WebRTC 连接封装
  - 信令 WebSocket 客户端
  - React hooks for WebRTC lifecycle

---

### Task 6: 远程控制界面（控制端）

**Files:**
- Create: `desktop-client/src/pages/RemoteControl.tsx`
- Create: `desktop-client/src/components/VideoCanvas.tsx`
- Create: `desktop-client/src/components/Toolbar.tsx`
- Create: `desktop-client/src/hooks/useInputCapture.ts`

**Interfaces:**
- Produces:
  - 视频渲染画布
  - 捕获鼠标/键盘事件并通过 WebRTC DataChannel 发送
  - 工具栏（画质切换、全屏、断开连接）

---

### Task 7: 被控端功能（后台模式）

**Files:**
- Create: `desktop-client/src-tauri/src/agent.rs`
- Create: `desktop-client/src-tauri/src/commands.rs`
- Create: `desktop-client/src/pages/AgentMode.tsx`

**Interfaces:**
- Produces:
  - Tauri 后台任务：调用 Rust 核心库进行屏幕捕获
  - Tauri 命令：start_agent, stop_agent
  - 被控端 UI：显示连接状态、授权弹窗

---

### Task 8: 系统托盘集成

**Files:**
- Create: `desktop-client/src-tauri/src/tray.rs`

**Interfaces:**
- Produces:
  - 系统托盘图标
  - 托盘菜单（显示/隐藏、退出、切换模式）
  - 最小化到托盘

---

### Task 9: 设置页面

**Files:**
- Create: `desktop-client/src/pages/Settings.tsx`

**Interfaces:**
- Produces:
  - 服务器地址配置
  - 授权模式设置
  - 快捷键配置
  - 关于页面

---

### Task 10: 打包与测试

**Files:**
- Create: `desktop-client/README.md`
- Create: `scripts/build-desktop.sh`

**Interfaces:**
- Produces:
  - Windows .exe 安装包
  - macOS .dmg 磁盘镜像
  - 用户文档

---

## 计划总结

桌面客户端的实现分为 10 个任务：
1. ✅ Tauri 项目脚手架
2. ✅ 状态管理与 API 封装
3. ⏳ 登录与设备注册界面
4. ⏳ 设备列表与连接
5. ⏳ WebRTC 连接管理
6. ⏳ 远程控制界面（控制端）
7. ⏳ 被控端功能
8. ⏳ 系统托盘集成
9. ⏳ 设置页面
10. ⏳ 打包与测试

**优先级：** 先完成控制端功能，再实现被控端功能。这样可以先用服务器的 STUN/TURN 测试连接，再完成端到端的屏幕共享。