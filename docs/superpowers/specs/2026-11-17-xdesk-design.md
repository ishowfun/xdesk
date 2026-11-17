# XDesk 远程桌面系统设计文档

**版本**: 1.0  
**日期**: 2026-11-17  
**作者**: Claude & 锤哥

---

## 1. 项目概述

### 1.1 项目目标

开发一个类似 ToDesk 的跨平台远程桌面软件，支持：
- **平台**: Windows、macOS、Android
- **使用场景**: 个人使用，局域网 + 公网
- **部署模式**: 完全自托管（客户端 + 服务器）
- **核心价值**: 性能优先，易用性好，安全可控

### 1.2 核心需求

**Phase 1（MVP）：**
- 远程桌面控制（屏幕共享 + 鼠标键盘）
- 基础文本剪贴板同步
- 账号体系 + 设备管理
- 设备 ID + 密码快速连接
- 三种画质模式（性能/平衡/画质）

**Phase 2+：**
- 文件传输
- 远程文件管理
- 图片/文件剪贴板
- 多显示器支持
- 音频传输

### 1.3 技术选型

| 组件 | 技术栈 | 理由 |
|------|--------|------|
| 核心库 | Rust | 性能、安全、跨平台编译 |
| 桌面客户端 | Tauri + React | 轻量、性能好、开发效率高 |
| Android 客户端 | Kotlin + JNI | 原生性能、系统 API 访问 |
| 服务器 | Rust (Axum) | 高性能异步、单体部署简单 |
| 传输协议 | WebRTC | 成熟的 P2P 实时通信方案 |
| 数据库 | SQLite | 轻量、无需独立服务 |

---

## 2. 系统架构

### 2.1 整体架构图

```
┌─────────────────────────────────────────────────────────────┐
│                        客户端层                              │
├──────────────────┬──────────────────┬──────────────────────┤
│  Windows/macOS   │    Windows/macOS  │      Android         │
│   (Tauri)        │     (Tauri)       │     (Kotlin)         │
│   控制端 UI       │    被控端 UI       │   控制端/被控端 UI    │
└────────┬─────────┴─────────┬─────────┴──────────┬──────────┘
         │                   │                    │
         └───────────────────┼────────────────────┘
                             │
                    ┌────────▼─────────┐
                    │   Rust 核心库     │
                    │  (libremote_core) │
                    ├──────────────────┤
                    │ • WebRTC 封装    │
                    │ • 编解码管理      │
                    │ • 屏幕捕获        │
                    │ • 输入注入        │
                    │ • 加密/认证       │
                    └────────┬─────────┘
                             │
                    ┌────────▼─────────┐
                    │   信令/API 层     │
                    │  (WebSocket/HTTP) │
                    └────────┬─────────┘
                             │
              ┌──────────────┼──────────────┐
              │              │              │
    ┌─────────▼────┐  ┌──────▼─────┐  ┌───▼────────┐
    │ 信令服务器    │  │ TURN 中继   │  │  数据库    │
    │ (Rust)       │  │ (内置 Rust) │  │ (SQLite)   │
    └──────────────┘  └────────────┘  └────────────┘
```

### 2.2 连接模式

**优先级顺序：**
1. **Host（局域网直连）** - 延迟最低
2. **Server Reflexive（P2P）** - 通过 STUN 获取公网地址
3. **Relay（中继）** - 通过 TURN 服务器转发

---

## 3. 核心模块设计

### 3.1 Rust 核心库（libremote_core）

**模块划分：**

```rust
libremote_core/
├── connection/          # 连接管理
│   ├── webrtc.rs       # WebRTC 封装
│   ├── signaling.rs    # 信令通信
│   ├── ice.rs          # ICE 候选管理
│   └── peer.rs         # 对等连接抽象
├── codec/              # 编解码
│   ├── video.rs        # 视频编解码器接口
│   ├── hw_encoder.rs   # 硬件编码（H.264/H.265）
│   ├── sw_encoder.rs   # 软件编码（VP8/VP9）
│   └── quality.rs      # 码率/画质控制
├── capture/            # 屏幕捕获
│   ├── platform.rs     # 平台抽象层
│   ├── windows.rs      # Windows (DXGI)
│   ├── macos.rs        # macOS (ScreenCaptureKit)
│   └── android.rs      # Android (MediaProjection FFI)
├── input/              # 输入注入
│   ├── platform.rs     # 平台抽象层
│   ├── windows.rs      # Windows (SendInput)
│   ├── macos.rs        # macOS (CGEvent)
│   └── android.rs      # Android (AccessibilityService FFI)
├── security/           # 安全模块
│   ├── auth.rs         # JWT 认证
│   ├── crypto.rs       # 加密工具
│   └── dtls.rs         # DTLS 封装
├── clipboard/          # 剪贴板（Phase 1 仅文本）
│   ├── text.rs         # 文本剪贴板
│   └── sync.rs         # 跨设备同步
└── api/                # 对外 API
    ├── controller.rs   # 控制端接口
    ├── agent.rs        # 被控端接口
    └── ffi.rs          # C FFI（给 Kotlin 调用）
```

**关键接口设计：**

```rust
// 控制端 API
pub struct RemoteController {
    pub async fn connect(device_id: &str, password: &str) -> Result<Connection>;
    pub async fn send_mouse_event(event: MouseEvent) -> Result<()>;
    pub async fn send_keyboard_event(event: KeyEvent) -> Result<()>;
    pub async fn set_quality_mode(mode: QualityMode) -> Result<()>;
}

// 被控端 API
pub struct RemoteAgent {
    pub async fn start_server(device_id: &str) -> Result<()>;
    pub async fn stop_server() -> Result<()>;
    pub fn set_authorization_mode(mode: AuthorizationMode);
}

// 编解码接口
pub trait VideoEncoder {
    fn encode(&mut self, frame: &Frame) -> Result<EncodedFrame>;
    fn set_bitrate(&mut self, bitrate: u32);
    fn set_framerate(&mut self, fps: u32);
}

// 屏幕捕获接口
pub trait ScreenCapture {
    fn capture_frame(&mut self) -> Result<Frame>;
    fn get_screen_info(&self) -> ScreenInfo;
}
```

### 3.2 桌面客户端（Tauri）

**目录结构：**
```
desktop-client/
├── src-tauri/          # Rust 后端
│   ├── main.rs         # Tauri 入口
│   ├── commands.rs     # Tauri 命令（暴露给前端）
│   ├── state.rs        # 全局状态管理
│   └── tray.rs         # 系统托盘
├── src/                # React 前端
│   ├── pages/
│   │   ├── Login.tsx           # 登录页
│   │   ├── DeviceList.tsx      # 设备列表
│   │   ├── RemoteControl.tsx   # 远程控制界面
│   │   └── Settings.tsx        # 设置页
│   ├── components/
│   │   ├── VideoCanvas.tsx     # 视频渲染画布
│   │   ├── Toolbar.tsx         # 工具栏（画质切换等）
│   │   └── DeviceCard.tsx      # 设备卡片
│   └── hooks/
│       ├── useWebRTC.ts        # WebRTC 连接钩子
│       └── useInputCapture.ts  # 输入捕获钩子
└── tauri.conf.json     # Tauri 配置
```

**控制端核心流程：**
1. 用户登录 → 获取 JWT token
2. 拉取设备列表 → 显示在线设备
3. 输入 device_id + password → 连接
4. 通过信令服务器交换 SDP
5. 建立 WebRTC 连接 → 接收视频流
6. 捕获鼠标/键盘事件 → 通过 DataChannel 发送

**被控端核心流程：**
1. 启动时注册设备 → 保持心跳
2. 收到连接请求 → 显示授权弹窗（可选）
3. 接受连接 → 开始屏幕捕获和编码
4. 通过 WebRTC 发送视频流
5. 接收控制指令 → 注入到系统

### 3.3 Android 客户端（Kotlin）

**目录结构：**
```
android-client/
├── app/src/main/
│   ├── java/com/xdesk/
│   │   ├── ui/
│   │   │   ├── login/          # 登录界面
│   │   │   ├── devices/        # 设备列表
│   │   │   ├── control/        # 远程控制界面
│   │   │   └── settings/       # 设置
│   │   ├── viewmodel/
│   │   │   ├── DeviceViewModel.kt
│   │   │   └── ControlViewModel.kt
│   │   ├── service/
│   │   │   ├── RemoteService.kt        # 后台服务
│   │   │   ├── ScreenCaptureService.kt # 屏幕捕获
│   │   │   └── AccessibilityService.kt # 输入注入
│   │   ├── native/
│   │   │   └── NativeBridge.kt         # JNI 桥接
│   │   └── repository/
│   │       ├── AuthRepository.kt
│   │       └── DeviceRepository.kt
│   ├── cpp/                    # JNI 胶水代码
│   │   └── native_bridge.cpp
│   └── AndroidManifest.xml
└── rust_core/                  # Rust 库构建配置
    └── build.gradle.kts
```

**屏幕捕获（被控端）：**
```kotlin
// MediaProjection API
val mediaProjection = mediaProjectionManager.getMediaProjection(resultCode, data)
val virtualDisplay = mediaProjection.createVirtualDisplay(
    "ScreenCapture",
    width, height, dpi,
    DisplayManager.VIRTUAL_DISPLAY_FLAG_AUTO_MIRROR,
    surface, // 由 Rust 提供的 Surface
    null, null
)
// Surface 数据直接喂给 MediaCodec 硬件编码器
```

**输入注入（被控端）：**
```kotlin
// AccessibilityService
class RemoteInputService : AccessibilityService() {
    fun injectClick(x: Float, y: Float) {
        val path = Path().apply { moveTo(x, y) }
        val gesture = GestureDescription.Builder()
            .addStroke(GestureDescription.StrokeDescription(path, 0, 100))
            .build()
        dispatchGesture(gesture, null, null)
    }
}
```

**JNI 桥接：**
```kotlin
object NativeBridge {
    external fun initCore(): Long  // 返回核心库实例指针
    external fun startCapture(handle: Long, surface: Surface): Int
    external fun connectToPeer(handle: Long, deviceId: String, token: String): Int
    external fun sendInputEvent(handle: Long, type: Int, x: Float, y: Float): Int
    
    init {
        System.loadLibrary("remote_core")
    }
}
```

### 3.4 服务器端

**技术栈：**
- Web 框架：Axum
- WebSocket：tokio-tungstenite
- 数据库：SQLite + sqlx
- STUN/TURN：自实现

**目录结构：**
```
server/
├── src/
│   ├── main.rs                 # 程序入口
│   ├── config.rs               # 配置管理
│   ├── api/                    # HTTP API
│   │   ├── mod.rs
│   │   ├── auth.rs             # 登录/注册
│   │   ├── device.rs           # 设备管理
│   │   └── user.rs             # 用户信息
│   ├── signaling/              # 信令服务
│   │   ├── mod.rs
│   │   ├── websocket.rs        # WebSocket 处理
│   │   ├── session.rs          # 会话管理
│   │   └── message.rs          # 消息协议
│   ├── turn/                   # TURN 中继
│   │   ├── mod.rs
│   │   ├── server.rs           # TURN 服务器
│   │   ├── allocation.rs       # 端口分配
│   │   └── relay.rs            # 数据转发
│   ├── stun/                   # STUN 服务
│   │   ├── mod.rs
│   │   └── server.rs           # STUN 响应
│   ├── db/                     # 数据库
│   │   ├── mod.rs
│   │   ├── models.rs           # 数据模型
│   │   └── migrations/         # 迁移脚本
│   └── utils/
│       ├── jwt.rs              # JWT 工具
│       └── crypto.rs           # 加密工具
├── migrations/                 # SQL 迁移
│   └── 001_init.sql
├── config.toml                 # 配置文件
└── Cargo.toml
```

---

## 4. 数据库设计

```sql
-- 用户表
CREATE TABLE users (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    username TEXT UNIQUE NOT NULL,
    password_hash TEXT NOT NULL,  -- bcrypt
    email TEXT UNIQUE,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

-- 设备表
CREATE TABLE devices (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    device_id TEXT UNIQUE NOT NULL,  -- 9位数字
    user_id INTEGER NOT NULL,
    device_name TEXT NOT NULL,
    platform TEXT NOT NULL,          -- windows/macos/android
    password_hash TEXT NOT NULL,     -- 设备密码
    last_online DATETIME,
    public_key TEXT,                 -- 用于端到端加密
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (user_id) REFERENCES users(id)
);

-- 在线设备表（内存缓存 + 定期持久化）
CREATE TABLE device_online_status (
    device_id TEXT PRIMARY KEY,
    socket_id TEXT NOT NULL,         -- WebSocket 连接 ID
    public_ip TEXT,
    local_ip TEXT,
    nat_type TEXT,                   -- 用于 P2P 策略
    last_heartbeat DATETIME DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (device_id) REFERENCES devices(device_id)
);

-- 连接日志（可选，用于统计）
CREATE TABLE connection_logs (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    controller_device_id TEXT NOT NULL,
    agent_device_id TEXT NOT NULL,
    connection_type TEXT,            -- p2p/relay
    started_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    ended_at DATETIME,
    duration_seconds INTEGER
);
```

---

## 5. 信令协议

### 5.1 WebSocket 消息格式

**客户端 → 服务器：**
```typescript
type ClientMessage = 
  | { type: "register", device_id: string, token: string, device_info: DeviceInfo }
  | { type: "heartbeat", device_id: string }
  | { type: "offer", target_device_id: string, sdp: string, ice_candidates: ICECandidate[] }
  | { type: "answer", target_device_id: string, sdp: string, ice_candidates: ICECandidate[] }
  | { type: "ice_candidate", target_device_id: string, candidate: ICECandidate }
  | { type: "disconnect", target_device_id: string }
```

**服务器 → 客户端：**
```typescript
type ServerMessage =
  | { type: "registered", device_id: string }
  | { type: "device_list", devices: Device[] }
  | { type: "connection_request", from_device_id: string, device_name: string }
  | { type: "offer", from_device_id: string, sdp: string, ice_candidates: ICECandidate[] }
  | { type: "answer", from_device_id: string, sdp: string, ice_candidates: ICECandidate[] }
  | { type: "ice_candidate", from_device_id: string, candidate: ICECandidate }
  | { type: "peer_disconnected", device_id: string }
  | { type: "error", code: number, message: string }
```

### 5.2 连接建立流程

```
控制端                 信令服务器                被控端
  │                       │                      │
  │──register────────────→│                      │
  │←─registered───────────│                      │
  │                       │←─────register────────│
  │                       │──registered─────────→│
  │                       │                      │
  │──offer──────────────→│                      │
  │                       │──connection_request→│
  │                       │                      │ (用户授权)
  │                       │←─────answer──────────│
  │←─answer──────────────│                      │
  │                       │                      │
  │←────────────P2P 直连 (DTLS)─────────────────→│
  │                       │                      │
  (如果 P2P 失败)          │                      │
  │←────────通过 TURN 中继传输──────────────────→│
```

---

## 6. 网络与编码策略

### 6.1 ICE 连接策略

**优先级顺序：**
1. **Host（主机直连）** - 局域网内直接连接
2. **Server Reflexive（服务器反射）** - 通过 STUN 获取公网地址
3. **Relay（中继）** - 通过 TURN 服务器转发

**NAT 穿透策略：**
```rust
enum NATType {
    Open,              // 无 NAT，直接连接
    FullCone,          // 完全锥形，P2P 成功率高
    RestrictedCone,    // 限制锥形，需要打洞
    PortRestricted,    // 端口限制，需要同步打洞
    Symmetric,         // 对称型，P2P 困难，优先中继
}
```

### 6.2 码率自适应

```rust
struct NetworkMetrics {
    rtt: Duration,              // 往返延迟
    packet_loss: f32,           // 丢包率
    available_bandwidth: u64,   // 可用带宽 (bps)
}

// 根据网络状况调整编码参数
fn adjust_quality(metrics: &NetworkMetrics) -> EncoderConfig {
    let target_bitrate = match (metrics.rtt.as_millis(), metrics.packet_loss) {
        (0..=50, 0.0..=0.01) => 8_000_000,      // 极佳: 8 Mbps, 60fps, 1080p
        (51..=100, 0.0..=0.05) => 4_000_000,    // 良好: 4 Mbps, 30fps, 1080p
        (101..=200, 0.0..=0.10) => 2_000_000,   // 一般: 2 Mbps, 30fps, 720p
        _ => 1_000_000,                          // 较差: 1 Mbps, 15fps, 480p
    };
    
    EncoderConfig {
        bitrate: target_bitrate.min(metrics.available_bandwidth),
        framerate: if metrics.rtt.as_millis() < 100 { 60 } else { 30 },
        resolution: calculate_resolution(target_bitrate),
    }
}
```

### 6.3 三种画质模式

```rust
enum QualityMode {
    Performance,    // 性能优先：H.264, ultrafast, zerolatency
    Balanced,       // 平衡：H.264, fast
    Quality,        // 画质优先：H.265, medium, psnr
}
```

---

## 7. 安全设计

### 7.1 认证流程

**用户登录：**
```
POST /api/login
{ username, password }
→ { token (JWT), refresh_token, user_id }
```

**设备注册：**
```
POST /api/device/register
Authorization: Bearer <token>
{ device_name, platform, public_key }
→ { device_id (9位数字), device_password }
```

**连接认证：**
```
控制端输入 device_id + password
→ POST /api/device/verify
→ { connection_token }
→ WebSocket offer(connection_token)
→ 被控端验证 token（可选弹窗确认）
```

### 7.2 加密方案

**P2P 直连：**
- WebRTC 自带 DTLS-SRTP 加密（端到端）
- 设备公钥验证证书指纹

**中继模式：**
- TLS 到服务器
- 服务器内部明文转发（自己的服务器，可接受）

### 7.3 权限控制

```rust
enum AuthorizationMode {
    AlwaysAllow,        // 总是允许（信任设备列表）
    PromptOnce,         // 首次提示，记住选择
    AlwaysPrompt,       // 每次都提示
    Deny,               // 拒绝
}

struct AccessControl {
    trusted_devices: HashSet<String>,  // 信任的控制端 device_id
    default_mode: AuthorizationMode,
}
```

---

## 8. 性能目标

| 指标 | 目标值 | 说明 |
|------|--------|------|
| 端到端延迟 | < 100ms | 局域网 P2P |
| 延迟（中继） | < 300ms | TURN 中继 |
| 帧率 | 30-60fps | 自适应 |
| 码率 | 1-8 Mbps | 自适应 |
| CPU 占用 | < 30% | 单核，硬件编码 |
| 内存占用 | < 200MB | 单连接 |
| 包体积（桌面） | < 20MB | Tauri |
| 包体积（Android） | < 30MB | APK |

---

## 9. 部署方案

### 9.1 服务器配置

**最小配置：**
- CPU: 2 核
- 内存: 4GB
- 带宽: 10Mbps（按实际中继流量调整）
- 系统: Ubuntu 22.04+

**配置文件（config.toml）：**
```toml
[server]
host = "0.0.0.0"
http_port = 8080
stun_port = 3478
turn_port = 3478
turn_tcp_port = 5349

[database]
path = "./data/xdesk.db"

[auth]
jwt_secret = "your-secret-key-here"
jwt_expire_hours = 24
device_id_length = 9

[turn]
realm = "xdesk.yourdomain.com"
max_allocations = 100
allocation_lifetime_seconds = 3600

[network]
max_bitrate_mbps = 10
enable_ipv6 = false

[security]
enable_device_approval = true
max_failed_attempts = 5
ban_duration_minutes = 30
```

### 9.2 端口规划

| 服务 | 协议 | 端口 | 说明 |
|------|------|------|------|
| HTTP API | TCP | 8080 | RESTful API |
| WebSocket | TCP | 8080 | 信令通道 |
| STUN | UDP | 3478 | NAT 探测 |
| TURN (UDP) | UDP | 3478 | UDP 中继 |
| TURN (TCP) | TCP | 5349 | TCP 中继 |
| WebRTC (P2P) | UDP | 49152-65535 | 动态分配 |

---

## 10. 开发计划

### 10.1 Phase 1 实现范围（MVP）

**客户端：**
- [x] 用户登录/注册
- [x] 设备注册与列表
- [x] 屏幕捕获（Windows/macOS/Android）
- [x] H.264 硬件编码（降级到软件）
- [x] 鼠标键盘控制
- [x] 文本剪贴板同步
- [x] 画质模式切换
- [x] 连接状态显示

**服务器：**
- [x] HTTP API
- [x] WebSocket 信令
- [x] STUN 服务
- [x] TURN 中继
- [x] SQLite 持久化
- [x] JWT 认证

### 10.2 开发优先级

**第一阶段（核心连接）：**
1. Rust 核心库基础框架
2. 服务器信令 + API
3. 桌面端控制端（只接收画面）
4. 桌面端被控端（只发送画面）
5. P2P 连接调通

**第二阶段（交互）：**
6. 鼠标键盘输入注入
7. TURN 中继实现
8. 文本剪贴板同步

**第三阶段（完善）：**
9. Android 控制端
10. Android 被控端
11. 画质自适应
12. 异常处理和重连

**第四阶段（打磨）：**
13. UI/UX 优化
14. 性能优化
15. 打包和部署文档

---

## 11. 技术风险

| 风险 | 影响 | 应对方案 |
|------|------|----------|
| WebRTC Rust 生态不成熟 | 可能遇到 bug | 使用 webrtc-rs，预留 QUIC 降级方案 |
| Android MediaProjection 授权 | 每次启动需要点击 | 引导用户授权 + 前台服务保持 |
| 硬件编码兼容性 | 部分设备不支持 | 自动降级到软件编码 |
| NAT 穿透失败 | P2P 无法建立 | TURN 中继兜底 |
| 跨平台 API 差异 | 实现复杂 | trait 抽象 + 独立测试 |
| TURN 带宽成本 | 服务器压力 | 优化 P2P 成功率 + 自动降码率 |

---

## 12. 项目结构

```
xdesk/
├── docs/                           # 文档
│   ├── architecture.md
│   ├── api.md
│   └── deployment.md
├── rust-core/                      # Rust 核心库
│   ├── Cargo.toml
│   └── src/
│       ├── connection/
│       ├── codec/
│       ├── capture/
│       ├── input/
│       ├── security/
│       ├── clipboard/
│       └── api/
├── desktop-client/                 # 桌面客户端 (Tauri)
│   ├── package.json
│   ├── src-tauri/
│   └── src/
├── android-client/                 # Android 客户端
│   ├── app/
│   └── rust_core/
├── server/                         # 服务器
│   ├── Cargo.toml
│   ├── config.toml
│   └── src/
├── scripts/                        # 构建脚本
│   ├── build-all.sh
│   └── deploy-server.sh
├── .github/workflows/              # CI/CD
├── Cargo.toml                      # Workspace root
└── README.md
```

---

## 13. 关键依赖

**Rust 核心库：**
- webrtc = "0.9"
- tokio = "1.35"
- ffmpeg-next = "6.1"
- ring = "0.17"
- rustls = "0.21"

**服务器：**
- axum = "0.7"
- tokio-tungstenite = "0.21"
- sqlx = "0.7"
- jsonwebtoken = "9.2"
- bcrypt = "0.15"

**桌面客户端：**
- @tauri-apps/api
- react = "18"
- tailwindcss = "3"

**Android 客户端：**
- Jetpack Compose
- Kotlin Coroutines
- OkHttp
- Gson

---

## 14. 总结

这个设计方案的核心特点：

1. **架构清晰**：Rust 核心库 + 多平台 UI，最大化代码复用
2. **标准协议**：基于成熟的 WebRTC，省去大量底层工作
3. **渐进实现**：Phase 1 先做核心功能，后续逐步扩展
4. **自主可控**：完全自托管，数据不经过第三方
5. **性能优先**：硬件编码 + P2P 直连 + 自适应码率
6. **安全可靠**：端到端加密 + JWT 认证 + 设备授权

整个系统设计为个人使用场景优化，兼顾了性能、易用性和安全性。
