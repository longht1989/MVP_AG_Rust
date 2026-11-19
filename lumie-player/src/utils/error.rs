use std::path::PathBuf;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum LumieError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Serialization error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("FFmpeg error: {0}")]
    Ffmpeg(String),

    #[error("Mpv error: code {0}, {1}")]
    Mpv(i32, String),

    #[error("File not found: {0}")]
    FileNotFound(PathBuf),

    #[error("Invalid operation: {0}")]
    InvalidOperation(String),
}

pub type Result<T> = std::result::Result<T, LumieError>;
