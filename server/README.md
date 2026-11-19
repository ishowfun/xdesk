# XDesk Server

XDesk 的自托管服务器，提供用户认证、设备管理、WebSocket 信令和 STUN/TURN 中继服务。

## 功能特性

- ✅ 用户注册与登录（JWT 认证）
- ✅ 设备注册与管理
- ✅ WebSocket 信令服务
- ✅ STUN NAT 类型检测
- ✅ TURN 中继服务（简化版）
- ✅ SQLite 数据持久化

## 快速开始

### 前置要求

- Rust 1.75+
- SQLite 3

### 安装

```bash
cd server
cargo build --release
```

### 配置

复制并编辑配置文件：

```bash
cp config.toml config.local.toml
```

**重要：修改 `config.local.toml` 中的 `jwt_secret`！**

### 运行

```bash
cargo run --release
```

服务器将监听：
- HTTP API & WebSocket: `0.0.0.0:8080`
- STUN/TURN: `0.0.0.0:3478/UDP`

## API 文档

### 用户认证

**注册用户**
```bash
POST /api/register
Content-Type: application/json

{
  "username": "user1",
  "password": "password123",
  "email": "user1@example.com"
}

→ {"token": "eyJ...", "user_id": 1}
```

**登录**
```bash
POST /api/login
Content-Type: application/json

{
  "username": "user1",
  "password": "password123"
}

→ {"token": "eyJ...", "user_id": 1}
```

### 设备管理

**注册设备**（需要认证）
```bash
POST /api/device/register
Authorization: Bearer <token>
Content-Type: application/json

{
  "device_name": "My PC",
  "platform": "windows"
}

→ {"device_id": "123456789", "device_password": "aB3xY7kL9mN2"}
```

**验证设备**
```bash
POST /api/device/verify
Content-Type: application/json

{
  "device_id": "123456789",
  "password": "aB3xY7kL9mN2"
}

→ {"connection_token": "eyJ..."}
```

**获取设备列表**（需要认证）
```bash
GET /api/devices
Authorization: Bearer <token>

→ [{"device_id": "123456789", "device_name": "My PC", ...}]
```

### WebSocket 信令

连接到 `ws://server:8080/ws/signaling`

**注册消息**
```json
{
  "type": "register",
  "device_id": "123456789",
  "token": "eyJ...",
  "device_info": {
    "platform": "windows",
    "local_ip": "192.168.1.100",
    "nat_type": "full_cone"
  }
}
```

**Offer 消息**
```json
{
  "type": "offer",
  "target_device_id": "987654321",
  "sdp": "v=0...",
  "ice_candidates": [...]
}
```

## 测试

### 运行集成测试

```bash
# 先启动服务器
cargo run

# 在另一个终端运行测试
cargo test --test integration_test
```

### 测试 STUN 服务器

```bash
python test_stun.py
```

## 架构说明

### 统一调度器（STUN/TURN）

STUN 和 TURN 服务共享 UDP 3478 端口，通过统一调度器根据消息类型分发：
- `0x0001` (STUN Binding Request) → STUN 响应
- `0x0003` (TURN Allocate) → TURN 分配
- `0x0016` (TURN Send Indication) → TURN 转发

### 数据库结构

- `users`: 用户账号
- `devices`: 设备注册信息
- `device_online_status`: 设备在线状态
- `connection_logs`: 连接历史

## 部署建议

### 生产环境

1. 修改配置文件中的 `jwt_secret`
2. 使用 HTTPS 反向代理（如 nginx）
3. 配置防火墙规则（开放 8080/TCP 和 3478/UDP）
4. 定期备份 SQLite 数据库

### Docker 部署（未来支持）

```bash
docker build -t xdesk-server .
docker run -p 8080:8080 -p 3478:3478/udp xdesk-server
```

## 许可证

MIT License
## API 文档

### 用户认证

**注册用户**
```bash
POST /api/register
Content-Type: application/json

{
  "username": "user1",
  "password": "password123",
  "email": "user1@example.com"
}

→ {"token": "eyJ...", "user_id": 1}
```

**登录**
```bash
POST /api/login
Content-Type: application/json

{
  "username": "user1",
  "password": "password123"
}

→ {"token": "eyJ...", "user_id": 1}
```

### 设备管理

**注册设备**（需要认证）
```bash
POST /api/device/register
Authorization: Bearer <token>
Content-Type: application/json

{
  "device_name": "My PC",
  "platform": "windows"
}

→ {"device_id": "123456789", "device_password": "aB3xY7kL9mN2"}
```

**验证设备**
```bash
POST /api/device/verify
Content-Type: application/json

{
  "device_id": "123456789",
  "password": "aB3xY7kL9mN2"
}

→ {"connection_token": "eyJ..."}
```

**获取设备列表**（需要认证）
```bash
GET /api/devices
Authorization: Bearer <token>

→ [{"device_id": "123456789", "device_name": "My PC", ...}]
```

