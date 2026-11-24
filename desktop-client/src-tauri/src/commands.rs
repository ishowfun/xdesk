// Tauri 命令：被控端输入注入
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use tauri::State;

#[cfg(target_os = "windows")]
use crate::keymap;

#[cfg(target_os = "macos")]
use crate::keymap_macos;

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
            InputEvent::KeyDown { key: _, code } => {
                // 使用平台特定的键盘映射表
                #[cfg(target_os = "windows")]
                let vk_code = keymap::js_code_to_vk(&code);

                #[cfg(target_os = "macos")]
                let vk_code = keymap_macos::js_code_to_keycode(&code);

                #[cfg(not(any(target_os = "windows", target_os = "macos")))]
                let vk_code = None;

                let vk_code = vk_code.unwrap_or_else(|| {
                    tracing::warn!("Unsupported key code: {}, ignoring", code);
                    return 0; // 返回 0 表示跳过
                });

                if vk_code == 0 {
                    return Ok(()); // 跳过未知键
                }

                let result = xdesk_core::xdesk_inject_key_down(handle, vk_code);
                if result as u32 != xdesk_core::CErrorCode::Success as u32 {
                    return Err(format!("Key down failed: {:?}", result));
                }
            }
            InputEvent::KeyUp { key: _, code } => {
                #[cfg(target_os = "windows")]
                let vk_code = keymap::js_code_to_vk(&code);

                #[cfg(target_os = "macos")]
                let vk_code = keymap_macos::js_code_to_keycode(&code);

                #[cfg(not(any(target_os = "windows", target_os = "macos")))]
                let vk_code = None;

                let vk_code = vk_code.unwrap_or_else(|| {
                    tracing::warn!("Unsupported key code: {}, ignoring", code);
                    return 0;
                });

                if vk_code == 0 {
                    return Ok(());
                }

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
