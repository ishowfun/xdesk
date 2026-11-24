use crate::{InputInjector, MouseEvent, KeyEvent, MouseButton, MouseEventType, KeyEventType, Result, CoreError};
use core_graphics::event::{CGEvent, CGEventTapLocation, CGEventType, CGMouseButton, CGKeyCode};
use core_graphics::event_source::{CGEventSource, CGEventSourceStateID};

pub struct MacOSInjector {
    event_source: CGEventSource,
}

impl MacOSInjector {
    pub fn new() -> Result<Self> {
        tracing::info!("Initializing macOS input injector (Core Graphics)");

        let event_source = CGEventSource::new(CGEventSourceStateID::HIDSystemState)
            .map_err(|_| CoreError::InputError("Failed to create CGEventSource".to_string()))?;

        Ok(Self { event_source })
    }

    // 将屏幕坐标转换为 CGPoint
    fn to_cgpoint(&self, x: f32, y: f32) -> core_graphics::geometry::CGPoint {
        core_graphics::geometry::CGPoint::new(x as f64, y as f64)
    }

    // MouseButton 转换为 CGMouseButton
    fn to_cg_mouse_button(&self, button: MouseButton) -> CGMouseButton {
        match button {
            MouseButton::Left => CGMouseButton::Left,
            MouseButton::Right => CGMouseButton::Right,
            MouseButton::Middle => CGMouseButton::Center,
        }
    }
}

impl InputInjector for MacOSInjector {
    fn inject_mouse(&mut self, event: &MouseEvent) -> Result<()> {
        let location = self.to_cgpoint(event.x, event.y);

        match event.event_type {
            MouseEventType::Move => {
                // 鼠标移动事件
                let cg_event = CGEvent::new_mouse_event(
                    self.event_source.clone(),
                    CGEventType::MouseMoved,
                    location,
                    CGMouseButton::Left, // 移动时按钮参数会被忽略
                ).map_err(|_| CoreError::InputError("Failed to create mouse move event".to_string()))?;

                cg_event.post(CGEventTapLocation::HID);
            }
            MouseEventType::Down => {
                let button = event.button
                    .ok_or_else(|| CoreError::InputError("Mouse down requires button".to_string()))?;
                let cg_button = self.to_cg_mouse_button(button);

                let event_type = match button {
                    MouseButton::Left => CGEventType::LeftMouseDown,
                    MouseButton::Right => CGEventType::RightMouseDown,
                    MouseButton::Middle => CGEventType::OtherMouseDown,
                };

                let cg_event = CGEvent::new_mouse_event(
                    self.event_source.clone(),
                    event_type,
                    location,
                    cg_button,
                ).map_err(|_| CoreError::InputError("Failed to create mouse down event".to_string()))?;

                cg_event.post(CGEventTapLocation::HID);
            }
            MouseEventType::Up => {
                let button = event.button
                    .ok_or_else(|| CoreError::InputError("Mouse up requires button".to_string()))?;
                let cg_button = self.to_cg_mouse_button(button);

                let event_type = match button {
                    MouseButton::Left => CGEventType::LeftMouseUp,
                    MouseButton::Right => CGEventType::RightMouseUp,
                    MouseButton::Middle => CGEventType::OtherMouseUp,
                };

                let cg_event = CGEvent::new_mouse_event(
                    self.event_source.clone(),
                    event_type,
                    location,
                    cg_button,
                ).map_err(|_| CoreError::InputError("Failed to create mouse up event".to_string()))?;

                cg_event.post(CGEventTapLocation::HID);
            }
            MouseEventType::Scroll { delta_x, delta_y } => {
                // 滚轮事件（使用 CGEventCreateScrollWheelEvent）
                let cg_event = CGEvent::new_scroll_event(
                    self.event_source.clone(),
                    core_graphics::event::ScrollEventUnit::PIXEL,
                    2, // wheel count (vertical + horizontal)
                    (delta_y * 10.0) as i32, // 垂直滚动
                    (delta_x * 10.0) as i32, // 水平滚动
                    0,
                ).map_err(|_| CoreError::InputError("Failed to create scroll event".to_string()))?;

                cg_event.post(CGEventTapLocation::HID);
            }
        }

        Ok(())
    }

    fn inject_key(&mut self, event: &KeyEvent) -> Result<()> {
        let key_code = CGKeyCode(event.key_code as u16);
        let key_down = matches!(event.event_type, KeyEventType::Down);

        let cg_event = CGEvent::new_keyboard_event(
            self.event_source.clone(),
            key_code,
            key_down,
        ).map_err(|_| CoreError::InputError("Failed to create keyboard event".to_string()))?;

        cg_event.post(CGEventTapLocation::HID);

        Ok(())
    }
}
