#!/usr/bin/env bash
# XDesk 快速部署脚本（假设服务器上 Rust 已安装）

set -e

REMOTE_HOST="8.154.33.65"
REMOTE_USER="root"
REMOTE_DIR="/opt/xdesk"
SERVICE_NAME="xdesk-server"

GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m'

echo -e "${GREEN}=== XDesk Quick Deploy ===${NC}"

# 1. 准备源码
echo -e "\n${YELLOW}Preparing source...${NC}"
mkdir -p /tmp/xdesk-deploy
tar -czf /tmp/xdesk-deploy/workspace.tar.gz \
    --exclude='target' \
    --exclude='node_modules' \
    --exclude='dist' \
    --exclude='*.db' \
    --exclude='*.log' \
    --exclude='.git' \
    Cargo.toml Cargo.lock server/ rust-core/

# 2. 上传
echo -e "${YELLOW}Uploading...${NC}"
ssh ${REMOTE_USER}@${REMOTE_HOST} "rm -rf /tmp/xdesk-build && mkdir -p /tmp/xdesk-build"
scp /tmp/xdesk-deploy/workspace.tar.gz ${REMOTE_USER}@${REMOTE_HOST}:/tmp/xdesk-build/

# 3. 编译
echo -e "${YELLOW}Building...${NC}"
ssh ${REMOTE_USER}@${REMOTE_HOST} "cd /tmp/xdesk-build && tar -xzf workspace.tar.gz && sed -i '/desktop-client/d' Cargo.toml && source \$HOME/.cargo/env && cargo build --release -p xdesk-server"

# 4. 部署
echo -e "${YELLOW}Deploying...${NC}"
ssh ${REMOTE_USER}@${REMOTE_HOST} "
systemctl stop ${SERVICE_NAME} 2>/dev/null || true
mkdir -p ${REMOTE_DIR}/data
cp /tmp/xdesk-build/target/release/xdesk-server ${REMOTE_DIR}/
chmod +x ${REMOTE_DIR}/xdesk-server
[ ! -f ${REMOTE_DIR}/config.toml ] && cp /tmp/xdesk-build/server/config.toml ${REMOTE_DIR}/ && sed -i \"s|path = .*|path = \\\"${REMOTE_DIR}/data/xdesk.db\\\"|\" ${REMOTE_DIR}/config.toml
"

# 5. 配置服务
echo -e "${YELLOW}Configuring service...${NC}"
cat > /tmp/xdesk-deploy/xdesk-server.service << 'EOF'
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

[Install]
WantedBy=multi-user.target
EOF

scp /tmp/xdesk-deploy/xdesk-server.service ${REMOTE_USER}@${REMOTE_HOST}:/etc/systemd/system/

# 6. 启动
echo -e "${YELLOW}Starting service...${NC}"
ssh ${REMOTE_USER}@${REMOTE_HOST} "systemctl daemon-reload && systemctl enable ${SERVICE_NAME} && systemctl start ${SERVICE_NAME}"

# 7. 验证
echo -e "${YELLOW}Verifying...${NC}"
sleep 3
curl -s http://${REMOTE_HOST}:25599/api/health && echo -e "\n${GREEN}✓ Service is healthy${NC}" || echo -e "\n${YELLOW}⚠ Service not responding yet${NC}"

# 8. 显示日志
ssh ${REMOTE_USER}@${REMOTE_HOST} "journalctl -u ${SERVICE_NAME} -n 20 --no-pager"

echo -e "\n${GREEN}Deploy complete!${NC}"
echo -e "URL: http://${REMOTE_HOST}:25599"

rm -rf /tmp/xdesk-deploy
