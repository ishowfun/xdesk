use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{mpsc, RwLock};
use anyhow::Result;

use super::message::ServerMessage;

pub type MessageSender = mpsc::UnboundedSender<ServerMessage>;

#[derive(Clone)]
pub struct SessionManager {
    sessions: Arc<RwLock<HashMap<String, SessionInfo>>>,
}

struct SessionInfo {
    device_id: String,
    sender: MessageSender,
}

impl SessionManager {
    pub fn new() -> Self {
        Self {
            sessions: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn add_session(&self, device_id: String, sender: MessageSender) -> Result<()> {
        let mut sessions = self.sessions.write().await;
        sessions.insert(
            device_id.clone(),
            SessionInfo {
                device_id: device_id.clone(),
                sender,
            },
        );
        tracing::info!("Session added: {}", device_id);
        Ok(())
    }

    pub async fn remove_session(&self, device_id: &str) {
        let mut sessions = self.sessions.write().await;
        sessions.remove(device_id);
        tracing::info!("Session removed: {}", device_id);
    }

    pub async fn send_to(&self, device_id: &str, message: ServerMessage) -> Result<()> {
        let sessions = self.sessions.read().await;
        if let Some(session) = sessions.get(device_id) {
            session.sender.send(message)?;
        }
        Ok(())
    }

    pub async fn broadcast(&self, message: ServerMessage, exclude: Option<&str>) {
        let sessions = self.sessions.read().await;
        for (device_id, session) in sessions.iter() {
            if let Some(excluded) = exclude {
                if device_id == excluded {
                    continue;
                }
            }
            let _ = session.sender.send(message.clone());
        }
    }

    pub async fn get_online_devices(&self) -> Vec<String> {
        let sessions = self.sessions.read().await;
        sessions.keys().cloned().collect()
    }

    pub async fn is_online(&self, device_id: &str) -> bool {
        let sessions = self.sessions.read().await;
        sessions.contains_key(device_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_session_manager() {
        let manager = SessionManager::new();
        let (tx, mut rx) = mpsc::unbounded_channel();

        // 添加会话
        manager.add_session("device1".to_string(), tx).await.unwrap();
        assert!(manager.is_online("device1").await);

        // 发送消息
        manager
            .send_to(
                "device1",
                ServerMessage::Registered {
                    device_id: "device1".to_string(),
                },
            )
            .await
            .unwrap();

        // 验证接收
        let msg = rx.recv().await.unwrap();
        match msg {
            ServerMessage::Registered { device_id } => {
                assert_eq!(device_id, "device1");
            }
            _ => panic!("Unexpected message"),
        }

        // 移除会话
        manager.remove_session("device1").await;
        assert!(!manager.is_online("device1").await);
    }
}
