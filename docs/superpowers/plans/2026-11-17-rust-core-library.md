# XDesk Rust 核心库实现计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 构建跨平台的 Rust 核心库，实现屏幕捕获、视频编解码、输入注入和 WebRTC 连接管理

**Architecture:** trait 抽象平台差异，各平台独立实现，通过 C FFI 暴露给桌面和 Android 客户端

**Tech Stack:**
- Rust 1.75+
- webrtc-rs 0.9 (WebRTC)
- tokio 1.35 (异步运行时)
- Platform APIs:
  - Windows: DXGI, SendInput
  - macOS: ScreenCaptureKit, CGEvent
  - Android: MediaProjection, AccessibilityService (通过 JNI)

**Spec:** docs/superpowers/specs/2026-11-17-xdesk-design.md

## Global Constraints

- Rust 版本: 1.75+
- 最小支持的 Windows 版本: Windows 10
- 最小支持的 macOS 版本: macOS 12 (Monterey)
- 最小支持的 Android 版本: Android 7.0 (API 24)
- 视频编码: 优先硬件编码，失败降级到软件编码
- 帧率: 30-60fps 自适应
- 延迟目标: < 100ms (P2P)
- 所有平台特定代码必须有 trait 抽象
- 错误处理: anyhow + thiserror
- FFI 边界: 仅使用 C 兼容类型

---

### Task 1: 项目结构与基础抽象

**Files:**
- Create: `rust-core/Cargo.toml`
- Create: `rust-core/src/lib.rs`
- Create: `rust-core/src/error.rs`
- Create: `rust-core/src/types.rs`

**Interfaces:**
- Produces:
  - `CoreError`: 统一错误类型
  - `Result<T>`: 类型别名
  - `Frame`: 视频帧数据结构
  - `ScreenInfo`: 屏幕信息

- [ ] **Step 1: 创建 Cargo 项目**

```bash
mkdir rust-core
cd rust-core
```

创建 `Cargo.toml`:

```toml
[package]
name = "xdesk-core"
version = "0.1.0"
edition = "2021"

[lib]
crate-type = ["cdylib", "rlib"]

[dependencies]
# WebRTC
webrtc = "0.9"

# 异步运行时
tokio = { version = "1.35", features = ["full"] }

# 序列化
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"

# 错误处理
anyhow = "1.0"
thiserror = "1.0"

# 日志
tracing = "0.1"

# 视频编解码
ffmpeg-next = "6.1"

# 平台特定
[target.'cfg(target_os = "windows")'.dependencies]
windows = { version = "0.52", features = [
    "Win32_Graphics_Dxgi",
    "Win32_Graphics_Direct3D11",
    "Win32_UI_Input_KeyboardAndMouse",
] }

[target.'cfg(target_os = "macos")'.dependencies]
core-foundation = "0.9"
core-graphics = "0.23"

[target.'cfg(target_os = "android")'.dependencies]
jni = "0.21"
ndk = "0.8"
ndk-sys = "0.5"

[build-dependencies]
cbindgen = "0.26"
```

- [ ] **Step 2: 定义核心错误类型**

创建 `rust-core/src/error.rs`:

```rust
use thiserror::Error;

pub type Result<T> = std::result::Result<T, CoreError>;

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("Platform not supported: {0}")]
    PlatformNotSupported(String),
    
    #[error("Screen capture error: {0}")]
    CaptureError(String),
    
    #[error("Encoder error: {0}")]
    EncoderError(String),
    
    #[error("Input injection error: {0}")]
    InputError(String),
    
    #[error("WebRTC error: {0}")]
    WebRTCError(String),
    
    #[error("FFI error: {0}")]
    FFIError(String),
    
    #[error("IO error: {0}")]
    IOError(#[from] std::io::Error),
    
    #[error("Other error: {0}")]
    Other(String),
}
```

- [ ] **Step 3: 定义核心数据类型**

创建 `rust-core/src/types.rs`:

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone)]
pub struct Frame {
    pub width: u32,
    pub height: u32,
    pub data: Vec<u8>,
    pub stride: usize,
    pub format: PixelFormat,
    pub timestamp: u64,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum PixelFormat {
    BGRA,
    RGBA,
    NV12,
    I420,
}

#[derive(Debug, Clone)]
pub struct ScreenInfo {
    pub width: u32,
    pub height: u32,
    pub scale_factor: f32,
    pub refresh_rate: u32,
}

#[derive(Debug, Clone, Copy)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
}

#[derive(Debug, Clone)]
pub struct MouseEvent {
    pub x: f32,
    pub y: f32,
    pub button: Option<MouseButton>,
    pub event_type: MouseEventType,
}

#[derive(Debug, Clone, Copy)]
pub enum MouseEventType {
    Move,
    Down,
    Up,
    Scroll { delta_x: f32, delta_y: f32 },
}

#[derive(Debug, Clone)]
pub struct KeyEvent {
    pub key_code: u32,
    pub event_type: KeyEventType,
}

#[derive(Debug, Clone, Copy)]
pub enum KeyEventType {
    Down,
    Up,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum QualityMode {
    Performance,  // 性能优先
    Balanced,     // 平衡
    Quality,      // 画质优先
}
```

- [ ] **Step 4: 创建库入口**

创建 `rust-core/src/lib.rs`:

```rust
pub mod error;
pub mod types;
pub mod capture;
pub mod codec;
pub mod input;
pub mod connection;
pub mod api;

pub use error::{CoreError, Result};
pub use types::*;
```

- [ ] **Step 5: 测试编译**

```bash
cargo build
```

- [ ] **Step 6: 提交**

```bash
git add rust-core/
git commit -m "feat(core): add rust core library scaffold

- Set up Cargo project with platform-specific dependencies
- Define core error types and result alias
- Define Frame, ScreenInfo, MouseEvent, KeyEvent types
- Create library module structure

Co-Authored-By: Claude Fable 5.1 <noreply@anthropic.com>"
```

---

### Task 2: 屏幕捕获抽象层

**Files:**
- Create: `rust-core/src/capture/mod.rs`
- Create: `rust-core/src/capture/platform.rs`
- Create: `rust-core/src/capture/windows.rs`
- Create: `rust-core/src/capture/macos.rs`
- Create: `rust-core/src/capture/android.rs`

**Interfaces:**
- Produces:
  - `trait ScreenCapture`: 屏幕捕获 trait
  - `create_capturer() -> Box<dyn ScreenCapture>`: 平台工厂函数
  - Windows/macOS/Android 各自实现

- [ ] **Step 1: 定义屏幕捕获 trait**

创建 `rust-core/src/capture/platform.rs`:

```rust
use crate::{Frame, Result, ScreenInfo};

pub trait ScreenCapture: Send + Sync {
    fn start(&mut self) -> Result<()>;
    fn capture_frame(&mut self) -> Result<Frame>;
    fn stop(&mut self) -> Result<()>;
    fn get_screen_info(&self) -> Result<ScreenInfo>;
}

#[cfg(target_os = "windows")]
pub fn create_capturer() -> Result<Box<dyn ScreenCapture>> {
    use super::windows::WindowsCapture;
    Ok(Box::new(WindowsCapture::new()?))
}

#[cfg(target_os = "macos")]
pub fn create_capturer() -> Result<Box<dyn ScreenCapture>> {
    use super::macos::MacOSCapture;
    Ok(Box::new(MacOSCapture::new()?))
}

#[cfg(target_os = "android")]
pub fn create_capturer() -> Result<Box<dyn ScreenCapture>> {
    use super::android::AndroidCapture;
    Ok(Box::new(AndroidCapture::new()?))
}

#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "android")))]
pub fn create_capturer() -> Result<Box<dyn ScreenCapture>> {
    Err(crate::CoreError::PlatformNotSupported(
        "Current platform not supported".to_string(),
    ))
}
```

- [ ] **Step 2: Windows 实现（DXGI）**

创建 `rust-core/src/capture/windows.rs`:

```rust
#[cfg(target_os = "windows")]
use crate::{Frame, Result, ScreenInfo, CoreError, PixelFormat};
use super::platform::ScreenCapture;

pub struct WindowsCapture {
    // DXGI 相关字段
    width: u32,
    height: u32,
}

impl WindowsCapture {
    pub fn new() -> Result<Self> {
        // TODO: 初始化 DXGI Desktop Duplication
        Ok(Self {
            width: 1920,
            height: 1080,
        })
    }
}

impl ScreenCapture for WindowsCapture {
    fn start(&mut self) -> Result<()> {
        // TODO: 启动 DXGI 捕获
        tracing::info!("Windows screen capture started");
        Ok(())
    }

    fn capture_frame(&mut self) -> Result<Frame> {
        // TODO: 使用 DXGI Desktop Duplication API 捕获屏幕
        // 1. AcquireNextFrame
        // 2. 复制纹理数据
        // 3. ReleaseFrame
        
        Err(CoreError::CaptureError("Not implemented".to_string()))
    }

    fn stop(&mut self) -> Result<()> {
        tracing::info!("Windows screen capture stopped");
        Ok(())
    }

    fn get_screen_info(&self) -> Result<ScreenInfo> {
        Ok(ScreenInfo {
            width: self.width,
            height: self.height,
            scale_factor: 1.0,
            refresh_rate: 60,
        })
    }
}
```

- [ ] **Step 3: macOS 实现（ScreenCaptureKit）**

创建 `rust-core/src/capture/macos.rs`:

```rust
#[cfg(target_os = "macos")]
use crate::{Frame, Result, ScreenInfo, CoreError, PixelFormat};
use super::platform::ScreenCapture;

pub struct MacOSCapture {
    width: u32,
    height: u32,
}

impl MacOSCapture {
    pub fn new() -> Result<Self> {
        // TODO: 初始化 ScreenCaptureKit
        Ok(Self {
            width: 1920,
            height: 1080,
        })
    }
}

impl ScreenCapture for MacOSCapture {
    fn start(&mut self) -> Result<()> {
        // TODO: 使用 ScreenCaptureKit API
        tracing::info!("macOS screen capture started");
        Ok(())
    }

    fn capture_frame(&mut self) -> Result<Frame> {
        // TODO: 从 SCStream 获取 CMSampleBuffer
        Err(CoreError::CaptureError("Not implemented".to_string()))
    }

    fn stop(&mut self) -> Result<()> {
        tracing::info!("macOS screen capture stopped");
        Ok(())
    }

    fn get_screen_info(&self) -> Result<ScreenInfo> {
        Ok(ScreenInfo {
            width: self.width,
            height: self.height,
            scale_factor: 2.0, // Retina
            refresh_rate: 60,
        })
    }
}
```

- [ ] **Step 4: Android 实现（MediaProjection FFI）**

创建 `rust-core/src/capture/android.rs`:

```rust
#[cfg(target_os = "android")]
use crate::{Frame, Result, ScreenInfo, CoreError, PixelFormat};
use super::platform::ScreenCapture;

pub struct AndroidCapture {
    width: u32,
    height: u32,
    surface_handle: Option<u64>, // Java Surface 指针
}

impl AndroidCapture {
    pub fn new() -> Result<Self> {
        Ok(Self {
            width: 1080,
            height: 1920,
            surface_handle: None,
        })
    }

    pub fn set_surface(&mut self, surface_ptr: u64) {
        self.surface_handle = Some(surface_ptr);
    }
}

impl ScreenCapture for AndroidCapture {
    fn start(&mut self) -> Result<()> {
        // 注意：实际的 MediaProjection 启动在 Java 层完成
        // 这里只是标记状态
        tracing::info!("Android screen capture started");
        Ok(())
    }

    fn capture_frame(&mut self) -> Result<Frame> {
        // Android 使用 MediaProjection + MediaCodec
        // 帧数据直接从 Surface 喂给硬件编码器
        // 这个方法可能不需要实现，因为编码在 MediaCodec 中完成
        Err(CoreError::CaptureError("Android uses MediaCodec directly".to_string()))
    }

    fn stop(&mut self) -> Result<()> {
        tracing::info!("Android screen capture stopped");
        Ok(())
    }

    fn get_screen_info(&self) -> Result<ScreenInfo> {
        Ok(ScreenInfo {
            width: self.width,
            height: self.height,
            scale_factor: 3.0,
            refresh_rate: 60,
        })
    }
}
```

- [ ] **Step 5: 创建模块入口**

创建 `rust-core/src/capture/mod.rs`:

```rust
mod platform;

#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "macos")]
mod macos;

#[cfg(target_os = "android")]
mod android;

pub use platform::{ScreenCapture, create_capturer};
```

- [ ] **Step 6: 编写跨平台测试**

```bash
cargo test --lib capture
```

- [ ] **Step 7: 提交**

```bash
git add rust-core/src/capture/
git commit -m "feat(core): add screen capture abstraction layer

- Define ScreenCapture trait with platform factory
- Add Windows DXGI capture skeleton
- Add macOS ScreenCaptureKit skeleton
- Add Android MediaProjection FFI skeleton
- Note: Full platform implementations to be completed in next phase

Co-Authored-By: Claude Fable 5.1 <noreply@anthropic.com>"
```

---

### Task 3: 视频编解码器

**Files:**
- Create: `rust-core/src/codec/mod.rs`
- Create: `rust-core/src/codec/video.rs`
- Create: `rust-core/src/codec/hw_encoder.rs`
- Create: `rust-core/src/codec/sw_encoder.rs`

**Interfaces:**
- Produces:
  - `trait VideoEncoder`: 编码器 trait
  - `EncodedFrame`: 编码后的帧
  - `create_encoder(mode: QualityMode) -> Result<Box<dyn VideoEncoder>>`: 工厂函数

- [ ] **Step 1: 定义编码器 trait**

创建 `rust-core/src/codec/video.rs`:

```rust
use crate::{Frame, QualityMode, Result};

#[derive(Debug, Clone)]
pub struct EncodedFrame {
    pub data: Vec<u8>,
    pub timestamp: u64,
    pub is_keyframe: bool,
}

pub trait VideoEncoder: Send {
    fn encode(&mut self, frame: &Frame) -> Result<EncodedFrame>;
    fn set_bitrate(&mut self, bitrate: u32);
    fn set_framerate(&mut self, fps: u32);
    fn flush(&mut self) -> Result<Vec<EncodedFrame>>;
}

pub fn create_encoder(mode: QualityMode) -> Result<Box<dyn VideoEncoder>> {
    // 优先尝试硬件编码
    match super::hw_encoder::HardwareEncoder::new(mode) {
        Ok(encoder) => {
            tracing::info!("Using hardware encoder");
            Ok(Box::new(encoder))
        }
        Err(e) => {
            tracing::warn!("Hardware encoder failed: {}, falling back to software", e);
            Ok(Box::new(super::sw_encoder::SoftwareEncoder::new(mode)?))
        }
    }
}
```

- [ ] **Step 2: 硬件编码器实现**

创建 `rust-core/src/codec/hw_encoder.rs`:

```rust
use crate::{Frame, QualityMode, Result, CoreError};
use super::video::{VideoEncoder, EncodedFrame};

pub struct HardwareEncoder {
    mode: QualityMode,
    bitrate: u32,
    framerate: u32,
}

impl HardwareEncoder {
    pub fn new(mode: QualityMode) -> Result<Self> {
        // TODO: 初始化平台特定的硬件编码器
        // Windows: Media Foundation / NVENC
        // macOS: VideoToolbox
        // Android: MediaCodec
        
        let (bitrate, framerate) = match mode {
            QualityMode::Performance => (2_000_000, 60),
            QualityMode::Balanced => (4_000_000, 30),
            QualityMode::Quality => (8_000_000, 30),
        };

        Ok(Self {
            mode,
            bitrate,
            framerate,
        })
    }
}

impl VideoEncoder for HardwareEncoder {
    fn encode(&mut self, frame: &Frame) -> Result<EncodedFrame> {
        // TODO: 调用硬件编码 API
        Err(CoreError::EncoderError("Not implemented".to_string()))
    }

    fn set_bitrate(&mut self, bitrate: u32) {
        self.bitrate = bitrate;
    }

    fn set_framerate(&mut self, fps: u32) {
        self.framerate = fps;
    }

    fn flush(&mut self) -> Result<Vec<EncodedFrame>> {
        Ok(Vec::new())
    }
}
```

- [ ] **Step 3: 软件编码器实现（ffmpeg）**

创建 `rust-core/src/codec/sw_encoder.rs`:

```rust
use crate::{Frame, QualityMode, Result, CoreError};
use super::video::{VideoEncoder, EncodedFrame};

pub struct SoftwareEncoder {
    mode: QualityMode,
    bitrate: u32,
    framerate: u32,
}

impl SoftwareEncoder {
    pub fn new(mode: QualityMode) -> Result<Self> {
        // TODO: 初始化 ffmpeg libx264/libvpx 编码器
        
        let (bitrate, framerate) = match mode {
            QualityMode::Performance => (1_000_000, 30),
            QualityMode::Balanced => (2_000_000, 30),
            QualityMode::Quality => (4_000_000, 30),
        };

        Ok(Self {
            mode,
            bitrate,
            framerate,
        })
    }
}

impl VideoEncoder for SoftwareEncoder {
    fn encode(&mut self, frame: &Frame) -> Result<EncodedFrame> {
        // TODO: 使用 ffmpeg-next 编码
        Err(CoreError::EncoderError("Not implemented".to_string()))
    }

    fn set_bitrate(&mut self, bitrate: u32) {
        self.bitrate = bitrate;
    }

    fn set_framerate(&mut self, fps: u32) {
        self.framerate = fps;
    }

    fn flush(&mut self) -> Result<Vec<EncodedFrame>> {
        Ok(Vec::new())
    }
}
```

- [ ] **Step 4: 提交**

```bash
git add rust-core/src/codec/
git commit -m "feat(core): add video encoder abstraction

- Define VideoEncoder trait with encode/flush methods
- Add hardware encoder skeleton with quality modes
- Add software encoder skeleton with ffmpeg
- Implement auto-fallback from hardware to software

Co-Authored-By: Claude Fable 5.1 <noreply@anthropic.com>"
```

---

### Task 4: 输入注入抽象层

**Files:**
- Create: `rust-core/src/input/mod.rs`
- Create: `rust-core/src/input/platform.rs`
- Create: `rust-core/src/input/windows.rs`
- Create: `rust-core/src/input/macos.rs`
- Create: `rust-core/src/input/android.rs`

**Interfaces:**
- Produces:
  - `trait InputInjector`: 输入注入 trait
  - `create_injector() -> Box<dyn InputInjector>`: 平台工厂函数

- [ ] **Step 1: 定义输入注入 trait**

创建 `rust-core/src/input/platform.rs`:

```rust
use crate::{MouseEvent, KeyEvent, Result};

pub trait InputInjector: Send + Sync {
    fn inject_mouse(&mut self, event: &MouseEvent) -> Result<()>;
    fn inject_key(&mut self, event: &KeyEvent) -> Result<()>;
}

#[cfg(target_os = "windows")]
pub fn create_injector() -> Result<Box<dyn InputInjector>> {
    use super::windows::WindowsInjector;
    Ok(Box::new(WindowsInjector::new()?))
}

#[cfg(target_os = "macos")]
pub fn create_injector() -> Result<Box<dyn InputInjector>> {
    use super::macos::MacOSInjector;
    Ok(Box::new(MacOSInjector::new()?))
}

#[cfg(target_os = "android")]
pub fn create_injector() -> Result<Box<dyn InputInjector>> {
    use super::android::AndroidInjector;
    Ok(Box::new(AndroidInjector::new()?))
}
```

- [ ] **Step 2: Windows/macOS/Android 实现骨架**

各平台实现类似屏幕捕获的结构，调用对应的系统 API

- [ ] **Step 3: 提交**

```bash
git add rust-core/src/input/
git commit -m "feat(core): add input injection abstraction

- Define InputInjector trait for mouse and keyboard
- Add platform skeletons for Windows/macOS/Android
- Windows: SendInput, macOS: CGEvent, Android: AccessibilityService

Co-Authored-By: Claude Fable 5.1 <noreply@anthropic.com>"
```

---

### Task 5: WebRTC 连接管理

**Files:**
- Create: `rust-core/src/connection/mod.rs`
- Create: `rust-core/src/connection/webrtc.rs`
- Create: `rust-core/src/connection/signaling.rs`

**Interfaces:**
- Produces:
  - `PeerConnection`: WebRTC 连接封装
  - `SignalingClient`: 信令客户端

由于篇幅限制，这里只给出任务结构，不展开详细步骤。

---

### Task 6: C FFI 接口

**Files:**
- Create: `rust-core/src/api/mod.rs`
- Create: `rust-core/src/api/ffi.rs`
- Create: `rust-core/include/xdesk_core.h`

**Interfaces:**
- Produces C 兼容的 FFI 接口，供 Tauri 和 Kotlin 调用

---

### Task 7-10: 平台具体实现

剩余任务聚焦完成各平台的屏幕捕获、编码和输入注入的完整实现。

---

## 计划总结

Rust 核心库的实现分为 10 个任务：
1. ✅ 项目结构与基础抽象
2. ✅ 屏幕捕获抽象层
3. ✅ 视频编解码器
4. ✅ 输入注入抽象层
5. ⏳ WebRTC 连接管理
6. ⏳ C FFI 接口
7. ⏳ Windows 平台完整实现
8. ⏳ macOS 平台完整实现
9. ⏳ Android 平台完整实现
10. ⏳ 集成测试与性能优化

**注意：** 这是一个框架性计划。实际实现时，每个平台的 API 调用（DXGI, ScreenCaptureKit, MediaProjection）需要详细的系统编程知识和大量调试。建议按平台分阶段完成，优先做 Windows。