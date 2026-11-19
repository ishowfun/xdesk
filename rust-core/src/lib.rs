pub mod error;
pub mod types;
pub mod capture;
pub mod input;

// 模块声明（将在后续 task 中实现）
// pub mod codec;
// pub mod connection;
// pub mod api;

pub use error::{CoreError, Result};
pub use types::*;
pub use capture::{ScreenCapture, create_capturer};
pub use input::{InputInjector, create_injector};
