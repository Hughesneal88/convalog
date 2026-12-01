//! logconvert-core - Core engine for LogConvert

pub mod color;
pub mod error;
pub mod ffmpeg_utils;
pub mod grade;
pub mod lut;
pub mod lut_parser;
pub mod metadata;
pub mod ocio;
pub mod pipeline;
pub mod probe;
pub mod simd_color;

pub use color::{AcesVersion, ColorConfig, CurveParams};
pub use error::{LogConvertError, Result};
pub use ffmpeg_utils::{VideoStreamInfo, find_codec, parse_pixel_format, parse_rational, get_video_stream_info, codec_supports_pixel_format, optimal_pixel_format, set_prores_options, set_h264_options, set_dnxhr_options, calculate_bitrate};
pub use grade::{GradeParams, PrimaryGrade, CurveSet, Qualifier, CreativeGrade, apply_primary, apply_grade, evaluate_curve, hsl_qualifier_mask};
pub use lut::{Lut1D, Lut3D, LutLayer, BlendMode, bake_luts};
pub use lut_parser::{parse_cube, parse_cube_1d, parse_3dl, parse_look, to_cube, to_3dl};
pub use metadata::{
    ColorPrimaries, LogFormat, MatrixCoefficients, TransferCharacteristic, VideoMetadata,
};
pub use ocio::apply_ocio_transform;
pub use pipeline::{ConversionPipeline, convert, VideoInput, OutputConfig, Codec, Container, ColorTags, ConversionResult, VideoFrameData};
pub use probe::probe;