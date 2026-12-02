//! Error types for logconvert-core

use thiserror::Error;

#[derive(Error, Debug)]
pub enum LogConvertError {
    #[error("FFmpeg error: {0}")]
    Ffmpeg(#[from] ffmpeg_next::Error),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("No video stream found in file")]
    NoVideoStream,

    #[error("Failed to probe video metadata: {0}")]
    ProbeFailed(String),

    #[error("Invalid color metadata: {0}")]
    InvalidColorMetadata(String),

    #[error("Unsupported codec: {0}")]
    UnsupportedCodec(String),

    #[error("LUT error: {0}")]
    Lut(String),

    #[error("OCIO error: {0}")]
    Ocio(String),

    #[error("Pipeline error: {0}")]
    Pipeline(String),
}

pub type Result<T> = std::result::Result<T, LogConvertError>;
