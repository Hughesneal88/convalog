//! logconvert-core - Core engine for LogConvert
#![feature(portable_simd)]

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
pub use ffmpeg_utils::{
    calculate_bitrate, codec_supports_pixel_format, find_codec, get_video_stream_info,
    optimal_pixel_format, parse_pixel_format, parse_rational, set_dnxhr_options, set_h264_options,
    set_prores_options, VideoStreamInfo,
};
pub use grade::{
    apply_grade, apply_primary, evaluate_curve, hsl_qualifier_mask, CreativeGrade, CurveSet,
    GradeParams, PrimaryGrade, Qualifier,
};
pub use lut::{bake_luts, BlendMode, Lut1D, Lut3D, LutLayer};
pub use lut_parser::{parse_3dl, parse_cube, parse_cube_1d, parse_look, to_3dl, to_cube};
pub use metadata::{
    ColorPrimaries, LogFormat, MatrixCoefficients, TransferCharacteristic, VideoMetadata,
};
pub use ocio::apply_ocio_transform;
pub use pipeline::{
    convert, Codec, ColorTags, Container, ConversionPipeline, ConversionResult, OutputConfig,
    VideoFrameData, VideoInput,
};
pub use probe::probe;
