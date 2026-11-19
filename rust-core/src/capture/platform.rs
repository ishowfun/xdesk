use crate::{Frame, Result, ScreenInfo};

pub trait ScreenCapture: Send + Sync {
    fn start(&mut self) -> Result<()>;
    fn capture_frame(&mut self) -> Result<Frame>;
    fn stop(&mut self) -> Result<()>;
    fn get_screen_info(&self) -> Result<ScreenInfo>;
}

#[cfg(target_os = "windows")]
pub fn create_capturer() -> Result<Box<dyn ScreenCapture>> {
    use super::windows::WindowsCapture;
    Ok(Box::new(WindowsCapture::new()?))
}

#[cfg(target_os = "macos")]
pub fn create_capturer() -> Result<Box<dyn ScreenCapture>> {
    use super::macos::MacOSCapture;
    Ok(Box::new(MacOSCapture::new()?))
}

#[cfg(target_os = "android")]
pub fn create_capturer() -> Result<Box<dyn ScreenCapture>> {
    use super::android::AndroidCapture;
    Ok(Box::new(AndroidCapture::new()?))
}

#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "android")))]
pub fn create_capturer() -> Result<Box<dyn ScreenCapture>> {
    Err(crate::CoreError::PlatformNotSupported(
        "Current platform not supported".to_string(),
    ))
}
