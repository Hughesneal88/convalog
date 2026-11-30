//! logconvert-core - Core engine for LogConvert

pub mod color;
pub mod error;
pub mod metadata;
pub mod ocio;
pub mod probe;

pub use color::{AcesVersion, ColorConfig, CurveParams};
pub use error::{LogConvertError, Result};
pub use metadata::{
    ColorPrimaries, LogFormat, MatrixCoefficients, TransferCharacteristic, VideoMetadata,
};
pub use ocio::apply_ocio_transform;
pub use probe::probe;