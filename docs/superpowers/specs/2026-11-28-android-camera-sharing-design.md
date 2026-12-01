# Android Camera Sharing App - 设计文档

**日期**: 2026-11-28  
**作者**: Claude Code  
**状态**: 设计已批准，待实现计划

## 1. 概述

### 1.1 目标

构建两个 Android App，实现跨设备摄像头共享：
- **A端（采集方）**: 采集本机摄像头视频，编码后推送给B端
- **B端（接收方）**: 接收视频，注入为虚拟摄像头，使微信等应用可调用

### 1.2 核心约束

- A和B在不同网络（无法直连）
- B端设备需root + Xposed框架
- 目标延迟 < 500ms（可接受）
- 支持前后摄像头切换
- 支持摄像头权限询问

### 1.3 复用现有基础设施

- XDesk Server的信令系统（WebSocket）
- XDesk Server的设备认证体系（JWT）
- XDesk Server的STUN/TURN服务器（NAT穿透）

---

## 2. 系统架构

### 2.1 整体通信流

```
手机A（Android 10+）         XDesk Server              手机B（Android 10+，root+Xposed）
     ↓                            ↓                           ↓
1. 用户登录                  1. WebSocket 信令          1. 用户登录
   (复用 XDesk 认证)            (已有基础)                  (复用 XDesk 认证)
   
2. 进入设备列表              2. 路由WebRTC信令          2. 进入设备列表
   (同账户下 B 设备)                                       (同账户下 A 设备)
   
3. 点击"启动摄像头共享"      3. 转发 Offer/Answer       3. 点击"接收摄像头"
   ↓                            ↓                           ↓
   Camera2 采集              SessionManager           Xposed hook 拦截
   ↓                            ↓                           ↓
   MediaCodec H264编码       会话管理                  Camera API
   ↓                            ↓                           ↓
   WebRTC 编码流 ----WebRTC P2P---→ 解码YUV帧
   ↓                                 ↓
   自适应码率                    写入虚拟帧缓冲
                                   ↓
                              微信看到虚拟摄像头
```

### 2.2 核心通信阶段

#### 阶段1：启动阶段

A端：登录 → 获取设备列表 → 选择B → 点击"启动共享"

B端：登录 → 获取设备列表 → 选择A → 点击"接收摄像头"

#### 阶段2：信令交换

```
A: ClientMessage::StreamStart {
    target_device_id: "device_B",
    stream_type: "camera",
    codec: "h264",
    resolution: "640x480"
}
   ↓ (Server转发)
B: ServerMessage::StreamStart { from_device_id: "device_A", ... }

B: 收到StreamStart → 准备接收，发送StreamReady
   ↓
A: 收到StreamReady → 生成WebRTC Offer

A: ClientMessage::Offer { target_device_id: "device_B", sdp, candidates }
   ↓ (Server转发)
B: ServerMessage::Offer { from_device_id: "device_A", sdp, candidates }

B: 生成Answer
B: ClientMessage::Answer { target_device_id: "device_A", sdp, candidates }
   ↓ (Server转发)
A: ServerMessage::Answer { from_device_id: "device_B", sdp, candidates }

ICE candidates交换 ↔ (双向通过Server)
```

#### 阶段3：媒体传输

```
A端：
  Camera2采集YUV帧 
  → MediaCodec H264硬编码 
  → 自适应码率控制 
  → WebRTC RTP编码 
  → P2P发送（通过NAT穿透）

B端：
  接收RTP数据 
  → MediaCodec H264硬解码 
  → YUV帧 
  → 存入VirtualCamera帧缓冲 
  → Xposed Hook拦截应用Camera API调用 
  → 返回虚拟摄像头帧
```

### 2.3 状态机

#### A端状态

```
Idle 
  ↓ (点击"启动共享")
StreamRequested 
  ↓ (收到StreamReady)
Capturing 
  ↓ (WebRTC连接建立)
Streaming 
  ↓ (点击"停止共享"或异常)
Stopped
```

#### B端状态

```
Idle 
  ↓ (点击"接收摄像头")
StreamRequested 
  ↓ (收到StreamStart，发送Answer)
Receiving 
  ↓ (WebRTC连接建立)
Intercepting 
  ↓ (点击"停止接收"或异常)
Stopped
```

---

## 3. 信令协议扩展

### 3.1 新消息类型

在 `server/src/signaling/message.rs` 中新增：

```rust
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientMessage {
    // 现有消息...
    
    // 新增：摄像头流控制
    StreamStart {
        target_device_id: String,
        stream_type: String,  // "camera"
        codec: String,        // "h264"
        resolution: String,   // "640x480" 或 "1280x720"
    },
    StreamStop {
        target_device_id: String,
    },
    StreamReady {
        target_device_id: String,
    },
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerMessage {
    // 现有消息...
    
    // 新增：摄像头流控制
    StreamStart {
        from_device_id: String,
        stream_type: String,
        codec: String,
        resolution: String,
    },
    StreamStop {
        from_device_id: String,
    },
    StreamReady {
        from_device_id: String,
    },
    StreamError {
        from_device_id: String,
        error: String,
    },
}
```

### 3.2 消息处理流程

在 `server/src/signaling/websocket.rs` 的 `handle_client_message` 中扩展：

```rust
ClientMessage::StreamStart { target_device_id, stream_type, codec, resolution } => {
    // 1. 验证device_id已注册
    if device_id.is_none() {
        return Err(anyhow::anyhow!("Not registered"));
    }
    
    // 2. 验证目标设备在线
    if !session_manager.is_online(&target_device_id).await {
        return send_error(tx, "Target device offline");
    }
    
    // 3. 创建流会话记录
    // 4. 转发StreamStart到接收端
}

ClientMessage::StreamStop { target_device_id } => {
    // 1. 验证device_id已注册
    // 2. 清理流会话
    // 3. 转发StreamStop到接收端
}

ClientMessage::StreamReady { target_device_id } => {
    // B端确认已准备，转发给A端
}
```

### 3.3 兼容性保证

- 新消息类型使用 enum tag，不影响现有消息的反序列化
- 现有客户端（桌面端）会忽略未知的消息类型
- 新增的流会话不影响已有的设备/连接会话管理

---

## 4. A端（采集方）详细设计

### 4.1 核心模块

#### CameraService
```
职责：
  - 初始化Camera2 API
  - 枚举摄像头列表
  - 配置分辨率、帧率
  - 创建CaptureSession
  - 通过ImageReader回调返回YUV帧

输入：分辨率选择 (640x480 或 1280x720)
输出：原始YUV数据 → EncoderService
```

#### EncoderService
```
职责：
  - 配置MediaCodec编码器 (H264)
  - 自适应码率控制 (300-1500 kbps)
  - 监测网络延迟和丢包率
  - 输出H264 NAL单元

输入：YUV帧 + 网络状态信息
输出：H264码流 → WebRTCClient
```

#### WebRTCClient
```
职责：
  - 连接到XDesk Server (WebSocket)
  - 发送StreamStart信令
  - 生成Offer，交换ICE candidates
  - 创建RTCPeerConnection
  - 添加H264视频轨道
  - 监测连接状态

输入：StreamStart响应 + H264码流
输出：P2P媒体通道 → B端
```

### 4.2 自适应码率算法

```
初始码率：500 kbps
分辨率：640x480@30fps

监测指标（每2秒评估一次）：
  - RTT (往返延迟) > 100ms → 降50 kbps
  - 丢包率 > 2% → 降100 kbps
  - 连续成功传输 > 2s → 升50 kbps（最多1500 kbps）

特殊场景：
  - 分辨率1280x720：初始1000 kbps（消耗网络更多）
  - 网络切换 (4G→WiFi)：重置为初始值
  - 连接失败重试后：从300 kbps开始
```

### 4.3 UI流程

```
1. 登录成功
2. 进入"设备列表" → 显示同账户下所有设备
3. 选择B设备 → 进入"共享摄像头"页面
4. 选择分辨率 (640x480 / 1280x720)
5. 点击"启动共享" 按钮
   ↓
   - 申请Camera权限
   - 初始化CameraService
   - 发送StreamStart信令
   - 等待B端响应（超时10秒）
   - WebRTC连接建立
   ↓
6. 显示"正在共享"页面
   - 实时显示当前码率 (Mbps)
   - 显示网络延迟 (ms)
   - 显示帧率 (fps)
   - 显示连接状态
   
7. 用户可操作：
   - 切换摄像头（前/后）
   - 调整分辨率（需要重启）
   - 点击"停止共享" → StreamStop信令 → 清理资源
```

### 4.4 错误处理

| 场景 | 处理方式 |
|------|---------|
| Camera权限被拒 | 弹窗提示，回到设备列表 |
| B端离线 | 显示"设备离线"，不发送StreamStart |
| WebRTC连接失败 | 重试3次（延迟2/5/10秒），失败提示"连接失败，请重试" |
| 编码器崩溃 | 自动重启编码器，显示"视频中断"，继续尝试恢复 |
| 网络切换（4G→WiFi） | 无缝继续，不中断连接 |
| 10秒无StreamReady响应 | 超时，显示"B端未响应"，停止 |

---

## 5. B端（接收方）详细设计

### 5.1 核心模块

#### WebRTCClient
```
职责：
  - 连接到XDesk Server (WebSocket)
  - 监听StreamStart信令
  - 生成Answer，交换ICE candidates
  - 创建RTCPeerConnection
  - 添加H264视频轨道监听
  - 接收RTP媒体数据

输入：StreamStart信令 + A端的Offer
输出：H264 RTP流 → DecoderService
```

#### DecoderService
```
职责：
  - 配置MediaCodec解码器 (H264)
  - 处理H264 NAL单元
  - 输出YUV帧 (NV21或NV12格式)
  - 同步帧率（目标30fps）
  - 错误恢复（解码失败自动重启）

输入：H264 RTP数据
输出：YUV帧 → VirtualCamera帧缓冲
```

#### VirtualCamera
```
职责：
  - 在内存中维护虚拟摄像头的帧缓冲
  - 支持前后摄像头切换 (device_id: 0 或 1)
  - 提供摄像头参数查询接口 (分辨率、帧率等)
  - 提供线程安全的帧读写操作

数据结构：
  - 当前帧 (YUV, NV21/NV12)
  - 帧时间戳
  - 摄像头ID (0=后摄, 1=前摄)
  - 分辨率信息 (640x480 或 1280x720)
  - 帧率 (30 fps)
```

#### CameraInterceptor（Xposed Hook）
```
职责：
  - Hook Camera2.CameraManager.openCamera()
  - 拦截摄像头打开请求
  - 返回虚拟摄像头设备
  - Hook CameraCaptureSession回调
  - Hook Camera属性查询

关键挂钩点：
  1. CameraManager.openCamera(cameraId, callback, handler)
     → 识别是否请求设备 "0" 或 "1"
     → 重定向到虚拟设备
  
  2. CameraDevice.createCaptureSession(outputs, callbacks, handler)
     → 拦截输出Surface
     → 注入虚拟帧到应用期望的位置
  
  3. CameraManager.getCameraCharacteristics(cameraId)
     → 返回虚拟设备的属性 (支持的分辨率等)
```

### 5.2 虚拟摄像头帧注入机制

```
VirtualCamera (内存帧缓冲)
     ↓
YUV帧队列 (单帧缓冲)
     ↓
Xposed Hook 拦截的 
CameraCaptureSession.onCaptureCompleted(request, result)
     ↓
提取应用期望的输出格式
(通常是 Surface 或 ImageReader)
     ↓
将YUV帧转为应用期望的格式
(NV21 或 YUV_420_888)
     ↓
写入 Surface 或 Image 对象
     ↓
应用看到"真实"摄像头数据
```

### 5.3 前后摄像头切换

```
虚拟实现：
  - 后摄 (ID 0) 的帧来自 A 端
  - 前摄 (ID 1) 的帧也来自 A 端 (同一源)
  - 用户在B端UI上点击"切换摄像头" 
    → VirtualCamera.setDeviceId(1)
    → Hook返回device_id=1的虚拟设备
  - 应用重新openCamera(1) 
    → Hook转到虚拟设备
  - 用户体验：可以"切换"，但看到的都是A的视频
  
说明：
  这个设计的好处是对应用透明。应用认为它在使用真实摄像头，
  实际上使用的是我们注入的虚拟摄像头。
```

### 5.4 UI流程

```
1. 登录成功
2. 进入"设备列表" → 显示同账户下所有设备
3. 选择A设备 → 进入"接收摄像头"页面
4. 检查Xposed激活状态
   - 如未激活：显示"需要重启手机激活Xposed"
   - 如已激活：继续
5. 点击"开始接收" 按钮
   ↓
   - 发送"已准备接收"给A端 (StreamReady)
   - 等待A端的StreamStart和Offer
   - WebRTC连接建立
   ↓
6. 显示"正在接收"页面
   - 实时显示信号强度 (RSSI)
   - 显示网络延迟 (ms)
   - 显示丢包率 (%)
   - 显示连接状态
   
7. 用户可操作：
   - 切换前后摄像头（本地UI切换）
   - 点击"停止接收" → 断开连接 → 清理资源
```

### 5.5 Xposed Module配置

```xml
<!-- AndroidManifest.xml -->
<application>
    <meta-data
        android:name="xposedmodule"
        android:value="true" />
    <meta-data
        android:name="xposeddescription"
        android:value="Camera Share - Virtual Camera Injection" />
    <meta-data
        android:name="xposedminversion"
        android:value="54" />
    <meta-data
        android:name="xposedscope"
        android:resource="@array/xposed_scopes" />
</application>

<!-- res/values/arrays.xml -->
<array name="xposed_scopes">
    <item>android</item>  <!-- 系统Camera框架 -->
    <item>com.tencent.mm</item>  <!-- 微信 -->
    <item>com.google.android.gms</item>  <!-- Google Play Services -->
</array>
```

### 5.6 错误处理

| 场景 | 处理方式 |
|------|---------|
| Xposed未激活 | 弹窗提示"需要重启手机激活Xposed"，提供返回按钮 |
| A端离线 | 自动停止接收，显示"连接已断开" |
| 解码器故障 | 自动重启解码器，显示"视频中断"提示 |
| 应用拒绝虚拟摄像头 | 检查是否是特殊应用（需黑名单处理？），提示用户"该应用不支持" |
| 帧丢失或延迟高 | 显示警告"网络不稳定"，支持手动重连 |
| Hook注入失败 | 显示"模块激活失败，请在Xposed中检查" |

---

## 6. 服务器改动设计

### 6.1 信令消息扩展

见第3章"信令协议扩展"。

### 6.2 会话管理扩展

在 `server/src/signaling/session.rs` 中新增流会话追踪（可选）：

```rust
struct StreamSession {
    sender_id: String,
    receiver_id: String,
    stream_type: String,    // "camera"
    codec: String,
    resolution: String,
    started_at: SystemTime,
    state: StreamState,
}

enum StreamState {
    Started,      // 发送端发起
    Ready,        // 接收端已准备
    Connected,    // WebRTC连接成功
    Stopped,      // 已停止
}

impl SessionManager {
    pub async fn start_stream(...) -> Result<()> { ... }
    pub async fn stop_stream(&self, stream_id: &str) -> Result<()> { ... }
    pub async fn get_stream_state(&self, stream_id: &str) -> Option<StreamState> { ... }
}
```

### 6.3 兼容性保证

- 新消息类型使用 enum tag，不影响现有消息
- 现有客户端会忽略未知消息
- 新增流会话独立于设备/连接会话
- 数据库无需改动（流会话可选在内存中管理）

---

## 7. 项目结构

```
mobile-apps/
├── README.md
├── shared/                    # 共享代码库（可选）
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs
│       ├── signaling/
│       ├── types/
│       └── config.rs
│
├── camera-share-a/            # A端：采集方
│   ├── android/
│   │   ├── app/
│   │   │   ├── src/main/kotlin/
│   │   │   │   ├── MainActivity.kt
│   │   │   │   ├── ui/
│   │   │   │   │   ├── DeviceListScreen.kt
│   │   │   │   │   ├── ShareCameraScreen.kt
│   │   │   │   │   └── SettingsScreen.kt
│   │   │   │   ├── service/
│   │   │   │   │   ├── CameraService.kt
│   │   │   │   │   ├── EncoderService.kt
│   │   │   │   │   └── WebRTCClient.kt
│   │   │   │   ├── vm/
│   │   │   │   │   ├── DeviceListVM.kt
│   │   │   │   │   └── ShareCameraVM.kt
│   │   │   │   ├── model/
│   │   │   │   └── util/
│   │   │   └── res/
│   │   └── build.gradle.kts
│   └── README.md
│
├── camera-share-b/            # B端：接收方
│   ├── android/
│   │   ├── app/
│   │   │   ├── src/main/kotlin/
│   │   │   │   ├── MainActivity.kt
│   │   │   │   ├── ui/
│   │   │   │   │   ├── DeviceListScreen.kt
│   │   │   │   │   ├── ReceiveCameraScreen.kt
│   │   │   │   │   └── SettingsScreen.kt
│   │   │   │   ├── service/
│   │   │   │   │   ├── WebRTCClient.kt
│   │   │   │   │   ├── DecoderService.kt
│   │   │   │   │   ├── VirtualCamera.kt
│   │   │   │   │   └── XposedHook.kt
│   │   │   │   ├── vm/
│   │   │   │   ├── model/
│   │   │   │   └── util/
│   │   │   └── res/
│   │   ├── xposed_init
│   │   └── build.gradle.kts
│   └── README.md
│
└── docs/
    ├── 架构设计.md
    ├── A端实现指南.md
    ├── B端实现指南.md
    └── 信令协议.md
```

---

## 8. 技术栈

### A端

| 组件 | 选择 | 版本 | 原因 |
|------|------|------|------|
| UI框架 | Jetpack Compose | 1.6+ | 现代化，易维护 |
| Camera API | Camera2 | - | 硬编码支持 |
| 视频编码 | MediaCodec (H264) | - | 硬件加速 |
| WebRTC | libwebrtc-android | M104+ | 完整P2P实现 |
| 状态管理 | ViewModel + StateFlow | - | 配合Compose |
| WebSocket | OkHttp3 + Scarlet | - | 信令客户端 |
| 权限 | Activity Contracts | - | Android 12+现代权限API |
| 日志 | Timber | 5.1+ | 灵活日志管理 |

### B端

| 组件 | 选择 | 版本 | 原因 |
|------|------|------|------|
| UI框架 | Jetpack Compose | 1.6+ | 一致性 |
| 视频解码 | MediaCodec (H264) | - | 硬件加速 |
| WebRTC | libwebrtc-android | M104+ | 接收端 |
| Xposed框架 | Xposed API | 54+ | Hook Camera2 |
| 状态管理 | ViewModel + StateFlow | - | 配合Compose |
| WebSocket | OkHttp3 + Scarlet | - | 信令客户端 |
| 反射 | 标准反射API | - | Xposed Hook |

### 服务器

| 组件 | 改动 |
|------|------|
| 新消息类型 | Rust enum（类型安全） |
| 流会话管理 | Arc<RwLock<HashMap>>（现有模式） |

---

## 9. Android版本和兼容性

```
minSdk: 29      (Android 10)
targetSdk: 34   (Android 14)
compileSdk: 34
```

### 机型兼容性测试

| 机型 | Android版本 | A端 | B端 | 备注 |
|------|------------|-----|-----|------|
| 小米 12 | 13 | ✅ | ✅ | Xposed支持良好 |
| OPPO Reno | 13 | ✅ | ✅ | Xposed支持良好 |
| 华为 P50 | 12 | ✅ | ⚠️ | 需验证Xposed兼容性 |
| Pixel 6 | 14 | ✅ | ✅ | Stock Android |
| 低端机(Redmi 9) | 11 | ✅ | ⚠️ | 需降级分辨率，可能不支持硬解码 |

---

## 10. 性能指标

### 编码端

```
CPU占用率：< 20%（H264硬编码）
内存占用：< 150MB
帧率：30 fps
分辨率：640x480 或 1280x720
码率范围：300-1500 kbps（自适应）
```

### 解码端

```
CPU占用率：< 15%（H264硬解码）
内存占用：< 200MB
解码延迟：< 50ms（硬件）
虚拟摄像头帧缓冲：< 10MB
```

### 网络传输

```
同网络延迟：< 100ms
跨网络延迟：< 300ms（通常）
丢包率：< 1%（目标）
带宽消耗：300-1500 kbps（取决于自适应算法）
```

### 电池消耗

```
1小时持续共享：< 20% 电量消耗
（取决于屏幕亮度、分辨率等）
```

---

## 11. 测试策略

### Unit Tests

**A端**
- CameraService：摄像头列表、分辨率配置、帧数据回调
- EncoderService：编码初始化、自适应码率、边界值处理
- WebRTCClient：信令序列化、Offer/Answer流程、ICE处理

**B端**
- DecoderService：解码初始化、帧输出格式、错误恢复
- VirtualCamera：帧缓冲读写、线程安全、设备ID切换
- XposedHook：Hook注入、API拦截、参数查询返回

### Integration Tests

```
信令流程：
  ✅ StreamStart → Server → 接收端
  ✅ Offer/Answer交换
  ✅ ICE穿透成功
  ✅ 连接建立和断开

媒体传输：
  ✅ H264编码流 → WebRTC → 解码
  ✅ 帧到达虚拟摄像头
  ✅ 应用读取虚拟摄像头数据

端到端：
  ✅ 同WiFi完整流程
  ✅ 跨网络（4G <-> WiFi）
  ✅ 长时间运行稳定性 (1小时+)
```

### 性能测试

```
码率监控：初始500 kbps → 自适应变化
延迟监控：RTT < 300ms
丢包率监控：< 1%
CPU/内存监控：在指标范围内
```

---

## 12. 上线清单

### 功能完成度

- [ ] A端：摄像头采集
- [ ] A端：H264编码和自适应码率
- [ ] A端：WebRTC推送
- [ ] A端：UI完整
- [ ] B端：WebRTC接收
- [ ] B端：H264解码
- [ ] B端：虚拟摄像头帧缓冲
- [ ] B端：Xposed Hook
- [ ] B端：UI完整
- [ ] 服务器：信令扩展
- [ ] 服务器：流会话管理
- [ ] 权限处理完整

### 安全审查

- [ ] 信令消息验证device_id所有权
- [ ] WebRTC连接使用DTLS加密
- [ ] API验证JWT token有效性
- [ ] 敏感日志不输出device_id
- [ ] 应用签名检查

### 文档完整性

- [ ] 总体README
- [ ] A端实现指南
- [ ] B端实现指南
- [ ] 信令协议文档
- [ ] 故障排查指南

### 代码质量

- [ ] 代码评审通过
- [ ] 单元测试覆盖率 > 70%
- [ ] 无严重安全警告
- [ ] 无内存泄漏
- [ ] TODO/FIXME已清理

---

## 13. 发布策略

### 阶段1：内测（Week 1-2）

- 核心开发人员 + 测试团队
- 功能验证
- 性能基准测试
- Xposed兼容性验证

### 阶段2：Beta（Week 3）

- 100+用户
- 跨网络实际场景测试
- 反馈收集
- Bug修复

### 阶段3：正式发布（Week 4+）

- 全量上线
- 1% → 10% → 50% → 100% 灰度
- 关键指标监控
- 准备回滚

---

## 14. 关键风险和应对

| 风险 | 应对 |
|------|------|
| Xposed Hook兼容性差 | 提前在目标机型验证；准备备选方案 |
| 跨网络NAT穿透失败 | XDesk TURN服务器备选；支持手动转发 |
| 低端机硬编码不支持 | 降级到软编码或提示设备不支持 |
| Camera权限动态请求 | 启动前主动申请，提升成功率 |
| 解码延迟过高 | 检查硬件支持，调整缓冲策略 |

---

## 15. 后续改进空间

- 支持屏幕共享（非摄像头）
- 支持音频共享
- 支持多个B端接收同一A端（1对多）
- 支持更高分辨率（2K/4K）
- 移动端UI优化（手机小屏）
- 性能监控Dashboard

---

## 附录A：信令消息示例

### StreamStart
```json
{
  "type": "stream_start",
  "target_device_id": "device_B_xxx",
  "stream_type": "camera",
  "codec": "h264",
  "resolution": "640x480"
}
```

### StreamReady
```json
{
  "type": "stream_ready",
  "target_device_id": "device_A_xxx"
}
```

### StreamStop
```json
{
  "type": "stream_stop",
  "target_device_id": "device_B_xxx"
}
```

---

**文档完成**  
下一步：用户审查 → 编写实现计划 → 开始实现
