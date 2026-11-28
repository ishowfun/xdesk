use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        State,
    },
    response::Response,
};
use futures::{sink::SinkExt, stream::StreamExt};
use tokio::sync::mpsc;
use sqlx::query_as;

use super::{ClientMessage, ServerMessage, SessionManager};
use crate::{
    api::auth::AppState,
    db::models::Device,
    utils::jwt,
};

pub async fn websocket_handler(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
) -> Response {
    ws.on_upgrade(|socket| handle_websocket(socket, state))
}

async fn handle_websocket(socket: WebSocket, state: AppState) {
    let (mut sender, mut receiver) = socket.split();
    let (tx, mut rx) = mpsc::unbounded_channel::<ServerMessage>();

    let mut device_id: Option<String> = None;
    // 使用共享的 session_manager，不要创建新的
    let session_manager = state.session_manager.clone();

    // 克隆 state 和 session_manager 供接收任务使用
    let state_clone = state.clone();
    let session_manager_clone = session_manager.clone();

    // 接收任务：从 WebSocket 接收消息
    let recv_task = tokio::spawn(async move {
        while let Some(Ok(msg)) = receiver.next().await {
            if let Message::Text(text) = msg {
                if let Ok(client_msg) = serde_json::from_str::<ClientMessage>(&text) {
                    if let Err(e) = handle_client_message(
                        client_msg,
                        &state_clone,
                        &session_manager_clone,
                        &mut device_id,
                        &tx,
                    )
                    .await
                    {
                        tracing::error!("Error handling message: {:?}", e);
                        let _ = tx.send(ServerMessage::Error {
                            code: 500,
                            message: e.to_string(),
                        });
                    }
                } else {
                    tracing::warn!("Invalid message format: {}", text);
                }
            }
        }
        device_id
    });

    // 发送任务：向 WebSocket 发送消息
    let send_task = tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            if let Ok(text) = serde_json::to_string(&msg) {
                if sender.send(Message::Text(text)).await.is_err() {
                    break;
                }
            }
        }
    });

    // 等待任务完成
    let disconnected_device_id = tokio::select! {
        result = recv_task => result.ok().flatten(),
        _ = send_task => None,
    };

    // 清理会话
    if let Some(id) = disconnected_device_id {
        session_manager.remove_session(&id).await;
        let _ = remove_online_status(&state, &id).await;
        tracing::info!("Device disconnected: {}", id);
    }
}

async fn handle_client_message(
    msg: ClientMessage,
    state: &AppState,
    session_manager: &SessionManager,
    device_id: &mut Option<String>,
    tx: &mpsc::UnboundedSender<ServerMessage>,
) -> anyhow::Result<()> {
    match msg {
        ClientMessage::Register {
            device_id: dev_id,
            token,
            device_info,
        } => {
            // 验证 JWT
            let claims = jwt::verify_jwt(&token, &state.config.auth.jwt_secret)?;

            // 验证设备属于该用户
            let _device: Device = query_as("SELECT * FROM devices WHERE device_id = ? AND user_id = ?")
                .bind(&dev_id)
                .bind(claims.sub)
                .fetch_optional(state.db.pool())
                .await?
                .ok_or_else(|| anyhow::anyhow!("Device not found"))?;

            // 注册会话
            session_manager.add_session(dev_id.clone(), tx.clone()).await?;
            *device_id = Some(dev_id.clone());

            // 更新在线状态
            upsert_online_status(state, &dev_id, &device_info).await?;

            // 发送确认
            tx.send(ServerMessage::Registered {
                device_id: dev_id.clone(),
            })?;

            tracing::info!("Device registered: {}", dev_id);
        }

        ClientMessage::Heartbeat { device_id: dev_id } => {
            // 更新心跳时间
            sqlx::query("UPDATE device_online_status SET last_heartbeat = CURRENT_TIMESTAMP WHERE device_id = ?")
                .bind(&dev_id)
                .execute(state.db.pool())
                .await?;
        }

        ClientMessage::Offer {
            target_device_id,
            sdp,
            ice_candidates,
        } => {
            if let Some(from_id) = device_id {
                // 转发 Offer 给目标设备
                session_manager
                    .send_to(
                        &target_device_id,
                        ServerMessage::Offer {
                            from_device_id: from_id.clone(),
                            sdp,
                            ice_candidates,
                        },
                    )
                    .await?;
            }
        }

        ClientMessage::Answer {
            target_device_id,
            sdp,
            ice_candidates,
        } => {
            if let Some(from_id) = device_id {
                // 转发 Answer 给目标设备
                session_manager
                    .send_to(
                        &target_device_id,
                        ServerMessage::Answer {
                            from_device_id: from_id.clone(),
                            sdp,
                            ice_candidates,
                        },
                    )
                    .await?;
            }
        }

        ClientMessage::IceCandidate {
            target_device_id,
            candidate,
        } => {
            if let Some(from_id) = device_id {
                // 转发 ICE candidate
                session_manager
                    .send_to(
                        &target_device_id,
                        ServerMessage::IceCandidate {
                            from_device_id: from_id.clone(),
                            candidate,
                        },
                    )
                    .await?;
            }
        }

        ClientMessage::Disconnect { target_device_id } => {
            if let Some(from_id) = device_id {
                // 通知目标设备断开连接
                session_manager
                    .send_to(
                        &target_device_id,
                        ServerMessage::PeerDisconnected {
                            device_id: from_id.clone(),
                        },
                    )
                    .await?;
            }
        }

        ClientMessage::StreamStart {
            target_device_id,
            stream_type,
            codec,
            resolution,
        } => {
            // 验证 device_id 已注册
            if device_id.is_none() {
                let _ = tx.send(ServerMessage::Error {
                    code: 401,
                    message: "Not registered".to_string(),
                });
                return Ok(());
            }

            let from_id = device_id.as_ref().unwrap().clone();

            // 验证目标设备在线
            if !session_manager.is_online(&target_device_id).await {
                let _ = tx.send(ServerMessage::Error {
                    code: 404,
                    message: format!("Device {} offline", target_device_id),
                });
                return Ok(());
            }

            tracing::info!(
                "Stream start request from {} to {}",
                from_id,
                target_device_id
            );

            // 转发 StreamStart 到接收端
            session_manager
                .send_to(
                    &target_device_id,
                    ServerMessage::StreamStart {
                        from_device_id: from_id,
                        stream_type,
                        codec,
                        resolution,
                    },
                )
                .await?;
        }

        ClientMessage::StreamStop { target_device_id } => {
            if device_id.is_none() {
                let _ = tx.send(ServerMessage::Error {
                    code: 401,
                    message: "Not registered".to_string(),
                });
                return Ok(());
            }

            let from_id = device_id.as_ref().unwrap().clone();

            tracing::info!(
                "Stream stop request from {} to {}",
                from_id,
                target_device_id
            );

            // 转发 StreamStop 到接收端
            let _ = session_manager
                .send_to(
                    &target_device_id,
                    ServerMessage::StreamStop {
                        from_device_id: from_id,
                    },
                )
                .await;
        }

        ClientMessage::StreamReady { target_device_id } => {
            if device_id.is_none() {
                let _ = tx.send(ServerMessage::Error {
                    code: 401,
                    message: "Not registered".to_string(),
                });
                return Ok(());
            }

            let from_id = device_id.as_ref().unwrap().clone();

            tracing::info!("Device {} ready to receive from {}", from_id, target_device_id);

            // 转发 StreamReady 到发送端
            let _ = session_manager
                .send_to(
                    &target_device_id,
                    ServerMessage::StreamReady {
                        from_device_id: from_id,
                    },
                )
                .await;
        }
    }

    Ok(())
}

async fn upsert_online_status(
    state: &AppState,
    device_id: &str,
    device_info: &super::message::DeviceInfo,
) -> anyhow::Result<()> {
    sqlx::query(
        "INSERT INTO device_online_status (device_id, socket_id, local_ip, nat_type) 
         VALUES (?, ?, ?, ?)
         ON CONFLICT(device_id) DO UPDATE SET 
             socket_id = excluded.socket_id,
             local_ip = excluded.local_ip,
             nat_type = excluded.nat_type,
             last_heartbeat = CURRENT_TIMESTAMP"
    )
    .bind(device_id)
    .bind("ws")  // WebSocket 连接标识
    .bind(&device_info.local_ip)
    .bind(&device_info.nat_type)
    .execute(state.db.pool())
    .await?;

    Ok(())
}

async fn remove_online_status(state: &AppState, device_id: &str) -> anyhow::Result<()> {
    sqlx::query("DELETE FROM device_online_status WHERE device_id = ?")
        .bind(device_id)
        .execute(state.db.pool())
        .await?;

    Ok(())
}
