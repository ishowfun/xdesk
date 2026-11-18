# -*- coding: utf-8 -*-
import socket
import struct
import sys

# Windows GBK 编码问题，强制 UTF-8
sys.stdout.reconfigure(encoding='utf-8')

STUN_SERVER = ('127.0.0.1', 3478)
MAGIC_COOKIE = 0x2112A442

# 构造 STUN Binding Request
msg_type = 0x0001
msg_length = 0
transaction_id = b'\x01\x02\x03\x04\x05\x06\x07\x08\x09\x0A\x0B\x0C'

request = struct.pack('!HHI', msg_type, msg_length, MAGIC_COOKIE) + transaction_id

# 发送请求
sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
sock.settimeout(2.0)

try:
    sock.sendto(request, STUN_SERVER)
    
    # 接收响应
    data, addr = sock.recvfrom(1500)
    print(f"Received {len(data)} bytes from {addr}")
    
    # 解析响应
    resp_type, resp_length = struct.unpack('!HH', data[0:4])
    print(f"Response type: 0x{resp_type:04x}, length: {resp_length}")
    
    if resp_type == 0x0101:
        print("[PASS] STUN Binding Response received")
    else:
        print(f"[FAIL] Unexpected response type: 0x{resp_type:04x}")
        
except socket.timeout:
    print("[FAIL] Timeout - no response from STUN server")
except Exception as e:
    print(f"[FAIL] Error: {e}")
finally:
    sock.close()
