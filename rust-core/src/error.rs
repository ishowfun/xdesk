use thiserror::Error;

pub type Result<T> = std::result::Result<T, CoreError>;

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("Platform not supported: {0}")]
    PlatformNotSupported(String),

    #[error("Screen capture error: {0}")]
    CaptureError(String),

    #[error("Encoder error: {0}")]
    EncoderError(String),

    #[error("Input injection error: {0}")]
    InputError(String),

    #[error("WebRTC error: {0}")]
    WebRTCError(String),

    #[error("FFI error: {0}")]
    FFIError(String),

    #[error("IO error: {0}")]
    IOError(#[from] std::io::Error),

    #[error("Other error: {0}")]
    Other(String),
}
