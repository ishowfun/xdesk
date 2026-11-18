use std::net::SocketAddr;
use tokio::net::UdpSocket;
use anyhow::Result;

const STUN_BINDING_REQUEST: u16 = 0x0001;
const STUN_BINDING_RESPONSE: u16 = 0x0101;
const STUN_MAGIC_COOKIE: u32 = 0x2112A442;
const STUN_XOR_MAPPED_ADDRESS: u16 = 0x0020;

pub struct StunServer {
    bind_addr: SocketAddr,
}

impl StunServer {
    pub fn new(bind_addr: SocketAddr) -> Self {
        Self { bind_addr }
    }

    pub async fn start(self) -> Result<()> {
        let socket = UdpSocket::bind(self.bind_addr).await?;
        tracing::info!("STUN server listening on {}", self.bind_addr);

        let mut buf = vec![0u8; 1500];

        loop {
            match socket.recv_from(&mut buf).await {
                Ok((len, peer_addr)) => {
                    if len < 20 {
                        continue;
                    }

                    // 解析 STUN 消息头
                    let msg_type = u16::from_be_bytes([buf[0], buf[1]]);
                    let _msg_length = u16::from_be_bytes([buf[2], buf[3]]);
                    let transaction_id = &buf[8..20];

                    if msg_type == STUN_BINDING_REQUEST {
                        // 构造 STUN Binding Response
                        let response = build_stun_response(transaction_id, peer_addr);
                        if let Err(e) = socket.send_to(&response, peer_addr).await {
                            tracing::error!("Failed to send STUN response: {}", e);
                        }
                    }
                }
                Err(e) => {
                    tracing::error!("STUN recv error: {}", e);
                }
            }
        }
    }
}

pub fn build_stun_response(transaction_id: &[u8], peer_addr: SocketAddr) -> Vec<u8> {
    let mut response = Vec::new();

    // STUN 消息头
    response.extend_from_slice(&STUN_BINDING_RESPONSE.to_be_bytes());

    // 消息长度（稍后填充）
    let length_pos = response.len();
    response.extend_from_slice(&[0u8; 2]);

    // Magic Cookie
    response.extend_from_slice(&STUN_MAGIC_COOKIE.to_be_bytes());

    // Transaction ID
    response.extend_from_slice(transaction_id);

    // XOR-MAPPED-ADDRESS 属性
    let _attr_start = response.len();
    response.extend_from_slice(&STUN_XOR_MAPPED_ADDRESS.to_be_bytes());

    // 属性长度
    let attr_length = if peer_addr.is_ipv4() { 8 } else { 20 };
    response.extend_from_slice(&(attr_length as u16).to_be_bytes());

    // Family (0x01 = IPv4, 0x02 = IPv6)
    response.push(0x00);
    response.push(if peer_addr.is_ipv4() { 0x01 } else { 0x02 });

    // X-Port (XOR with magic cookie high 16 bits)
    let xor_port = peer_addr.port() ^ (STUN_MAGIC_COOKIE >> 16) as u16;
    response.extend_from_slice(&xor_port.to_be_bytes());

    // X-Address (XOR with magic cookie)
    match peer_addr.ip() {
        std::net::IpAddr::V4(ipv4) => {
            let ip_bytes = ipv4.octets();
            let magic_bytes = STUN_MAGIC_COOKIE.to_be_bytes();
            for i in 0..4 {
                response.push(ip_bytes[i] ^ magic_bytes[i]);
            }
        }
        std::net::IpAddr::V6(ipv6) => {
            let ip_bytes = ipv6.octets();
            let mut xor_key = Vec::new();
            xor_key.extend_from_slice(&STUN_MAGIC_COOKIE.to_be_bytes());
            xor_key.extend_from_slice(transaction_id);
            for i in 0..16 {
                response.push(ip_bytes[i] ^ xor_key[i]);
            }
        }
    }

    // 填充消息长度
    let total_length = response.len() - 20;
    response[length_pos..length_pos + 2].copy_from_slice(&(total_length as u16).to_be_bytes());

    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_stun_response() {
        let transaction_id = &[0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C];
        let peer_addr: SocketAddr = "192.168.1.100:54321".parse().unwrap();

        let response = build_stun_response(transaction_id, peer_addr);

        // 验证消息类型
        assert_eq!(u16::from_be_bytes([response[0], response[1]]), STUN_BINDING_RESPONSE);

        // 验证 Magic Cookie
        let magic = u32::from_be_bytes([response[4], response[5], response[6], response[7]]);
        assert_eq!(magic, STUN_MAGIC_COOKIE);

        // 验证 Transaction ID
        assert_eq!(&response[8..20], transaction_id);
    }
}
