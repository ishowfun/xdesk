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
    StreamStart {
        target_device_id: String,
        stream_type: String,  // "camera"
        codec: String,        // "h264"
        resolution: String,   // "640x480" 或 "1280x720"
    },
    StreamStop {
        target_device_id: String,
    },
    StreamReady {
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
    StreamStart {
        from_device_id: String,
        stream_type: String,
        codec: String,
        resolution: String,
    },
    StreamStop {
        from_device_id: String,
    },
    StreamReady {
        from_device_id: String,
    },
    StreamError {
        from_device_id: String,
        error: String,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stream_start_serialization() {
        let msg = ClientMessage::StreamStart {
            target_device_id: "device_B".to_string(),
            stream_type: "camera".to_string(),
            codec: "h264".to_string(),
            resolution: "640x480".to_string(),
        };

        let json = serde_json::to_string(&msg).unwrap();
        assert!(json.contains("stream_start"));
        assert!(json.contains("device_B"));

        let deserialized: ClientMessage = serde_json::from_str(&json).unwrap();
        match deserialized {
            ClientMessage::StreamStart { target_device_id, .. } => {
                assert_eq!(target_device_id, "device_B");
            }
            _ => panic!("Wrong message type"),
        }
    }

    #[test]
    fn test_stream_ready_serialization() {
        let msg = ServerMessage::StreamReady {
            from_device_id: "device_A".to_string(),
        };

        let json = serde_json::to_string(&msg).unwrap();
        assert!(json.contains("stream_ready"));

        let deserialized: ServerMessage = serde_json::from_str(&json).unwrap();
        match deserialized {
            ServerMessage::StreamReady { from_device_id } => {
                assert_eq!(from_device_id, "device_A");
            }
            _ => panic!("Wrong message type"),
        }
    }

    #[test]
    fn test_backward_compatibility() {
        // 验证现有消息仍能反序列化
        let old_msg = r#"{"type":"register","device_id":"dev1","token":"tok","device_info":{"platform":"android"}}"#;
        let _: ClientMessage = serde_json::from_str(old_msg).unwrap();
    }
}
