// Tauri 命令：被控端输入注入
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use tauri::State;

// 全局输入注入器句柄
pub struct InjectorState {
    handle: Mutex<Option<*mut xdesk_core::InjectorHandle>>,
}

impl InjectorState {
    pub fn new() -> Self {
        Self {
            handle: Mutex::new(None),
        }
    }
}

// 输入事件类型（与 TypeScript 类型匹配）
#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum InputEvent {
    MouseMove { x: f32, y: f32 },
    MouseDown { x: f32, y: f32, button: u32 },
    MouseUp { x: f32, y: f32, button: u32 },
    KeyDown { key: String, code: String },
    KeyUp { key: String, code: String },
}

/// 初始化输入注入器（被控端启动时调用）
#[tauri::command]
pub fn init_injector(state: State<InjectorState>) -> Result<(), String> {
    let mut handle_guard = state.handle.lock().unwrap();
    if handle_guard.is_some() {
        return Ok(()); // 已初始化
    }

    let handle = unsafe { xdesk_core::xdesk_create_injector() };
    if handle.is_null() {
        return Err("Failed to create injector".to_string());
    }

    *handle_guard = Some(handle);
    tracing::info!("Input injector initialized");
    Ok(())
}

/// 注入输入事件（被控端接收 DataChannel 消息后调用）
#[tauri::command]
pub fn inject_input(event: InputEvent, state: State<InjectorState>) -> Result<(), String> {
    let handle_guard = state.handle.lock().unwrap();
    let handle = handle_guard.ok_or("Injector not initialized")?;

    unsafe {
        match event {
            InputEvent::MouseMove { x, y } => {
                let result = xdesk_core::xdesk_inject_mouse_move(handle, x, y);
                if result as u32 != xdesk_core::CErrorCode::Success as u32 {
                    return Err(format!("Mouse move failed: {:?}", result));
                }
            }
            InputEvent::MouseDown { x, y, button } => {
                let result = xdesk_core::xdesk_inject_mouse_down(handle, x, y, button);
                if result as u32 != xdesk_core::CErrorCode::Success as u32 {
                    return Err(format!("Mouse down failed: {:?}", result));
                }
            }
            InputEvent::MouseUp { x, y, button } => {
                let result = xdesk_core::xdesk_inject_mouse_up(handle, x, y, button);
                if result as u32 != xdesk_core::CErrorCode::Success as u32 {
                    return Err(format!("Mouse up failed: {:?}", result));
                }
            }
            InputEvent::KeyDown { key, code } => {
                // TODO: 实现完整的 key code 映射表（JS KeyboardEvent.code -> Windows VK_*）
                // 当前使用占位实现：仅支持字母键 A-Z (0x41-0x5A)
                let vk_code = match code.as_str() {
                    s if s.starts_with("Key") && s.len() == 4 => {
                        let ch = s.chars().nth(3).unwrap();
                        if ch.is_ascii_uppercase() {
                            ch as u32
                        } else {
                            0x41 // 默认 'A'
                        }
                    }
                    _ => {
                        tracing::warn!("Unsupported key code: {}, using placeholder", code);
                        0x41
                    }
                };

                let result = xdesk_core::xdesk_inject_key_down(handle, vk_code);
                if result as u32 != xdesk_core::CErrorCode::Success as u32 {
                    return Err(format!("Key down failed: {:?}", result));
                }
            }
            InputEvent::KeyUp { key, code } => {
                let vk_code = match code.as_str() {
                    s if s.starts_with("Key") && s.len() == 4 => {
                        let ch = s.chars().nth(3).unwrap();
                        if ch.is_ascii_uppercase() {
                            ch as u32
                        } else {
                            0x41
                        }
                    }
                    _ => {
                        tracing::warn!("Unsupported key code: {}, using placeholder", code);
                        0x41
                    }
                };

                let result = xdesk_core::xdesk_inject_key_up(handle, vk_code);
                if result as u32 != xdesk_core::CErrorCode::Success as u32 {
                    return Err(format!("Key up failed: {:?}", result));
                }
            }
        }
    }

    Ok(())
}

/// 销毁输入注入器（被控端停止时调用）
#[tauri::command]
pub fn destroy_injector(state: State<InjectorState>) -> Result<(), String> {
    let mut handle_guard = state.handle.lock().unwrap();
    if let Some(handle) = handle_guard.take() {
        unsafe {
            xdesk_core::xdesk_destroy_injector(handle);
        }
        tracing::info!("Input injector destroyed");
    }
    Ok(())
}
