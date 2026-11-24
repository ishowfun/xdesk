#!/usr/bin/env bash
# XDesk 桌面客户端构建脚本
# 支持 Windows 和 macOS 平台

set -e

# 颜色输出
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

echo -e "${GREEN}=== XDesk Desktop Client Build Script ===${NC}"

# 检查环境
check_dependencies() {
    echo -e "\n${YELLOW}Checking dependencies...${NC}"

    if ! command -v node &> /dev/null; then
        echo -e "${RED}Error: Node.js not found. Please install Node.js 18+${NC}"
        exit 1
    fi

    if ! command -v cargo &> /dev/null; then
        echo -e "${RED}Error: Rust not found. Please install Rust via rustup${NC}"
        exit 1
    fi

    echo -e "${GREEN}✓ Node.js $(node --version)${NC}"
    echo -e "${GREEN}✓ Rust $(cargo --version | cut -d' ' -f2)${NC}"
}

# 编译 rust-core 核心库
build_rust_core() {
    echo -e "\n${YELLOW}Building rust-core library...${NC}"

    cd rust-core
    cargo build --release --lib

    if [ $? -eq 0 ]; then
        echo -e "${GREEN}✓ rust-core compiled successfully${NC}"
    else
        echo -e "${RED}Error: rust-core compilation failed${NC}"
        exit 1
    fi

    cd ..
}

# 安装前端依赖
install_dependencies() {
    echo -e "\n${YELLOW}Installing frontend dependencies...${NC}"

    cd desktop-client

    if [ ! -d "node_modules" ]; then
        npm install
    else
        echo -e "${GREEN}✓ node_modules already exists, skipping...${NC}"
    fi

    cd ..
}

# 构建桌面客户端
build_desktop() {
    echo -e "\n${YELLOW}Building desktop client...${NC}"

    cd desktop-client

    # 运行 Tauri 构建
    npm run tauri build

    if [ $? -eq 0 ]; then
        echo -e "${GREEN}✓ Desktop client built successfully${NC}"
    else
        echo -e "${RED}Error: Desktop client build failed${NC}"
        exit 1
    fi

    cd ..
}

# 显示构建产物
show_artifacts() {
    echo -e "\n${GREEN}=== Build Artifacts ===${NC}"

    if [[ "$OSTYPE" == "msys" || "$OSTYPE" == "win32" ]]; then
        # Windows
        MSI_PATH="desktop-client/src-tauri/target/release/bundle/msi"
        if [ -d "$MSI_PATH" ]; then
            echo -e "\n${YELLOW}Windows MSI Installer:${NC}"
            ls -lh "$MSI_PATH"/*.msi 2>/dev/null || echo "No MSI found"
        fi
    elif [[ "$OSTYPE" == "darwin"* ]]; then
        # macOS
        DMG_PATH="desktop-client/src-tauri/target/release/bundle/dmg"
        APP_PATH="desktop-client/src-tauri/target/release/bundle/macos"

        if [ -d "$DMG_PATH" ]; then
            echo -e "\n${YELLOW}macOS DMG Image:${NC}"
            ls -lh "$DMG_PATH"/*.dmg 2>/dev/null || echo "No DMG found"
        fi

        if [ -d "$APP_PATH" ]; then
            echo -e "\n${YELLOW}macOS App Bundle:${NC}"
            ls -lh "$APP_PATH"/*.app 2>/dev/null || echo "No .app found"
        fi
    fi

    # 显示可执行文件
    EXE_PATH="desktop-client/src-tauri/target/release"
    if [ -f "$EXE_PATH/xdesk.exe" ]; then
        echo -e "\n${YELLOW}Windows Executable:${NC}"
        ls -lh "$EXE_PATH/xdesk.exe"
    elif [ -f "$EXE_PATH/xdesk" ]; then
        echo -e "\n${YELLOW}macOS/Linux Executable:${NC}"
        ls -lh "$EXE_PATH/xdesk"
    fi
}

# 清理构建缓存（可选）
clean_build() {
    if [ "$1" == "--clean" ]; then
        echo -e "\n${YELLOW}Cleaning build cache...${NC}"

        cd rust-core && cargo clean && cd ..
        cd desktop-client/src-tauri && cargo clean && cd ../..
        rm -rf desktop-client/dist
        rm -rf desktop-client/node_modules

        echo -e "${GREEN}✓ Build cache cleaned${NC}"
    fi
}

# 主流程
main() {
    # 解析参数
    if [ "$1" == "--clean" ]; then
        clean_build --clean
    fi

    check_dependencies
    build_rust_core
    install_dependencies
    build_desktop
    show_artifacts

    echo -e "\n${GREEN}=== Build Complete ===${NC}"
    echo -e "${YELLOW}Next steps:${NC}"
    echo -e "  1. Test the application: Run the executable from target/release/"
    echo -e "  2. Install: Use the MSI/DMG installer from bundle/"
    echo -e "  3. Distribute: Share the installer with users"
}

# 执行主流程
main "$@"
