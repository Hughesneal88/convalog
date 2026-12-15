//! Video metadata probing using FFmpeg

use crate::error::{LogConvertError, Result};
use crate::metadata::{
    ColorPrimaries, LogFormat, MatrixCoefficients, TransferCharacteristic, VideoMetadata,
};
use ffmpeg_next::format::context::Input;
use ffmpeg_next::media::Type;
use ffmpeg_next::DictionaryRef;
use std::path::Path;

/// Probe a video file and extract metadata
pub fn probe(path: &Path) -> Result<VideoMetadata> {
    // Open the input file
    let mut ictx = Input::open(path).map_err(LogConvertError::Ffmpeg)?;

    // Find stream info (this populates codec parameters, etc.)
    ictx.find_stream_info(None)
        .map_err(LogConvertError::Ffmpeg)?;

    // Find the first video stream
    let video_stream = ictx
        .streams()
        .best(Type::Video)
        .ok_or(LogConvertError::NoVideoStream)?;

    let params = video_stream.parameters();
    let codec = params.codec();
    let codec_name = codec.name().to_string();

    // Get video dimensions
    let width = params.width();
    let height = params.height();

    // Get bit depth from the codec parameters
    let bit_depth = get_bit_depth(&params);

    // Get color metadata from the stream
    let (color_primaries, transfer_characteristic, matrix_coefficients) =
        get_color_metadata(&video_stream);

    // Get duration
    let duration_seconds = get_duration(&ictx, &video_stream);

    // Get frame rate
    let frame_rate = video_stream.avg_frame_rate();

    // Detect log format using heuristics
    let (detected_log_format, confidence) = detect_log_format(
        &transfer_characteristic,
        &color_primaries,
        &matrix_coefficients,
        &codec_name,
        &ictx,
        &video_stream,
    );

    Ok(VideoMetadata {
        width,
        height,
        bit_depth,
        codec: codec_name,
        color_primaries,
        transfer_characteristic,
        matrix_coefficients,
        detected_log_format,
        confidence,
        duration_seconds,
        frame_rate,
    })
}

/// Get bit depth from codec parameters
fn get_bit_depth(params: &ffmpeg_next::codec::Parameters) -> u8 {
    // Try to get bit depth from the format
    let format = params.format();
    match format {
        ffmpeg_next::format::Pixel::YUV420P10LE
        | ffmpeg_next::format::Pixel::YUV422P10LE
        | ffmpeg_next::format::Pixel::YUV444P10LE
        | ffmpeg_next::format::Pixel::GBRP10LE
        | ffmpeg_next::format::Pixel::YUV420P10BE
        | ffmpeg_next::format::Pixel::YUV422P10BE
        | ffmpeg_next::format::Pixel::YUV444P10BE
        | ffmpeg_next::format::Pixel::GBRP10BE => 10,
        ffmpeg_next::format::Pixel::YUV420P12LE
        | ffmpeg_next::format::Pixel::YUV422P12LE
        | ffmpeg_next::format::Pixel::YUV444P12LE
        | ffmpeg_next::format::Pixel::GBRP12LE
        | ffmpeg_next::format::Pixel::YUV420P12BE
        | ffmpeg_next::format::Pixel::YUV422P12BE
        | ffmpeg_next::format::Pixel::YUV444P12BE
        | ffmpeg_next::format::Pixel::GBRP12BE => 12,
        ffmpeg_next::format::Pixel::YUV420P14LE
        | ffmpeg_next::format::Pixel::YUV422P14LE
        | ffmpeg_next::format::Pixel::YUV444P14LE
        | ffmpeg_next::format::Pixel::GBRP14LE
        | ffmpeg_next::format::Pixel::YUV420P14BE
        | ffmpeg_next::format::Pixel::YUV422P14BE
        | ffmpeg_next::format::Pixel::YUV444P14BE
        | ffmpeg_next::format::Pixel::GBRP14BE => 14,
        ffmpeg_next::format::Pixel::YUV420P16LE
        | ffmpeg_next::format::Pixel::YUV422P16LE
        | ffmpeg_next::format::Pixel::YUV444P16LE
        | ffmpeg_next::format::Pixel::GBRP16LE
        | ffmpeg_next::format::Pixel::YUV420P16BE
        | ffmpeg_next::format::Pixel::YUV422P16BE
        | ffmpeg_next::format::Pixel::YUV444P16BE
        | ffmpeg_next::format::Pixel::GBRP16BE => 16,
        _ => 8, // Default to 8-bit
    }
}

/// Get color metadata from video stream
fn get_color_metadata(
    stream: &ffmpeg_next::Stream,
) -> (
    Option<ColorPrimaries>,
    Option<TransferCharacteristic>,
    Option<MatrixCoefficients>,
) {
    let params = stream.parameters();

    // Note: ffmpeg-next Parameters API may have different method names
    // Using available methods based on ffmpeg-next API
    let color_primaries = params
        .colour_primaries()
        .map(ColorPrimaries::from)
        .and_then(filter_unknown_cp);
    let transfer_characteristic = params
        .transfer_characteristic()
        .map(TransferCharacteristic::from)
        .and_then(filter_unknown_tc);
    let matrix_coefficients = params
        .matrix_coefficients()
        .map(MatrixCoefficients::from)
        .and_then(filter_unknown_mc);

    (
        color_primaries,
        transfer_characteristic,
        matrix_coefficients,
    )
}

/// Filter out Unknown color primaries
fn filter_unknown_cp(cp: ColorPrimaries) -> Option<ColorPrimaries> {
    if cp == ColorPrimaries::Unknown {
        None
    } else {
        Some(cp)
    }
}

/// Filter out Unknown transfer characteristic
fn filter_unknown_tc(tc: TransferCharacteristic) -> Option<TransferCharacteristic> {
    if tc == TransferCharacteristic::Unknown {
        None
    } else {
        Some(tc)
    }
}

/// Filter out Unknown matrix coefficients
fn filter_unknown_mc(mc: MatrixCoefficients) -> Option<MatrixCoefficients> {
    if mc == MatrixCoefficients::Unknown {
        None
    } else {
        Some(mc)
    }
}

/// Get duration in seconds
fn get_duration(ictx: &Input, stream: &ffmpeg_next::Stream) -> f64 {
    // Try stream duration first
    let duration = stream.duration().unwrap_or(0);
    if duration != 0 {
        let time_base = stream.time_base();
        // Guard against zero division
        if time_base.1 == 0 {
            return 0.0;
        }
        return duration as f64 * time_base.0 as f64 / time_base.1 as f64;
    }

    // Fall back to container duration
    let duration = ictx.duration().unwrap_or(0);
    if duration != 0 {
        return duration as f64 / ffmpeg_next::ffi::AV_TIME_BASE as f64;
    }

    0.0
}

/// Detect log format using heuristics
fn detect_log_format(
    transfer_characteristic: &Option<TransferCharacteristic>,
    color_primaries: &Option<ColorPrimaries>,
    _matrix_coefficients: &Option<MatrixCoefficients>,
    codec_name: &str,
    ictx: &Input,
    stream: &ffmpeg_next::Stream,
) -> (Option<LogFormat>, f32) {
    // Check transfer characteristic first (strongest indicator)
    if let Some(tc) = transfer_characteristic {
        match tc {
            TransferCharacteristic::Log100 | TransferCharacteristic::Log316 => {
                return detect_from_metadata(ictx, stream, codec_name, color_primaries);
            }
            TransferCharacteristic::AribStdB67 => {
                // HLG is a display-referred format, not a log encoding
                // Check vendor metadata but return Unknown with low confidence if no vendor match
                if let Some((log_format, confidence)) =
                    check_vendor_metadata_with_confidence(ictx, stream)
                {
                    return (Some(log_format), confidence);
                }
                return (Some(LogFormat::Unknown), 0.2);
            }
            TransferCharacteristic::Smpte2084 => {
                // PQ - not log, but could be HDR
                return (Some(LogFormat::Unknown), 0.3);
            }
            _ => {}
        }
    }

    // Check vendor metadata in stream side data or dictionary
    if let Some((log_format, confidence)) = check_vendor_metadata_with_confidence(ictx, stream) {
        return (Some(log_format), confidence);
    }

    // Check codec name for known log formats (weak hint, only use if vendor metadata found)
    let codec_lower = codec_name.to_lowercase();
    if codec_lower.contains("prores") {
        // ProRes is a container codec used for many formats - only use as hint to check vendor metadata
        if let Some((log_format, confidence)) = check_vendor_metadata_with_confidence(ictx, stream)
        {
            return (Some(log_format), confidence * 0.8);
        }
        return (Some(LogFormat::Unknown), 0.3);
    }

    (None, 0.0)
}

/// Detect log format from vendor metadata and color properties
fn detect_from_metadata(
    ictx: &Input,
    stream: &ffmpeg_next::Stream,
    codec_name: &str,
    color_primaries: &Option<ColorPrimaries>,
) -> (Option<LogFormat>, f32) {
    // Check for vendor-specific metadata in the stream
    if let Some((log_format, confidence)) = check_vendor_metadata_with_confidence(ictx, stream) {
        return (Some(log_format), confidence);
    }

    // Check codec-specific hints (weaker, lower confidence)
    let codec_lower = codec_name.to_lowercase();

    // Sony cameras often use S-Log with specific color primaries
    if let Some(cp) = color_primaries {
        match cp {
            ColorPrimaries::Bt2020 => {
                // BT.2020 alone is not enough to identify S-Log3 - many cameras use it
                // Only use as weak hint if vendor metadata is not available
                if codec_lower.contains("sony") || codec_lower.contains("mxf") {
                    return (Some(LogFormat::SLog3), 0.4);
                }
            }
            ColorPrimaries::Smpte428 | ColorPrimaries::Smpte431 | ColorPrimaries::Smpte432 => {
                // DCI-P3 primaries often used with log
                return (Some(LogFormat::Unknown), 0.3);
            }
            _ => {}
        }
    }

    // Check container format for hints (very weak)
    if let Some(format_name) = ictx.format().name() {
        let fmt_lower = format_name.to_lowercase();
        if fmt_lower.contains("mov") || fmt_lower.contains("mp4") {
            // QuickTime/MOV often contains camera metadata
            return (Some(LogFormat::Unknown), 0.2);
        }
    }

    (None, 0.0)
}

/// Check vendor-specific metadata in stream and container with confidence
fn check_vendor_metadata_with_confidence(
    ictx: &Input,
    stream: &ffmpeg_next::Stream,
) -> Option<(LogFormat, f32)> {
    // Check stream metadata dictionary
    let stream_metadata = stream.metadata();

    // Check for ARRI metadata
    if let Some(confidence) = check_arri_metadata(&stream_metadata) {
        return Some((LogFormat::ArriLogC, confidence));
    }

    // Check for Sony metadata
    if let Some((log_format, confidence)) = check_sony_metadata(&stream_metadata) {
        return Some((log_format, confidence));
    }

    // Check for Canon metadata
    if let Some((log_format, confidence)) = check_canon_metadata(&stream_metadata) {
        return Some((log_format, confidence));
    }

    // Check for Panasonic metadata
    if let Some((log_format, confidence)) = check_panasonic_metadata(&stream_metadata) {
        return Some((log_format, confidence));
    }

    // Check for RED metadata
    if let Some((log_format, confidence)) = check_red_metadata(&stream_metadata) {
        return Some((log_format, confidence));
    }

    // Check for Nikon metadata
    if let Some(confidence) = check_nikon_metadata(&stream_metadata) {
        return Some((LogFormat::NLog, confidence));
    }

    // Check for Fuji metadata
    if let Some(confidence) = check_fuji_metadata(&stream_metadata) {
        return Some((LogFormat::FLog, confidence));
    }

    // Check for Blackmagic Design metadata
    if let Some(confidence) = check_bmd_metadata(&stream_metadata) {
        return Some((LogFormat::BmdFilm, confidence));
    }

    // Check container metadata
    let container_metadata = ictx.metadata();
    if let Some(confidence) = check_arri_metadata(&container_metadata) {
        return Some((LogFormat::ArriLogC, confidence * 0.9));
    }
    if let Some((log_format, confidence)) = check_sony_metadata(&container_metadata) {
        return Some((log_format, confidence * 0.9));
    }
    if let Some((log_format, confidence)) = check_canon_metadata(&container_metadata) {
        return Some((log_format, confidence * 0.9));
    }
    if let Some((log_format, confidence)) = check_panasonic_metadata(&container_metadata) {
        return Some((log_format, confidence * 0.9));
    }
    if let Some((log_format, confidence)) = check_red_metadata(&container_metadata) {
        return Some((log_format, confidence * 0.9));
    }
    if let Some(confidence) = check_nikon_metadata(&container_metadata) {
        return Some((LogFormat::NLog, confidence * 0.9));
    }
    if let Some(confidence) = check_fuji_metadata(&container_metadata) {
        return Some((LogFormat::FLog, confidence * 0.9));
    }
    if let Some(confidence) = check_bmd_metadata(&container_metadata) {
        return Some((LogFormat::BmdFilm, confidence * 0.9));
    }

    None
}

/// Check vendor-specific metadata in stream and container (legacy, for backward compatibility)
fn check_vendor_metadata(ictx: &Input, stream: &ffmpeg_next::Stream) -> Option<LogFormat> {
    check_vendor_metadata_with_confidence(ictx, stream).map(|(lf, _)| lf)
}

/// Check for ARRI metadata
fn check_arri_metadata(metadata: &DictionaryRef) -> Option<f32> {
    // ARRI uses specific tags like "arri", "logc", etc.
    for (key, value) in metadata.iter() {
        let key_lower = key.to_lowercase();
        let value_lower = value.to_lowercase();
        if key_lower.contains("arri") || key_lower.contains("logc") {
            // Check if value also confirms
            if value_lower.contains("arri")
                || value_lower.contains("logc")
                || value_lower.contains("log-c")
            {
                return Some(0.95);
            }
            return Some(0.85);
        }
    }
    None
}

/// Check for Sony metadata
fn check_sony_metadata(metadata: &DictionaryRef) -> Option<(LogFormat, f32)> {
    for (key, value) in metadata.iter() {
        let key_lower = key.to_lowercase();
        let value_lower = value.to_lowercase();

        // Check common camera metadata keys
        let is_camera_key = key_lower.contains("sony")
            || key_lower.contains("slog")
            || key_lower.contains("camera_model")
            || key_lower.contains("model_name")
            || key_lower.contains("make")
            || key_lower.contains("model");

        if is_camera_key {
            if value_lower.contains("slog3") || value_lower.contains("s-log3") {
                return Some((LogFormat::SLog3, 0.95));
            }
            if value_lower.contains("slog2") || value_lower.contains("s-log2") {
                return Some((LogFormat::SLog2, 0.95));
            }
            if value_lower.contains("slog") || value_lower.contains("s-log") {
                return Some((LogFormat::SLog, 0.9));
            }
        }
    }
    None
}

/// Check for Canon metadata
fn check_canon_metadata(metadata: &DictionaryRef) -> Option<(LogFormat, f32)> {
    for (key, value) in metadata.iter() {
        let key_lower = key.to_lowercase();
        let value_lower = value.to_lowercase();

        let is_camera_key = key_lower.contains("canon")
            || key_lower.contains("clog")
            || key_lower.contains("camera_model")
            || key_lower.contains("model_name")
            || key_lower.contains("make")
            || key_lower.contains("model");

        if is_camera_key {
            if value_lower.contains("clog3") || value_lower.contains("c-log3") {
                return Some((LogFormat::CLog3, 0.95));
            }
            if value_lower.contains("clog2") || value_lower.contains("c-log2") {
                return Some((LogFormat::CLog2, 0.95));
            }
            if value_lower.contains("clog") || value_lower.contains("c-log") {
                return Some((LogFormat::CanonLog, 0.9));
            }
        }
    }
    None
}

/// Check for Panasonic metadata
fn check_panasonic_metadata(metadata: &DictionaryRef) -> Option<(LogFormat, f32)> {
    for (key, value) in metadata.iter() {
        let key_lower = key.to_lowercase();
        let value_lower = value.to_lowercase();

        let is_camera_key = key_lower.contains("panasonic")
            || key_lower.contains("vlog")
            || key_lower.contains("v-log")
            || key_lower.contains("camera_model")
            || key_lower.contains("model_name")
            || key_lower.contains("make")
            || key_lower.contains("model");

        if is_camera_key {
            if value_lower.contains("vlog") || value_lower.contains("v-log") {
                return Some((LogFormat::VLog, 0.95));
            }
        }
    }
    None
}

/// Check for RED metadata
fn check_red_metadata(metadata: &DictionaryRef) -> Option<(LogFormat, f32)> {
    for (key, value) in metadata.iter() {
        let key_lower = key.to_lowercase();
        let value_lower = value.to_lowercase();

        let is_camera_key = key_lower.contains("red")
            || key_lower.contains("log3g10")
            || key_lower.contains("logfilm")
            || key_lower.contains("camera_model")
            || key_lower.contains("model_name")
            || key_lower.contains("make")
            || key_lower.contains("model");

        if is_camera_key {
            if value_lower.contains("log3g10") {
                return Some((LogFormat::RedLog3G10, 0.95));
            }
            if value_lower.contains("logfilm") {
                return Some((LogFormat::RedLogFilm, 0.95));
            }
        }
    }
    None
}

/// Check for Nikon metadata
fn check_nikon_metadata(metadata: &DictionaryRef) -> Option<f32> {
    for (key, value) in metadata.iter() {
        let key_lower = key.to_lowercase();
        let value_lower = value.to_lowercase();
        let is_camera_key = key_lower.contains("nikon")
            || key_lower.contains("camera_model")
            || key_lower.contains("model_name")
            || key_lower.contains("make")
            || key_lower.contains("model");
        if is_camera_key && (value_lower.contains("n-log") || value_lower.contains("nlog")) {
            return Some(0.95);
        }
    }
    None
}

/// Check for Fuji metadata
fn check_fuji_metadata(metadata: &DictionaryRef) -> Option<f32> {
    for (key, value) in metadata.iter() {
        let key_lower = key.to_lowercase();
        let value_lower = value.to_lowercase();
        let is_camera_key = key_lower.contains("fuji")
            || key_lower.contains("fujifilm")
            || key_lower.contains("camera_model")
            || key_lower.contains("model_name")
            || key_lower.contains("make")
            || key_lower.contains("model");
        if is_camera_key && (value_lower.contains("f-log") || value_lower.contains("flog")) {
            return Some(0.95);
        }
    }
    None
}

/// Check for Blackmagic Design metadata
fn check_bmd_metadata(metadata: &DictionaryRef) -> Option<f32> {
    for (key, value) in metadata.iter() {
        let key_lower = key.to_lowercase();
        let value_lower = value.to_lowercase();
        let is_camera_key = key_lower.contains("blackmagic")
            || key_lower.contains("bmd")
            || key_lower.contains("camera_model")
            || key_lower.contains("model_name")
            || key_lower.contains("make")
            || key_lower.contains("model");
        if is_camera_key && (value_lower.contains("bmd film") || value_lower.contains("bmdfilm")) {
            return Some(0.95);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use ffmpeg_next::Dictionary;

    fn create_test_dict(entries: &[(&str, &str)]) -> Dictionary {
        let mut dict = Dictionary::new();
        for (k, v) in entries {
            dict.set(k, v);
        }
        dict
    }

    #[test]
    fn test_check_arri_metadata() {
        // Positive case - ARRI key with ARRI value
        let dict = create_test_dict(&[("camera_model", "ARRI ALEXA Mini"), ("logc", "true")]);
        assert_eq!(check_arri_metadata(&dict), Some(0.95));

        // Positive case - ARRI key only
        let dict = create_test_dict(&[("arri", "true")]);
        assert_eq!(check_arri_metadata(&dict), Some(0.85));

        // Negative case - no ARRI metadata
        let dict = create_test_dict(&[("camera_model", "Sony FX3"), ("slog3", "true")]);
        assert_eq!(check_arri_metadata(&dict), None);
    }

    #[test]
    fn test_check_sony_metadata() {
        // Positive case - S-Log3 in value
        let dict = create_test_dict(&[("camera_model", "Sony FX3"), ("slog3", "true")]);
        assert_eq!(check_sony_metadata(&dict), Some((LogFormat::SLog3, 0.95)));

        // Positive case - S-Log2
        let dict = create_test_dict(&[
            ("make", "Sony"),
            ("model_name", "A7S III"),
            ("gamma", "S-Log2"),
        ]);
        assert_eq!(check_sony_metadata(&dict), Some((LogFormat::SLog2, 0.95)));

        // Positive case - generic S-Log
        let dict = create_test_dict(&[("camera_model", "Sony"), ("gamma", "S-Log")]);
        assert_eq!(check_sony_metadata(&dict), Some((LogFormat::SLog, 0.9)));

        // Negative case - no Sony metadata
        let dict = create_test_dict(&[("camera_model", "Canon R5"), ("clog3", "true")]);
        assert_eq!(check_sony_metadata(&dict), None);
    }

    #[test]
    fn test_check_canon_metadata() {
        // Positive case - C-Log3
        let dict = create_test_dict(&[("camera_model", "Canon R5"), ("clog3", "true")]);
        assert_eq!(check_canon_metadata(&dict), Some((LogFormat::CLog3, 0.95)));

        // Positive case - C-Log2
        let dict = create_test_dict(&[
            ("make", "Canon"),
            ("model_name", "C300"),
            ("gamma", "C-Log2"),
        ]);
        assert_eq!(check_canon_metadata(&dict), Some((LogFormat::CLog2, 0.95)));

        // Positive case - generic C-Log
        let dict = create_test_dict(&[("camera_model", "Canon"), ("gamma", "C-Log")]);
        assert_eq!(check_canon_metadata(&dict), Some((LogFormat::CanonLog, 0.9)));

        // Negative case
        let dict = create_test_dict(&[("camera_model", "Sony FX3")]);
        assert_eq!(check_canon_metadata(&dict), None);
    }

    #[test]
    fn test_check_panasonic_metadata() {
        // Positive case - V-Log
        let dict = create_test_dict(&[("camera_model", "Panasonic GH6"), ("vlog", "true")]);
        assert_eq!(
            check_panasonic_metadata(&dict),
            Some((LogFormat::VLog, 0.95))
        );

        // Positive case - V-Log L
        let dict = create_test_dict(&[
            ("make", "Panasonic"),
            ("model_name", "S1H"),
            ("gamma", "V-Log"),
        ]);
        assert_eq!(
            check_panasonic_metadata(&dict),
            Some((LogFormat::VLog, 0.95))
        );

        // Negative case
        let dict = create_test_dict(&[("camera_model", "Sony FX3")]);
        assert_eq!(check_panasonic_metadata(&dict), None);
    }

    #[test]
    fn test_check_red_metadata() {
        // Positive case - RED Log3G10
        let dict = create_test_dict(&[("camera_model", "RED KOMODO"), ("log3g10", "true")]);
        assert_eq!(
            check_red_metadata(&dict),
            Some((LogFormat::RedLog3G10, 0.95))
        );

        // Positive case - RED LogFilm
        let dict = create_test_dict(&[
            ("make", "RED"),
            ("model_name", "V-RAPTOR"),
            ("gamma", "LogFilm"),
        ]);
        assert_eq!(
            check_red_metadata(&dict),
            Some((LogFormat::RedLogFilm, 0.95))
        );

        // Negative case
        let dict = create_test_dict(&[("camera_model", "Sony FX3")]);
        assert_eq!(check_red_metadata(&dict), None);
    }

    #[test]
    fn test_check_nikon_metadata() {
        // Positive case
        let dict = create_test_dict(&[("camera_model", "Nikon Z9"), ("n-log", "true")]);
        assert_eq!(check_nikon_metadata(&dict), Some(0.95));

        // Positive case - alternative spelling
        let dict = create_test_dict(&[("make", "Nikon"), ("model_name", "Z9"), ("gamma", "NLog")]);
        assert_eq!(check_nikon_metadata(&dict), Some(0.95));

        // Negative case
        let dict = create_test_dict(&[("camera_model", "Sony FX3")]);
        assert_eq!(check_nikon_metadata(&dict), None);
    }

    #[test]
    fn test_check_fuji_metadata() {
        // Positive case
        let dict = create_test_dict(&[("camera_model", "Fujifilm X-H2S"), ("f-log", "true")]);
        assert_eq!(check_fuji_metadata(&dict), Some(0.95));

        // Positive case - alternative spelling
        let dict = create_test_dict(&[
            ("make", "Fuji"),
            ("model_name", "GFX 100S"),
            ("gamma", "FLog"),
        ]);
        assert_eq!(check_fuji_metadata(&dict), Some(0.95));

        // Negative case
        let dict = create_test_dict(&[("camera_model", "Sony FX3")]);
        assert_eq!(check_fuji_metadata(&dict), None);
    }

    #[test]
    fn test_check_bmd_metadata() {
        // Positive case
        let dict = create_test_dict(&[
            ("camera_model", "Blackmagic Pocket 6K"),
            ("bmd film", "true"),
        ]);
        assert_eq!(check_bmd_metadata(&dict), Some(0.95));

        // Positive case - alternative
        let dict = create_test_dict(&[
            ("make", "Blackmagic Design"),
            ("model_name", "URSA Mini Pro"),
            ("gamma", "BMDFilm"),
        ]);
        assert_eq!(check_bmd_metadata(&dict), Some(0.95));

        // Negative case
        let dict = create_test_dict(&[("camera_model", "Sony FX3")]);
        assert_eq!(check_bmd_metadata(&dict), None);
    }

    #[test]
    fn test_filter_unknown_cp() {
        assert_eq!(
            filter_unknown_cp(ColorPrimaries::Bt709),
            Some(ColorPrimaries::Bt709)
        );
        assert_eq!(
            filter_unknown_cp(ColorPrimaries::Bt2020),
            Some(ColorPrimaries::Bt2020)
        );
        assert_eq!(filter_unknown_cp(ColorPrimaries::Unknown), None);
    }

    #[test]
    fn test_filter_unknown_tc() {
        assert_eq!(
            filter_unknown_tc(TransferCharacteristic::Bt709),
            Some(TransferCharacteristic::Bt709)
        );
        assert_eq!(
            filter_unknown_tc(TransferCharacteristic::Smpte2084),
            Some(TransferCharacteristic::Smpte2084)
        );
        assert_eq!(
            filter_unknown_tc(TransferCharacteristic::AribStdB67),
            Some(TransferCharacteristic::AribStdB67)
        );
        assert_eq!(filter_unknown_tc(TransferCharacteristic::Unknown), None);
    }

    #[test]
    fn test_filter_unknown_mc() {
        assert_eq!(
            filter_unknown_mc(MatrixCoefficients::Bt709),
            Some(MatrixCoefficients::Bt709)
        );
        assert_eq!(
            filter_unknown_mc(MatrixCoefficients::Bt2020nc),
            Some(MatrixCoefficients::Bt2020nc)
        );
        assert_eq!(filter_unknown_mc(MatrixCoefficients::Unknown), None);
    }
}
