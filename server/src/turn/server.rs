use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::net::UdpSocket;
use tokio::sync::RwLock;
use anyhow::Result;

use crate::config::TurnConfig;

const STUN_BINDING_REQUEST: u16 = 0x0001;
const TURN_ALLOCATE_REQUEST: u16 = 0x0003;
const TURN_ALLOCATE_RESPONSE: u16 = 0x0103;
const TURN_SEND_INDICATION: u16 = 0x0016;
const STUN_MAGIC_COOKIE: u32 = 0x2112A442;

pub struct TurnServer {
    bind_addr: SocketAddr,
    _config: TurnConfig,
    allocations: Arc<RwLock<HashMap<SocketAddr, Allocation>>>,
}

struct Allocation {
    relay_addr: SocketAddr,
    client_addr: SocketAddr,
    peer_addr: Option<SocketAddr>,
}

impl TurnServer {
    pub fn new(bind_addr: SocketAddr, config: TurnConfig) -> Self {
        Self {
            bind_addr,
            _config: config,
            allocations: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn start(self) -> Result<()> {
        let socket = Arc::new(UdpSocket::bind(self.bind_addr).await?);
        tracing::info!("STUN/TURN server listening on {} (unified dispatcher)", self.bind_addr);

        let mut buf = vec![0u8; 1500];

        loop {
            match socket.recv_from(&mut buf).await {
                Ok((len, peer_addr)) => {
                    if len < 20 {
                        continue;
                    }

                    // 解析 STUN/TURN 消息头
                    let msg_type = u16::from_be_bytes([buf[0], buf[1]]);
                    let transaction_id = &buf[8..20];

                    match msg_type {
                        STUN_BINDING_REQUEST => {
                            // 调度到 STUN 逻辑
                            let response = crate::stun::server::build_stun_response(transaction_id, peer_addr);
                            if let Err(e) = socket.send_to(&response, peer_addr).await {
                                tracing::error!("Failed to send STUN response: {}", e);
                            }
                        }
                        TURN_ALLOCATE_REQUEST => {
                            self.handle_allocate(&socket, peer_addr, &buf[..len]).await;
                        }
                        TURN_SEND_INDICATION => {
                            self.handle_send_indication(&socket, peer_addr, &buf[..len]).await;
                        }
                        _ => {
                            tracing::debug!("Unhandled STUN/TURN message type: 0x{:04x}", msg_type);
                        }
                    }
                }
                Err(e) => {
                    tracing::error!("STUN/TURN recv error: {}", e);
                }
            }
        }
    }

    async fn handle_allocate(&self, socket: &UdpSocket, client_addr: SocketAddr, data: &[u8]) {
        // 简化：直接分配客户端地址作为中继地址
        let relay_addr = client_addr;

        let mut allocations = self.allocations.write().await;
        allocations.insert(
            client_addr,
            Allocation {
                relay_addr,
                client_addr,
                peer_addr: None,
            },
        );

        tracing::info!("TURN allocation created for {}", client_addr);

        // 构造简化的 Allocate Response
        let response = self.build_allocate_response(&data[8..20], relay_addr);
        let _ = socket.send_to(&response, client_addr).await;
    }

    async fn handle_send_indication(&self, socket: &UdpSocket, from_addr: SocketAddr, data: &[u8]) {
        // 简化：直接转发数据
        // 实际实现需要解析 TURN 属性提取目标地址和数据
        let allocations = self.allocations.read().await;

        if let Some(allocation) = allocations.get(&from_addr) {
            if let Some(peer_addr) = allocation.peer_addr {
                // 转发到对端
                let _ = socket.send_to(&data[20..], peer_addr).await;
                tracing::debug!("TURN relay: {} -> {}", from_addr, peer_addr);
            }
        }
    }

    fn build_allocate_response(&self, transaction_id: &[u8], relay_addr: SocketAddr) -> Vec<u8> {
        let mut response = Vec::new();

        // TURN Allocate Response 头
        response.extend_from_slice(&TURN_ALLOCATE_RESPONSE.to_be_bytes());
        response.extend_from_slice(&[0u8; 2]); // length (placeholder)
        response.extend_from_slice(&STUN_MAGIC_COOKIE.to_be_bytes());
        response.extend_from_slice(transaction_id);

        // XOR-RELAYED-ADDRESS 属性 (0x0016)
        response.extend_from_slice(&0x0016u16.to_be_bytes());
        response.extend_from_slice(&8u16.to_be_bytes()); // length
        response.push(0x00);
        response.push(0x01); // IPv4

        let xor_port = relay_addr.port() ^ (STUN_MAGIC_COOKIE >> 16) as u16;
        response.extend_from_slice(&xor_port.to_be_bytes());

        if let std::net::IpAddr::V4(ipv4) = relay_addr.ip() {
            let ip_bytes = ipv4.octets();
            let magic_bytes = STUN_MAGIC_COOKIE.to_be_bytes();
            for i in 0..4 {
                response.push(ip_bytes[i] ^ magic_bytes[i]);
            }
        }

        // 更新消息长度
        let total_length = response.len() - 20;
        response[2..4].copy_from_slice(&(total_length as u16).to_be_bytes());

        response
    }
}
