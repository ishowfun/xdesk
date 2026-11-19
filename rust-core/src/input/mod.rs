mod platform;

#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "macos")]
mod macos;

#[cfg(target_os = "android")]
mod android;

pub use platform::{InputInjector, create_injector};
