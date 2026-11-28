# Android Camera Sharing - 开发指南

## ✅ 已完成

### 后端（Server）
- ✅ **Task 1**: 信令消息类型扩展（StreamStart/Stop/Ready）
- ✅ **Task 2**: WebSocket 消息处理逻辑
- ✅ **Task 3**: Android 项目初始化

### 设计文档
- ✅ 完整的系统架构设计：`docs/superpowers/specs/2026-11-28-android-camera-sharing-design.md`
- ✅ 详细的 17-task 实现计划：`docs/superpowers/plans/2026-11-28-android-camera-sharing-implementation.md`

### 项目骨架
- ✅ Camera Share A（采集端）：`mobile-apps/camera-share-a/android/`
- ✅ Camera Share B（接收端）：`mobile-apps/camera-share-b/android/`

---

## 🚀 开始开发

### Step 1: 在 Android Studio 中打开项目

```bash
# 打开采集端
1. 启动 Android Studio
2. File → Open
3. 选择 mobile-apps/camera-share-a/android
4. 等待 Gradle 同步完成

# 打开接收端
5. File → Open in New Window
6. 选择 mobile-apps/camera-share-b/android
7. 等待 Gradle 同步完成
```

### Step 2: 按照计划逐步实现

从实现计划文档中选择下一个 Task：

**📋 实现计划文件**: `docs/superpowers/plans/2026-11-28-android-camera-sharing-implementation.md`

#### Phase 3: A端（采集方）
- **Task 4**: CameraService（Camera2采集）
  - 文件：`mobile-apps/camera-share-a/android/app/src/main/kotlin/com/xdesk/camerashare/a/service/CameraService.kt`
  - 完整代码在计划文档的 Task 4 中

- **Task 5**: EncoderService（H264硬编码）
  - 文件：`mobile-apps/camera-share-a/android/app/src/main/kotlin/com/xdesk/camerashare/a/service/EncoderService.kt`
  - 完整代码在计划文档的 Task 5 中

- **Task 6-8**: WebRTCClient、ViewModel、UI
  - 参考计划文档逐个实现

#### Phase 4: B端（接收方）
- **Task 9-13**: DecoderService、VirtualCamera、XposedHook、ViewModel、UI
  - 参考计划文档逐个实现

---

## 💡 快速参考

### 项目结构

```
mobile-apps/
├── camera-share-a/              # A端：采集方
│   └── android/
│       ├── build.gradle.kts
│       ├── settings.gradle.kts
│       └── app/
│           ├── build.gradle.kts
│           └── src/main/
│               ├── kotlin/com/xdesk/camerashare/a/
│               │   ├── MainActivity.kt
│               │   ├── ui/
│               │   ├── service/
│               │   ├── vm/
│               │   ├── model/
│               │   └── util/
│               ├── res/
│               │   ├── layout/
│               │   ├── values/
│               │   └── drawable/
│               └── AndroidManifest.xml
│
├── camera-share-b/              # B端：接收方
│   └── android/                 # 结构同 A端，增加 Xposed 配置
│       └── ...
│
└── docs/                        # 文档
    ├── 架构设计.md
    └── ...
```

### 核心类清单

**A端**
- `CameraService`: Camera2采集、分辨率管理
- `EncoderService`: MediaCodec H264编码、自适应码率
- `WebRTCClient`: WebRTC连接、信令处理
- `ShareCameraViewModel`: 状态管理
- UI 组件：DeviceListScreen、ShareCameraScreen

**B端**
- `WebRTCClient`: 接收 WebRTC 流
- `DecoderService`: MediaCodec H264解码
- `VirtualCamera`: 虚拟摄像头帧缓冲
- `CameraInterceptor`: Xposed Hook 拦截 Camera API
- `ReceiveCameraViewModel`: 状态管理
- UI 组件：DeviceListScreen、ReceiveCameraScreen

---

## 📝 实现步骤（按顺序）

### 第1阶段：A端采集逻辑
1. **Task 4**: 实现 CameraService
   - 编写单元测试
   - 实现 Camera2 采集
   - 测试摄像头列表、分辨率切换

2. **Task 5**: 实现 EncoderService
   - 编写单元测试
   - 实现 H264 硬编码
   - 实现自适应码率算法

3. **Task 6**: 实现 WebRTCClient（A端）
   - 信令连接到 XDesk Server
   - 生成 Offer、处理 Answer
   - 推送编码后的视频流

4. **Task 7-8**: 状态管理和 UI
   - 创建 ViewModel
   - 创建 Compose UI 界面

### 第2阶段：B端接收逻辑
1. **Task 9**: 实现 DecoderService
   - H264 硬解码

2. **Task 10**: 实现 VirtualCamera
   - 帧缓冲管理
   - 线程安全的读写

3. **Task 11**: 实现 CameraInterceptor
   - Xposed Hook Camera2 API
   - 注入虚拟摄像头帧

4. **Task 12-13**: 状态管理和 UI

### 第3阶段：集成和测试
- Task 14-17: 集成测试、跨网络测试、性能优化

---

## 🔄 Git 工作流

当前分支：`feat/android-camera-sharing`

每个 Task 完成后：
```bash
git add <files>
git commit -m "feat(app): <描述>"
```

所有 Task 完成后，合并回 main：
```bash
git checkout main
git merge feat/android-camera-sharing
git push
```

---

## 📚 参考文件

| 文件 | 用途 |
|------|------|
| `docs/superpowers/specs/2026-11-28-android-camera-sharing-design.md` | 完整的设计文档，包含所有架构、模块设计、协议定义 |
| `docs/superpowers/plans/2026-11-28-android-camera-sharing-implementation.md` | 17-task 实现计划，每个 Task 包含完整的代码示例 |
| `server/src/signaling/message.rs` | 新增的信令消息类型 |
| `server/src/signaling/websocket.rs` | 信令消息处理逻辑 |

---

## ⚙️ 开发环境要求

- Android Studio Giraffe (2022.3.1) 或更新
- JDK 17+
- Android SDK 34
- Gradle 8.1+
- Kotlin 1.9+

---

## 🧪 测试清单

在每个 Task 完成后运行：

```bash
# 编译检查
./gradlew clean build

# 单元测试
./gradlew testDebugUnitTest

# 集成测试
./gradlew connectedAndroidTest
```

---

## 🎯 下一步

1. 打开 Android Studio，导入两个项目
2. 验证 Gradle 同步成功
3. 按照计划文档，从 **Task 4: CameraService** 开始实现
4. 每个 Task 完成后进行本地测试和 Git 提交

---

## 💬 常见问题

### Q: 如何在两个项目中切换？
A: 在 Android Studio 中：
- 打开两个项目窗口（File → Open in New Window）
- 或使用项目导航器切换

### Q: Gradle 同步失败？
A: 
- 检查 SDK 版本是否正确（compileSdk=34）
- 清除 Gradle 缓存：`./gradlew clean`
- 检查网络连接

### Q: 如何测试 Xposed Hook（B端）？
A:
- 需要在 root + Xposed 框架的设备/模拟器上测试
- 参考设计文档第5章 B端详细设计

---

**开始开发吧！祝你好运！🚀**
