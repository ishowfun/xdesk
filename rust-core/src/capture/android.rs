#[cfg(target_os = "android")]
use crate::{Frame, Result, ScreenInfo, CoreError};
#[cfg(target_os = "android")]
use super::platform::ScreenCapture;

#[cfg(target_os = "android")]
pub struct AndroidCapture {
    width: u32,
    height: u32,
    surface_handle: Option<u64>, // Java Surface 指针
}

#[cfg(target_os = "android")]
impl AndroidCapture {
    pub fn new() -> Result<Self> {
        tracing::info!("Initializing Android MediaProjection capture");
        Ok(Self {
            width: 1080,
            height: 1920,
            surface_handle: None,
        })
    }

    pub fn set_surface(&mut self, surface_ptr: u64) {
        self.surface_handle = Some(surface_ptr);
    }
}

#[cfg(target_os = "android")]
impl ScreenCapture for AndroidCapture {
    fn start(&mut self) -> Result<()> {
        // 注意：实际的 MediaProjection 启动在 Java 层完成
        // 这里只是标记状态
        tracing::info!("Android screen capture started");
        Ok(())
    }

    fn capture_frame(&mut self) -> Result<Frame> {
        // Android 使用 MediaProjection + MediaCodec
        // 帧数据直接从 Surface 喂给硬件编码器
        // 这个方法可能不需要实现，因为编码在 MediaCodec 中完成
        Err(CoreError::CaptureError("Android uses MediaCodec directly - frames go to encoder surface".to_string()))
    }

    fn stop(&mut self) -> Result<()> {
        tracing::info!("Android screen capture stopped");
        Ok(())
    }

    fn get_screen_info(&self) -> Result<ScreenInfo> {
        Ok(ScreenInfo {
            width: self.width,
            height: self.height,
            scale_factor: 3.0, // 高 DPI 设备
            refresh_rate: 60,
        })
    }
}
