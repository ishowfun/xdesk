-- 用户表
CREATE TABLE IF NOT EXISTS users (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    username TEXT UNIQUE NOT NULL,
    password_hash TEXT NOT NULL,
    email TEXT UNIQUE,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP NOT NULL
);

-- 设备表
CREATE TABLE IF NOT EXISTS devices (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    device_id TEXT UNIQUE NOT NULL,
    user_id INTEGER NOT NULL,
    device_name TEXT NOT NULL,
    platform TEXT NOT NULL,
    password_hash TEXT NOT NULL,
    last_online DATETIME,
    public_key TEXT,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP NOT NULL,
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
);

-- 在线设备表
CREATE TABLE IF NOT EXISTS device_online_status (
    device_id TEXT PRIMARY KEY,
    socket_id TEXT NOT NULL,
    public_ip TEXT,
    local_ip TEXT,
    nat_type TEXT,
    last_heartbeat DATETIME DEFAULT CURRENT_TIMESTAMP NOT NULL,
    FOREIGN KEY (device_id) REFERENCES devices(device_id) ON DELETE CASCADE
);

-- 连接日志表
CREATE TABLE IF NOT EXISTS connection_logs (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    controller_device_id TEXT NOT NULL,
    agent_device_id TEXT NOT NULL,
    connection_type TEXT,
    started_at DATETIME DEFAULT CURRENT_TIMESTAMP NOT NULL,
    ended_at DATETIME,
    duration_seconds INTEGER
);

-- 索引
CREATE INDEX IF NOT EXISTS idx_devices_user_id ON devices(user_id);
CREATE INDEX IF NOT EXISTS idx_devices_device_id ON devices(device_id);
CREATE INDEX IF NOT EXISTS idx_connection_logs_controller ON connection_logs(controller_device_id);
CREATE INDEX IF NOT EXISTS idx_connection_logs_agent ON connection_logs(agent_device_id);
