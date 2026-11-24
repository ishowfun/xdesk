# XDesk 桌面客户端

XDesk 的跨平台桌面客户端，基于 Tauri + React 构建，支持 Windows 和 macOS。

## 功能特性

- **远程控制**: 通过 WebRTC P2P 连接实现低延迟远程桌面控制
- **被控端模式**: 将本机设为被控端，允许其他设备远程控制
- **设备管理**: 注册和管理多个设备，快速连接
- **系统托盘**: 最小化到托盘，支持快捷操作
- **自托管**: 完全控制自己的数据和服务器

## 技术栈

- **前端框架**: React 18 + TypeScript
- **桌面框架**: Tauri 1.5
- **样式**: Tailwind CSS
- **状态管理**: Zustand
- **WebRTC**: 原生 RTCPeerConnection API
- **后端通信**: Axios + WebSocket
- **核心库**: xdesk-core (Rust)

## 开发环境要求

### 系统要求
- **Windows**: Windows 10/11 (64-bit)
- **macOS**: macOS 10.15+ (Catalina or later)

### 开发工具
- Node.js 18+ 和 npm/pnpm
- Rust 1.70+ (通过 rustup 安装)
- Visual Studio 2022 Build Tools (Windows)
- Xcode Command Line Tools (macOS)

## 快速开始

### 1. 安装依赖

```powershell
# 进入桌面客户端目录
cd desktop-client

# 安装 npm 依赖
npm install
```

### 2. 开发模式运行

```powershell
# 启动开发服务器（前端热重载 + Tauri 窗口）
npm run tauri dev
```

默认连接到 `http://localhost:8080` 的 XDesk 服务器。确保服务器已启动。

### 3. 生产构建

```powershell
# 构建生产版本（生成安装包）
npm run tauri build
```

构建产物：
- **Windows**: `src-tauri/target/release/bundle/msi/XDesk_0.1.0_x64_en-US.msi`
- **macOS**: `src-tauri/target/release/bundle/dmg/XDesk_0.1.0_x64.dmg`

## 项目结构

```
desktop-client/
├── src/                    # React 前端源码
│   ├── pages/             # 页面组件
│   │   ├── Login.tsx      # 登录页
│   │   ├── Register.tsx   # 注册页
│   │   ├── DeviceList.tsx # 设备列表
│   │   ├── RemoteControl.tsx  # 远程控制（控制端）
│   │   ├── AgentMode.tsx  # 被控端模式
│   │   └── Settings.tsx   # 设置页面
│   ├── stores/            # Zustand 状态管理
│   ├── hooks/             # 自定义 Hooks
│   ├── services/          # API 和 WebRTC 封装
│   ├── components/        # 通用组件
│   └── types/             # TypeScript 类型定义
├── src-tauri/             # Tauri 后端（Rust）
│   ├── src/
│   │   ├── main.rs        # 应用入口
│   │   ├── commands.rs    # Tauri 命令（输入注入）
│   │   └── tray.rs        # 系统托盘
│   ├── icons/             # 应用图标
│   └── tauri.conf.json    # Tauri 配置
└── README.md              # 本文档
```

## 使用指南

### 首次使用

1. **启动服务器**: 确保 XDesk 服务器在 `localhost:8080` 运行
2. **注册账号**: 打开客户端，在登录页点击"注册"
3. **注册本机**: 登录后点击"注册本机"，输入设备名称
4. **被控端模式**: 点击"被控端模式"，等待其他设备连接

### 远程控制

1. 在设备列表中选择目标设备
2. 点击"连接"按钮
3. 等待 WebRTC 连接建立
4. 控制远程桌面（鼠标、键盘）

### 系统托盘

右键托盘图标：
- **显示/隐藏主窗口**: 切换窗口可见性
- **切换到被控端模式**: 快速开启被控端
- **退出**: 关闭应用

左键单击托盘图标：快速显示/隐藏主窗口

### 设置

点击设备列表右上角的"⚙️ 设置"按钮：
- **服务器地址**: 修改 XDesk 服务器 URL（默认 `http://localhost:8080`）
- **画质预设**: 选择流畅/平衡/清晰（影响带宽和画质）
- **全局快捷键**: 启用/禁用快捷键（需应用在后台运行）
- **关于**: 查看版本和技术信息

## 已知限制（MVP 版本）

1. **键盘映射**: 当前仅支持字母键 A-Z，数字键和功能键待扩展
2. **屏幕捕获**: 使用浏览器 `getDisplayMedia` API，性能和兼容性有限
3. **NAT 穿透**: 仅实现基础 STUN，复杂网络环境可能需要 TURN 中继
4. **安全性**: 未实现端到端加密和设备授权机制
5. **平台支持**: 当前仅完成 Windows 输入注入，macOS 和 Android 待实现

## 故障排查

### 无法连接到服务器
- 检查服务器是否运行：`curl http://localhost:8080/api/health`
- 查看设置中的服务器地址是否正确
- 检查防火墙是否阻止了 8080 端口

### WebRTC 连接失败
- 确保两台设备都已注册且在线
- 检查网络是否支持 UDP（部分企业网络会阻止）
- 尝试在同一局域网内测试

### 输入注入不工作（被控端）
- 确保以管理员权限运行（Windows）
- 检查操作系统是否允许输入注入（某些安全软件会拦截）
- 查看 Tauri 日志：`src-tauri/target/debug/xdesk.log`

### 编译错误
- 更新 Rust 工具链：`rustup update`
- 清理构建缓存：`cargo clean`（在 `src-tauri` 目录）
- 重新安装 npm 依赖：`rm -rf node_modules && npm install`

## 开发说明

### 添加 Tauri 命令

1. 在 `src-tauri/src/commands.rs` 中定义命令函数
2. 在 `main.rs` 的 `invoke_handler` 中注册
3. 在前端使用 `invoke('command_name', args)` 调用

### 修改系统托盘菜单

编辑 `src-tauri/src/tray.rs` 的 `create_tray()` 函数。

### 调试

```powershell
# 查看 Rust 日志
$env:RUST_LOG="debug"
npm run tauri dev

# 查看 WebRTC 统计
# 在 RemoteControl 页面打开浏览器开发者工具
```

## 贡献

欢迎提交 Issue 和 Pull Request！

## 许可证

MIT License - 详见 [LICENSE](../LICENSE) 文件
