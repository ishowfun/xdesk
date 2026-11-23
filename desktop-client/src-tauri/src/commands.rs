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
                // 先移动到目标位置，再按下
                xdesk_core::xdesk_inject_mouse_move(handle, x, y);
                // TODO: FFI 需要扩展 mouse_down 接口（当前仅有 mouse_move）
                tracing::debug!("Mouse down at ({}, {}) button={}", x, y, button);
            }
            InputEvent::MouseUp { x, y, button } => {
                xdesk_core::xdesk_inject_mouse_move(handle, x, y);
                tracing::debug!("Mouse up at ({}, {}) button={}", x, y, button);
            }
            InputEvent::KeyDown { key, code } => {
                // 需要将 JS key code 转换为平台虚拟键码
                // TODO: 实现 key code 映射表
                tracing::debug!("Key down: key={}, code={}", key, code);
            }
            InputEvent::KeyUp { key, code } => {
                tracing::debug!("Key up: key={}, code={}", key, code);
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
