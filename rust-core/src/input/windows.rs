#[cfg(target_os = "windows")]
use crate::{MouseEvent, KeyEvent, Result, MouseEventType};
#[cfg(target_os = "windows")]
use super::platform::InputInjector;

#[cfg(target_os = "windows")]
pub struct WindowsInjector {
    // Windows SendInput API 不需要持有状态
}

#[cfg(target_os = "windows")]
impl WindowsInjector {
    pub fn new() -> Result<Self> {
        tracing::info!("Initializing Windows input injector (SendInput API)");
        Ok(Self {})
    }
}

#[cfg(target_os = "windows")]
impl InputInjector for WindowsInjector {
    fn inject_mouse(&mut self, event: &MouseEvent) -> Result<()> {
        // TODO: 使用 SendInput API 注入鼠标事件
        // 1. 填充 INPUT 结构体
        // 2. 根据 event.event_type 设置 dwFlags (MOUSEEVENTF_MOVE/LEFTDOWN/LEFTUP/...)
        // 3. 调用 SendInput(1, &input, sizeof(INPUT))

        tracing::debug!("Injecting mouse event: {:?}", event.event_type);

        // MVP: 占位实现
        match event.event_type {
            MouseEventType::Move => {
                // SendInput with MOUSEEVENTF_MOVE
            }
            MouseEventType::Down => {
                // SendInput with MOUSEEVENTF_LEFTDOWN/RIGHTDOWN/MIDDLEDOWN
            }
            MouseEventType::Up => {
                // SendInput with MOUSEEVENTF_LEFTUP/RIGHTUP/MIDDLEUP
            }
            MouseEventType::Scroll { delta_x, delta_y } => {
                // SendInput with MOUSEEVENTF_WHEEL
                tracing::debug!("Scroll delta: ({}, {})", delta_x, delta_y);
            }
        }

        Ok(())
    }

    fn inject_key(&mut self, event: &KeyEvent) -> Result<()> {
        // TODO: 使用 SendInput API 注入键盘事件
        // 1. 填充 INPUT 结构体
        // 2. 设置 wVk (虚拟键码) 或 wScan (扫描码)
        // 3. 根据 event_type 设置 KEYEVENTF_KEYUP flag

        tracing::debug!("Injecting key event: code={}, type={:?}", event.key_code, event.event_type);

        Ok(())
    }
}
