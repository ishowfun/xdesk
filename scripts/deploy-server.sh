#!/usr/bin/env bash
# XDesk 服务端部署脚本
# 目标服务器: 8.154.33.65

set -e

# 配置
REMOTE_HOST="8.154.33.65"
REMOTE_USER="root"
REMOTE_DIR="/opt/xdesk"
SERVICE_NAME="xdesk-server"

# 颜色输出
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m'

echo -e "${GREEN}=== XDesk Server Deployment Script ===${NC}"
echo -e "Target: ${YELLOW}${REMOTE_USER}@${REMOTE_HOST}:${REMOTE_DIR}${NC}"

# 检查 SSH 连接
check_ssh() {
    echo -e "\n${YELLOW}Checking SSH connection...${NC}"
    if ssh -o ConnectTimeout=5 ${REMOTE_USER}@${REMOTE_HOST} "echo 'SSH OK'" &>/dev/null; then
        echo -e "${GREEN}✓ SSH connection successful${NC}"
    else
        echo -e "${RED}Error: Cannot connect to ${REMOTE_HOST}${NC}"
        exit 1
    fi
}

# 编译服务端
build_server() {
    echo -e "\n${YELLOW}Building server binary...${NC}"
    cd server

    # 交叉编译到 Linux (如果当前是 Windows)
    if [[ "$OSTYPE" == "msys" || "$OSTYPE" == "win32" ]]; then
        echo -e "${YELLOW}Cross-compiling for Linux x86_64...${NC}"
        cargo build --release --target x86_64-unknown-linux-gnu
        SERVER_BINARY="target/x86_64-unknown-linux-gnu/release/xdesk-server"
    else
        cargo build --release
        SERVER_BINARY="target/release/xdesk-server"
    fi

    if [ ! -f "$SERVER_BINARY" ]; then
        echo -e "${RED}Error: Server binary not found at $SERVER_BINARY${NC}"
        exit 1
    fi

    echo -e "${GREEN}✓ Server compiled successfully${NC}"
    cd ..
}

# 准备部署文件
prepare_deployment() {
    echo -e "\n${YELLOW}Preparing deployment package...${NC}"

    mkdir -p deploy
    cp server/target/*/release/xdesk-server deploy/ 2>/dev/null || cp server/target/release/xdesk-server deploy/
    cp server/config.toml deploy/

    # 创建生产配置
    cat > deploy/config.prod.toml << EOF
[server]
host = "0.0.0.0"
http_port = 25599
stun_port = 3478
turn_port = 3478
turn_tcp_port = 5349

[database]
path = "/opt/xdesk/data/xdesk.db"

[auth]
jwt_secret = "$(openssl rand -base64 32)"
jwt_expire_hours = 24
device_id_length = 9

[turn]
realm = "xdesk.production"
max_allocations = 100
allocation_lifetime_seconds = 3600

[network]
max_bitrate_mbps = 10
enable_ipv6 = false

[security]
enable_device_approval = true
max_failed_attempts = 5
ban_duration_minutes = 30
EOF

    # 创建 systemd 服务文件
    cat > deploy/xdesk-server.service << EOF
[Unit]
Description=XDesk Remote Desktop Server
After=network.target

[Service]
Type=simple
User=root
WorkingDirectory=/opt/xdesk
ExecStart=/opt/xdesk/xdesk-server
Restart=on-failure
RestartSec=5
Environment="RUST_LOG=info"

# 安全设置
NoNewPrivileges=true
PrivateTmp=true

[Install]
WantedBy=multi-user.target
EOF

    echo -e "${GREEN}✓ Deployment package prepared${NC}"
}

# 上传文件到服务器
upload_files() {
    echo -e "\n${YELLOW}Uploading files to server...${NC}"

    # 创建远程目录
    ssh ${REMOTE_USER}@${REMOTE_HOST} "mkdir -p ${REMOTE_DIR}/data"

    # 上传二进制文件
    scp deploy/xdesk-server ${REMOTE_USER}@${REMOTE_HOST}:${REMOTE_DIR}/

    # 上传配置文件（如果远程不存在）
    ssh ${REMOTE_USER}@${REMOTE_HOST} "[ ! -f ${REMOTE_DIR}/config.toml ] && exit 0 || exit 1" && \
        scp deploy/config.prod.toml ${REMOTE_USER}@${REMOTE_HOST}:${REMOTE_DIR}/config.toml || \
        echo -e "${YELLOW}Config file exists, skipping...${NC}"

    # 上传 systemd 服务文件
    scp deploy/xdesk-server.service ${REMOTE_USER}@${REMOTE_HOST}:/etc/systemd/system/

    # 设置执行权限
    ssh ${REMOTE_USER}@${REMOTE_HOST} "chmod +x ${REMOTE_DIR}/xdesk-server"

    echo -e "${GREEN}✓ Files uploaded successfully${NC}"
}

# 配置防火墙
configure_firewall() {
    echo -e "\n${YELLOW}Configuring firewall...${NC}"

    ssh ${REMOTE_USER}@${REMOTE_HOST} << 'EOF'
# 检查防火墙类型
if command -v ufw &> /dev/null; then
    # Ubuntu/Debian
    ufw allow 25599/tcp comment 'XDesk HTTP/WebSocket'
    ufw allow 3478/udp comment 'XDesk STUN/TURN'
    echo "✓ UFW rules added"
elif command -v firewall-cmd &> /dev/null; then
    # CentOS/RHEL
    firewall-cmd --permanent --add-port=25599/tcp
    firewall-cmd --permanent --add-port=3478/udp
    firewall-cmd --reload
    echo "✓ Firewalld rules added"
else
    echo "⚠ No firewall detected, skipping..."
fi
EOF

    echo -e "${GREEN}✓ Firewall configured${NC}"
}

# 启动服务
start_service() {
    echo -e "\n${YELLOW}Starting XDesk service...${NC}"

    ssh ${REMOTE_USER}@${REMOTE_HOST} << EOF
# 重新加载 systemd
systemctl daemon-reload

# 停止旧服务（如果存在）
systemctl stop ${SERVICE_NAME} 2>/dev/null || true

# 启动新服务
systemctl start ${SERVICE_NAME}

# 设置开机自启
systemctl enable ${SERVICE_NAME}

# 检查服务状态
sleep 2
systemctl status ${SERVICE_NAME} --no-pager
EOF

    echo -e "${GREEN}✓ Service started${NC}"
}

# 验证部署
verify_deployment() {
    echo -e "\n${YELLOW}Verifying deployment...${NC}"

    # 检查 HTTP 服务
    sleep 3
    if curl -s http://${REMOTE_HOST}:25599/api/health &>/dev/null; then
        echo -e "${GREEN}✓ HTTP service is running${NC}"
    else
        echo -e "${RED}⚠ HTTP service not responding${NC}"
    fi

    # 显示日志
    echo -e "\n${YELLOW}Recent logs:${NC}"
    ssh ${REMOTE_USER}@${REMOTE_HOST} "journalctl -u ${SERVICE_NAME} -n 20 --no-pager"
}

# 显示部署信息
show_info() {
    echo -e "\n${GREEN}=== Deployment Complete ===${NC}"
    echo -e "${YELLOW}Server Details:${NC}"
    echo -e "  HTTP/WebSocket: http://${REMOTE_HOST}:25599"
    echo -e "  STUN/TURN: ${REMOTE_HOST}:3478 (UDP)"
    echo -e "  Service: systemctl status ${SERVICE_NAME}"
    echo -e "  Logs: journalctl -u ${SERVICE_NAME} -f"
    echo -e "  Config: ${REMOTE_DIR}/config.toml"
    echo -e "\n${YELLOW}Next Steps:${NC}"
    echo -e "  1. Update desktop client settings to use: http://${REMOTE_HOST}:25599"
    echo -e "  2. Test connection: curl http://${REMOTE_HOST}:25599/api/health"
    echo -e "  3. Monitor logs: ssh ${REMOTE_USER}@${REMOTE_HOST} journalctl -u ${SERVICE_NAME} -f"
}

# 清理临时文件
cleanup() {
    echo -e "\n${YELLOW}Cleaning up...${NC}"
    rm -rf deploy
    echo -e "${GREEN}✓ Cleanup complete${NC}"
}

# 主流程
main() {
    check_ssh
    build_server
    prepare_deployment
    upload_files
    configure_firewall
    start_service
    verify_deployment
    show_info
    cleanup
}

# 执行部署
main "$@"
