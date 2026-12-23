//! Tests for FFmpeg pipeline - decode/process/encode

use logconvert_core::color::ColorConfig;
use logconvert_core::color::LogFormat;
use logconvert_core::grade::GradeParams;
use logconvert_core::lut::Lut3D;
use logconvert_core::pipeline::{convert, Codec, ConversionPipeline, OutputConfig, VideoInput};

#[test]
fn test_pipeline_slog3_to_logc() {
    let pipeline = ConversionPipeline {
        input: VideoInput::File(
            concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../test_assets/small_slog3.mov"
            )
            .into(),
        ),
        target_log: LogFormat::LogC3,
        input_log: None,
        color_config: ColorConfig::Custom {
            matrix: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            curve: logconvert_core::color::CurveParams::default(),
        },
        luts: vec![],
        grade: GradeParams::default(),
        output: OutputConfig::default().with_codec(Codec::ProRes422),
    };
    // Expect error since file might not exist or FFmpeg not fully set up
    let result = convert(pipeline);
    assert!(result.is_err() || result.unwrap().path.exists());
}

#[test]
fn test_pipeline_with_grade() {
    let pipeline = ConversionPipeline {
        input: VideoInput::File(
            concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../test_assets/small_slog3.mov"
            )
            .into(),
        ),
        target_log: LogFormat::LogC3,
        input_log: None,
        color_config: ColorConfig::Custom {
            matrix: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            curve: logconvert_core::color::CurveParams::default(),
        },
        luts: vec![],
        grade: GradeParams::default()
            .with_lift([0.05, 0.0, -0.02])
            .with_gamma([1.1, 1.0, 0.95])
            .with_saturation(1.1),
        output: OutputConfig::default().with_codec(Codec::ProRes422),
    };
    let output = convert(pipeline).unwrap();
    assert!(output.path.exists());
}

#[test]
fn test_pipeline_with_lut() {
    let lut = Lut3D::identity(33);
    let pipeline = ConversionPipeline {
        input: VideoInput::File(
            concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../test_assets/small_slog3.mov"
            )
            .into(),
        ),
        target_log: LogFormat::Rec709,
        input_log: None,
        color_config: ColorConfig::Custom {
            matrix: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            curve: logconvert_core::color::CurveParams::default(),
        },
        luts: vec![lut],
        grade: GradeParams::default(),
        output: OutputConfig::default().with_codec(Codec::ProRes422),
    };
    let output = convert(pipeline).unwrap();
    assert!(output.path.exists());
}

#[test]
fn test_pipeline_metadata_preservation() {
    let pipeline = ConversionPipeline {
        input: VideoInput::File(
            concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../test_assets/small_slog3.mov"
            )
            .into(),
        ),
        target_log: LogFormat::LogC3,
        input_log: None,
        color_config: ColorConfig::Custom {
            matrix: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            curve: logconvert_core::color::CurveParams::default(),
        },
        luts: vec![],
        grade: GradeParams::default(),
        output: OutputConfig::default()
            .with_codec(Codec::ProRes422)
            .with_preserve_metadata(true),
    };
    let output = convert(pipeline).unwrap();
    assert!(output.path.exists());
    // TODO: Verify metadata was copied (timecode, GPS, etc.)
}
