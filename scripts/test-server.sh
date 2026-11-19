#!/bin/bash

# XDesk Server 测试脚本

set -e

BASE_URL="http://localhost:8080"

echo "=== XDesk Server 测试 ==="
echo

# 检查服务器是否运行
echo "[1/5] 检查服务器状态..."
if ! curl -s -f "$BASE_URL/api/register" -X POST -H "Content-Type: application/json" -d '{}' > /dev/null 2>&1; then
    echo "❌ 服务器未运行，请先启动: cargo run"
    exit 1
fi
echo "✅ 服务器正在运行"
echo

# 测试用户注册
echo "[2/5] 测试用户注册..."
USERNAME="test_user_$(date +%s)"
REGISTER_RESP=$(curl -s -X POST "$BASE_URL/api/register" \
    -H "Content-Type: application/json" \
    -d "{\"username\":\"$USERNAME\",\"password\":\"test123456\",\"email\":\"test@example.com\"}")

TOKEN=$(echo $REGISTER_RESP | grep -o '"token":"[^"]*"' | cut -d'"' -f4)

if [ -z "$TOKEN" ]; then
    echo "❌ 用户注册失败"
    echo "$REGISTER_RESP"
    exit 1
fi
echo "✅ 用户注册成功: $USERNAME"
echo "   Token: ${TOKEN:0:20}..."
echo

# 测试用户登录
echo "[3/5] 测试用户登录..."
LOGIN_RESP=$(curl -s -X POST "$BASE_URL/api/login" \
    -H "Content-Type: application/json" \
    -d "{\"username\":\"$USERNAME\",\"password\":\"test123456\"}")

if ! echo "$LOGIN_RESP" | grep -q "token"; then
    echo "❌ 用户登录失败"
    echo "$LOGIN_RESP"
    exit 1
fi
echo "✅ 用户登录成功"
echo

# 测试设备注册
echo "[4/5] 测试设备注册..."
DEVICE_RESP=$(curl -s -X POST "$BASE_URL/api/device/register" \
    -H "Authorization: Bearer $TOKEN" \
    -H "Content-Type: application/json" \
    -d '{"device_name":"Test Device","platform":"windows"}')

DEVICE_ID=$(echo $DEVICE_RESP | grep -o '"device_id":"[^"]*"' | cut -d'"' -f4)
DEVICE_PASSWORD=$(echo $DEVICE_RESP | grep -o '"device_password":"[^"]*"' | cut -d'"' -f4)

if [ -z "$DEVICE_ID" ] || [ -z "$DEVICE_PASSWORD" ]; then
    echo "❌ 设备注册失败"
    echo "$DEVICE_RESP"
    exit 1
fi
echo "✅ 设备注册成功"
echo "   Device ID: $DEVICE_ID"
echo "   Password: $DEVICE_PASSWORD"
echo

# 测试设备列表
echo "[5/5] 测试获取设备列表..."
DEVICES_RESP=$(curl -s -X GET "$BASE_URL/api/devices" \
    -H "Authorization: Bearer $TOKEN")

if ! echo "$DEVICES_RESP" | grep -q "$DEVICE_ID"; then
    echo "❌ 获取设备列表失败"
    echo "$DEVICES_RESP"
    exit 1
fi
echo "✅ 获取设备列表成功"
echo

echo "==================================="
echo "✅ 所有测试通过！"
echo "==================================="
