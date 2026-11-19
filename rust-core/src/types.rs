use serde::{Deserialize, Serialize};

#[derive(Debug, Clone)]
pub struct Frame {
    pub width: u32,
    pub height: u32,
    pub data: Vec<u8>,
    pub stride: usize,
    pub format: PixelFormat,
    pub timestamp: u64,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum PixelFormat {
    BGRA,
    RGBA,
    NV12,
    I420,
}

#[derive(Debug, Clone)]
pub struct ScreenInfo {
    pub width: u32,
    pub height: u32,
    pub scale_factor: f32,
    pub refresh_rate: u32,
}

#[derive(Debug, Clone, Copy)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
}

#[derive(Debug, Clone)]
pub struct MouseEvent {
    pub x: f32,
    pub y: f32,
    pub button: Option<MouseButton>,
    pub event_type: MouseEventType,
}

#[derive(Debug, Clone, Copy)]
pub enum MouseEventType {
    Move,
    Down,
    Up,
    Scroll { delta_x: f32, delta_y: f32 },
}

#[derive(Debug, Clone)]
pub struct KeyEvent {
    pub key_code: u32,
    pub event_type: KeyEventType,
}

#[derive(Debug, Clone, Copy)]
pub enum KeyEventType {
    Down,
    Up,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum QualityMode {
    Performance,  // 性能优先
    Balanced,     // 平衡
    Quality,      // 画质优先
}
