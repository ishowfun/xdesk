use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientMessage {
    Register {
        device_id: String,
        token: String,
        device_info: DeviceInfo,
    },
    Heartbeat {
        device_id: String,
    },
    Offer {
        target_device_id: String,
        sdp: String,
        ice_candidates: Vec<IceCandidate>,
    },
    Answer {
        target_device_id: String,
        sdp: String,
        ice_candidates: Vec<IceCandidate>,
    },
    IceCandidate {
        target_device_id: String,
        candidate: IceCandidate,
    },
    Disconnect {
        target_device_id: String,
    },
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerMessage {
    Registered {
        device_id: String,
    },
    DeviceList {
        devices: Vec<DeviceStatus>,
    },
    ConnectionRequest {
        from_device_id: String,
        device_name: String,
    },
    Offer {
        from_device_id: String,
        sdp: String,
        ice_candidates: Vec<IceCandidate>,
    },
    Answer {
        from_device_id: String,
        sdp: String,
        ice_candidates: Vec<IceCandidate>,
    },
    IceCandidate {
        from_device_id: String,
        candidate: IceCandidate,
    },
    PeerDisconnected {
        device_id: String,
    },
    Error {
        code: u32,
        message: String,
    },
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DeviceInfo {
    pub platform: String,
    pub local_ip: Option<String>,
    pub nat_type: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DeviceStatus {
    pub device_id: String,
    pub device_name: String,
    pub platform: String,
    pub online: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct IceCandidate {
    pub candidate: String,
    pub sdp_mid: Option<String>,
    pub sdp_m_line_index: Option<u16>,
}
