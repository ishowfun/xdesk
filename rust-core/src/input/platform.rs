use crate::{MouseEvent, KeyEvent, Result};

pub trait InputInjector: Send + Sync {
    fn inject_mouse(&mut self, event: &MouseEvent) -> Result<()>;
    fn inject_key(&mut self, event: &KeyEvent) -> Result<()>;
}

#[cfg(target_os = "windows")]
pub fn create_injector() -> Result<Box<dyn InputInjector>> {
    use super::windows::WindowsInjector;
    Ok(Box::new(WindowsInjector::new()?))
}

#[cfg(target_os = "macos")]
pub fn create_injector() -> Result<Box<dyn InputInjector>> {
    use super::macos::MacOSInjector;
    Ok(Box::new(MacOSInjector::new()?))
}

#[cfg(target_os = "android")]
pub fn create_injector() -> Result<Box<dyn InputInjector>> {
    use super::android::AndroidInjector;
    Ok(Box::new(AndroidInjector::new()?))
}

#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "android")))]
pub fn create_injector() -> Result<Box<dyn InputInjector>> {
    Err(crate::CoreError::PlatformNotSupported(
        "Current platform not supported".to_string(),
    ))
}
