#!/usr/bin/env bash
# XDesk 服务端远程编译部署脚本
# 在目标服务器上编译，避免交叉编译问题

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

echo -e "${GREEN}=== XDesk Server Remote Build & Deploy ===${NC}"
echo -e "Target: ${YELLOW}${REMOTE_USER}@${REMOTE_HOST}${NC}"

# 检查 SSH 连接
check_ssh() {
    echo -e "\n${YELLOW}Checking SSH connection...${NC}"
    if ssh -o ConnectTimeout=5 ${REMOTE_USER}@${REMOTE_HOST} "echo 'SSH OK'" &>/dev/null; then
        echo -e "${GREEN}✓ SSH connection successful${NC}"
    else
        echo -e "${RED}Error: Cannot connect to ${REMOTE_HOST}${NC}"
        echo -e "${YELLOW}Please check:${NC}"
        echo -e "  1. SSH key is added: ssh-copy-id ${REMOTE_USER}@${REMOTE_HOST}"
        echo -e "  2. Server is reachable: ping ${REMOTE_HOST}"
        exit 1
    fi
}

# 准备源码包
prepare_source() {
    echo -e "\n${YELLOW}Preparing source code package...${NC}"

    # 创建临时目录
    mkdir -p /tmp/xdesk-deploy

    # 打包整个 workspace（但排除不必要的文件）
    tar -czf /tmp/xdesk-deploy/workspace-source.tar.gz \
        --exclude='target' \
        --exclude='node_modules' \
        --exclude='dist' \
        --exclude='*.db' \
        --exclude='*.log' \
        --exclude='.git' \
        --exclude='desktop-client/src-tauri/target' \
        Cargo.toml \
        Cargo.lock \
        server/ \
        rust-core/

    echo -e "${GREEN}✓ Source package prepared${NC}"
}

# 上传源码到服务器
upload_source() {
    echo -e "\n${YELLOW}Uploading source code...${NC}"

    # 创建远程构建目录
    ssh ${REMOTE_USER}@${REMOTE_HOST} "mkdir -p /tmp/xdesk-build"

    # 上传源码包
    scp /tmp/xdesk-deploy/workspace-source.tar.gz ${REMOTE_USER}@${REMOTE_HOST}:/tmp/xdesk-build/

    echo -e "${GREEN}✓ Source uploaded${NC}"
}

# 在服务器上编译
remote_build() {
    echo -e "\n${YELLOW}Building on remote server...${NC}"

    ssh ${REMOTE_USER}@${REMOTE_HOST} << 'REMOTE_SCRIPT'
set -e

cd /tmp/xdesk-build

# 解压源码
tar -xzf workspace-source.tar.gz

# 修改 Cargo.toml，移除 desktop-client 成员
sed -i '/desktop-client/d' Cargo.toml

# 检查 Rust 工具链状态，如果损坏则重装
if command -v rustup &> /dev/null; then
    if ! rustc -vV &> /dev/null; then
        echo "Rust toolchain corrupted, reinstalling..."
        rustup self uninstall -y 2>/dev/null || true
        curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
        source "$HOME/.cargo/env"
    fi
else
    echo "Installing Rust..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    source "$HOME/.cargo/env"
fi

# 加载 cargo 环境
source "$HOME/.cargo/env" 2>/dev/null || true

# 只编译 server（指定 package）
echo "Compiling server (this may take a few minutes)..."
cargo build --release -p xdesk-server

echo "✓ Build complete"
REMOTE_SCRIPT

    echo -e "${GREEN}✓ Remote build successful${NC}"
}

# 部署二进制文件
deploy_binary() {
    echo -e "\n${YELLOW}Deploying binary...${NC}"

    ssh ${REMOTE_USER}@${REMOTE_HOST} << EOF
set -e

# 创建应用目录
mkdir -p ${REMOTE_DIR}/data

# 停止旧服务
systemctl stop ${SERVICE_NAME} 2>/dev/null || true

# 复制二进制文件（workspace 编译后在 target/release 根目录）
cp /tmp/xdesk-build/target/release/xdesk-server ${REMOTE_DIR}/
chmod +x ${REMOTE_DIR}/xdesk-server

# 复制配置文件（如果不存在）
if [ ! -f ${REMOTE_DIR}/config.toml ]; then
    cp /tmp/xdesk-build/server/config.toml ${REMOTE_DIR}/
    # 生成随机 JWT secret
    JWT_SECRET=\$(openssl rand -base64 32)
    sed -i "s|jwt_secret = .*|jwt_secret = \"\$JWT_SECRET\"|" ${REMOTE_DIR}/config.toml
    sed -i "s|path = .*|path = \"${REMOTE_DIR}/data/xdesk.db\"|" ${REMOTE_DIR}/config.toml
    echo "✓ Config file created"
else
    echo "⚠ Config file exists, skipping..."
fi

echo "✓ Binary deployed"
EOF

    echo -e "${GREEN}✓ Deployment complete${NC}"
}

# 创建 systemd 服务
create_service() {
    echo -e "\n${YELLOW}Creating systemd service...${NC}"

    ssh ${REMOTE_USER}@${REMOTE_HOST} << 'EOF'
cat > /etc/systemd/system/xdesk-server.service << 'SERVICE'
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
SERVICE

systemctl daemon-reload
echo "✓ Service file created"
EOF

    echo -e "${GREEN}✓ Systemd service created${NC}"
}

# 配置防火墙
configure_firewall() {
    echo -e "\n${YELLOW}Configuring firewall...${NC}"

    ssh ${REMOTE_USER}@${REMOTE_HOST} << 'EOF'
# 检查防火墙类型
if command -v ufw &> /dev/null; then
    ufw allow 25599/tcp comment 'XDesk HTTP/WebSocket' 2>/dev/null || true
    ufw allow 3478/udp comment 'XDesk STUN/TURN' 2>/dev/null || true
    echo "✓ UFW rules configured"
elif command -v firewall-cmd &> /dev/null; then
    firewall-cmd --permanent --add-port=25599/tcp 2>/dev/null || true
    firewall-cmd --permanent --add-port=3478/udp 2>/dev/null || true
    firewall-cmd --reload 2>/dev/null || true
    echo "✓ Firewalld rules configured"
else
    echo "⚠ No firewall detected"
fi
EOF

    echo -e "${GREEN}✓ Firewall configured${NC}"
}

# 启动服务
start_service() {
    echo -e "\n${YELLOW}Starting service...${NC}"

    ssh ${REMOTE_USER}@${REMOTE_HOST} << EOF
systemctl enable ${SERVICE_NAME}
systemctl start ${SERVICE_NAME}

sleep 2
systemctl status ${SERVICE_NAME} --no-pager
EOF

    echo -e "${GREEN}✓ Service started${NC}"
}

# 验证部署
verify_deployment() {
    echo -e "\n${YELLOW}Verifying deployment...${NC}"

    sleep 3

    # 检查 HTTP 健康端点
    if curl -s -m 5 http://${REMOTE_HOST}:25599/api/health | grep -q "ok" 2>/dev/null; then
        echo -e "${GREEN}✓ HTTP service is healthy${NC}"
    else
        echo -e "${YELLOW}⚠ HTTP service not responding yet (may still be starting)${NC}"
    fi

    # 显示最近日志
    echo -e "\n${YELLOW}Recent logs:${NC}"
    ssh ${REMOTE_USER}@${REMOTE_HOST} "journalctl -u ${SERVICE_NAME} -n 15 --no-pager"
}

# 清理
cleanup() {
    echo -e "\n${YELLOW}Cleaning up...${NC}"

    # 清理本地临时文件
    rm -rf /tmp/xdesk-deploy

    # 清理远程构建目录（可选，保留以便调试）
    # ssh ${REMOTE_USER}@${REMOTE_HOST} "rm -rf /tmp/xdesk-build"

    echo -e "${GREEN}✓ Cleanup complete${NC}"
}

# 显示部署信息
show_info() {
    echo -e "\n${GREEN}=== Deployment Complete ===${NC}"
    echo -e "${YELLOW}Server Endpoints:${NC}"
    echo -e "  HTTP/WebSocket: http://${REMOTE_HOST}:25599"
    echo -e "  Health Check: http://${REMOTE_HOST}:25599/api/health"
    echo -e "  STUN/TURN: ${REMOTE_HOST}:3478 (UDP)"
    echo -e "\n${YELLOW}Management Commands:${NC}"
    echo -e "  Status: ssh ${REMOTE_USER}@${REMOTE_HOST} systemctl status ${SERVICE_NAME}"
    echo -e "  Logs: ssh ${REMOTE_USER}@${REMOTE_HOST} journalctl -u ${SERVICE_NAME} -f"
    echo -e "  Restart: ssh ${REMOTE_USER}@${REMOTE_HOST} systemctl restart ${SERVICE_NAME}"
    echo -e "  Config: ssh ${REMOTE_USER}@${REMOTE_HOST} nano ${REMOTE_DIR}/config.toml"
    echo -e "\n${YELLOW}Client Configuration:${NC}"
    echo -e "  Update desktop client settings to: http://${REMOTE_HOST}:25599"
}

# 主流程
main() {
    check_ssh
    prepare_source
    upload_source
    remote_build
    deploy_binary
    create_service
    configure_firewall
    start_service
    verify_deployment
    cleanup
    show_info
}

# 执行部署
main "$@"
