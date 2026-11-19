#!/usr/bin/env python3
# -*- coding: utf-8 -*-
import sys
import json
import time
import http.client

sys.stdout.reconfigure(encoding='utf-8')

BASE_URL = "localhost:8080"

def make_request(method, path, data=None, headers=None):
    conn = http.client.HTTPConnection(BASE_URL)
    if headers is None:
        headers = {}
    if data:
        headers["Content-Type"] = "application/json"
    conn.request(method, path, data, headers)
    resp = conn.getresponse()
    body = resp.read().decode()
    conn.close()
    return resp.status, json.loads(body) if body else {}

def test_api():
    print("=== XDesk Server API 测试 ===\n")
    
    # 测试用户注册
    print("[1/5] 测试用户注册...")
    username = f"test_user_{int(time.time())}"
    register_data = json.dumps({
        "username": username,
        "password": "test123456",
        "email": "test@example.com"
    })
    
    status, result = make_request("POST", "/api/register", register_data)
    
    if status != 200:
        print(f"[FAIL] 用户注册失败: {status}")
        return False
    
    token = result.get("token")
    
    if not token:
        print("[FAIL] 未获取到 token")
        return False
    
    print(f"[PASS] 用户注册成功: {username}")
    print(f"   Token: {token[:20]}...")
    print()
    
    # 测试用户登录
    print("[2/5] 测试用户登录...")
    login_data = json.dumps({
        "username": username,
        "password": "test123456"
    })
    
    status, result = make_request("POST", "/api/login", login_data)
    
    if status != 200:
        print(f"[FAIL] 用户登录失败: {status}")
        return False
    
    print("[PASS] 用户登录成功")
    print()
    
    # 测试设备注册
    print("[3/5] 测试设备注册...")
    device_data = json.dumps({
        "device_name": "Test Device",
        "platform": "windows"
    })
    
    status, result = make_request("POST", "/api/device/register", device_data, {
        "Authorization": f"Bearer {token}"
    })
    
    if status != 200:
        print(f"[FAIL] 设备注册失败: {status}")
        return False
    
    device_id = result.get("device_id")
    device_password = result.get("device_password")
    
    if not device_id or not device_password:
        print("[FAIL] 设备信息不完整")
        return False
    
    print(f"[PASS] 设备注册成功")
    print(f"   Device ID: {device_id}")
    print(f"   Password: {device_password}")
    print()
    
    # 测试获取设备列表
    print("[4/5] 测试获取设备列表...")
    status, devices = make_request("GET", "/api/devices", None, {
        "Authorization": f"Bearer {token}"
    })
    
    if status != 200:
        print(f"[FAIL] 获取设备列表失败: {status}")
        return False
    
    if not any(d.get("device_id") == device_id for d in devices):
        print("[FAIL] 设备列表中未找到注册的设备")
        return False
    
    print(f"[PASS] 获取设备列表成功（{len(devices)} 个设备）")
    print()
    
    # 测试设备验证
    print("[5/5] 测试设备验证...")
    verify_data = json.dumps({
        "device_id": device_id,
        "password": device_password
    })
    
    status, result = make_request("POST", "/api/device/verify", verify_data)
    
    if status != 200:
        print(f"[FAIL] 设备验证失败: {status}")
        return False
    
    connection_token = result.get("connection_token")
    
    if not connection_token:
        print("[FAIL] 未获取到连接令牌")
        return False
    
    print("[PASS] 设备验证成功")
    print(f"   Connection Token: {connection_token[:20]}...")
    print()
    
    print("=" * 35)
    print("[PASS] 所有测试通过！")
    print("=" * 35)
    
    return True

if __name__ == "__main__":
    try:
        success = test_api()
        sys.exit(0 if success else 1)
    except Exception as e:
        print(f"[FAIL] 错误: {e}")
        import traceback
        traceback.print_exc()
        sys.exit(1)
