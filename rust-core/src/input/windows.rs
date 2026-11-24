use crate::{InputInjector, MouseEvent, KeyEvent, MouseButton, MouseEventType, KeyEventType, Result, CoreError};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, INPUT_MOUSE, INPUT_KEYBOARD,
    MOUSEEVENTF_MOVE, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP,
    MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP, MOUSEEVENTF_MIDDLEDOWN,
    MOUSEEVENTF_MIDDLEUP, MOUSEEVENTF_ABSOLUTE, MOUSEEVENTF_WHEEL,
    KEYEVENTF_KEYUP, MOUSEINPUT, KEYBDINPUT, VIRTUAL_KEY,
};
use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN};

pub struct WindowsInjector {
    screen_width: i32,
    screen_height: i32,
}

impl WindowsInjector {
    pub fn new() -> Result<Self> {
        tracing::info!("Initializing Windows input injector (SendInput API)");

        // 获取屏幕尺寸用于坐标转换
        let screen_width = unsafe { GetSystemMetrics(SM_CXSCREEN) };
        let screen_height = unsafe { GetSystemMetrics(SM_CYSCREEN) };

        if screen_width == 0 || screen_height == 0 {
            return Err(CoreError::InputError("Failed to get screen metrics".to_string()));
        }

        Ok(Self {
            screen_width,
            screen_height,
        })
    }

    // 将屏幕坐标转换为 SendInput 的绝对坐标（0-65535）
    fn to_absolute_coords(&self, x: f32, y: f32) -> (i32, i32) {
        let abs_x = ((x / self.screen_width as f32) * 65535.0) as i32;
        let abs_y = ((y / self.screen_height as f32) * 65535.0) as i32;
        (abs_x, abs_y)
    }
}

impl InputInjector for WindowsInjector {
    fn inject_mouse(&mut self, event: &MouseEvent) -> Result<()> {
        let (abs_x, abs_y) = self.to_absolute_coords(event.x, event.y);

        let mut mouse_input = MOUSEINPUT {
            dx: abs_x,
            dy: abs_y,
            mouseData: 0,
            dwFlags: MOUSEEVENTF_ABSOLUTE,
            time: 0,
            dwExtraInfo: 0,
        };

        // 根据事件类型设置 flags
        match event.event_type {
            MouseEventType::Move => {
                mouse_input.dwFlags |= MOUSEEVENTF_MOVE;
            }
            MouseEventType::Down => {
                mouse_input.dwFlags |= MOUSEEVENTF_MOVE;
                mouse_input.dwFlags |= match event.button {
                    Some(MouseButton::Left) => MOUSEEVENTF_LEFTDOWN,
                    Some(MouseButton::Right) => MOUSEEVENTF_RIGHTDOWN,
                    Some(MouseButton::Middle) => MOUSEEVENTF_MIDDLEDOWN,
                    None => return Err(CoreError::InputError("Mouse down requires button".to_string())),
                };
            }
            MouseEventType::Up => {
                mouse_input.dwFlags |= MOUSEEVENTF_MOVE;
                mouse_input.dwFlags |= match event.button {
                    Some(MouseButton::Left) => MOUSEEVENTF_LEFTUP,
                    Some(MouseButton::Right) => MOUSEEVENTF_RIGHTUP,
                    Some(MouseButton::Middle) => MOUSEEVENTF_MIDDLEUP,
                    None => return Err(CoreError::InputError("Mouse up requires button".to_string())),
                };
            }
            MouseEventType::Scroll { delta_x: _, delta_y } => {
                mouse_input.dwFlags |= MOUSEEVENTF_WHEEL;
                mouse_input.mouseData = (delta_y * 120.0) as u32; // WHEEL_DELTA = 120
            }
        }

        let input = INPUT {
            r#type: INPUT_MOUSE,
            Anonymous: INPUT_0 { mi: mouse_input },
        };

        unsafe {
            let result = SendInput(&[input], std::mem::size_of::<INPUT>() as i32);
            if result == 0 {
                return Err(CoreError::InputError(format!(
                    "SendInput failed for mouse event: {:?}",
                    std::io::Error::last_os_error()
                )));
            }
        }

        Ok(())
    }

    fn inject_key(&mut self, event: &KeyEvent) -> Result<()> {
        let vk = VIRTUAL_KEY(event.key_code as u16);

        let mut key_input = KEYBDINPUT {
            wVk: vk,
            wScan: 0, // 使用虚拟键码时设为 0
            dwFlags: Default::default(),
            time: 0,
            dwExtraInfo: 0,
        };

        // KeyUp 事件需要设置 KEYEVENTF_KEYUP 标志
        if matches!(event.event_type, KeyEventType::Up) {
            key_input.dwFlags = KEYEVENTF_KEYUP;
        }

        let input = INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 { ki: key_input },
        };

        unsafe {
            let result = SendInput(&[input], std::mem::size_of::<INPUT>() as i32);
            if result == 0 {
                return Err(CoreError::InputError(format!(
                    "SendInput failed for key event: {:?}",
                    std::io::Error::last_os_error()
                )));
            }
        }

        Ok(())
    }
}
