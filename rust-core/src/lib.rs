pub mod error;
pub mod types;
pub mod capture;

// 模块声明（将在后续 task 中实现）
// pub mod codec;
// pub mod input;
// pub mod connection;
// pub mod api;

pub use error::{CoreError, Result};
pub use types::*;
pub use capture::{ScreenCapture, create_capturer};
