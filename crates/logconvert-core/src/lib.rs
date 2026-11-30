//! logconvert-core - Core engine for LogConvert

pub mod error;
pub mod metadata;
pub mod probe;

pub use error::{LogConvertError, Result};
pub use metadata::{
    ColorPrimaries, LogFormat, MatrixCoefficients, TransferCharacteristic, VideoMetadata,
};
pub use probe::probe;