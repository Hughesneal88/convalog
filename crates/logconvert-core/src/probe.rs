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

    let color_primaries = params.color_primaries().map(ColorPrimaries::from);
    let transfer_characteristic = params.color_trc().map(TransferCharacteristic::from);
    let matrix_coefficients = params.color_space().map(MatrixCoefficients::from);

    (color_primaries, transfer_characteristic, matrix_coefficients)
}

/// Get duration in seconds
fn get_duration(
    ictx: &Input,
    stream: &ffmpeg_next::Stream,
) -> f64 {
    // Try stream duration first
    if let Some(duration) = stream.duration() {
        let time_base = stream.time_base();
        return duration as f64 * time_base.0 as f64 / time_base.1 as f64;
    }

    // Fall back to container duration
    if let Some(duration) = ictx.duration() {
        return duration as f64 / ffmpeg_next::ffi::AV_TIME_BASE as f64;
    }

    0.0
}

/// Detect log format using heuristics
fn detect_log_format(
    transfer_characteristic: &Option<TransferCharacteristic>,
    color_primaries: &Option<ColorPrimaries>,
    matrix_coefficients: &Option<MatrixCoefficients>,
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
                // HLG - could be log or not, check metadata
                return detect_from_metadata(ictx, stream, codec_name, color_primaries);
            }
            TransferCharacteristic::Smpte2084 => {
                // PQ - not log, but could be HDR
                return (Some(LogFormat::Unknown), 0.3);
            }
            _ => {}
        }
    }

    // Check codec name for known log formats
    let codec_lower = codec_name.to_lowercase();
    if codec_lower.contains("prores") {
        // ProRes often carries log - check metadata
        return detect_from_metadata(ictx, stream, codec_name, color_primaries);
    }

    // Check vendor metadata in stream side data or dictionary
    if let Some(log_format) = check_vendor_metadata(ictx, stream) {
        return (Some(log_format), 0.8);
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
    if let Some(log_format) = check_vendor_metadata(ictx, stream) {
        return (Some(log_format), 0.9);
    }

    // Check codec-specific hints
    let codec_lower = codec_name.to_lowercase();

    // Sony cameras often use S-Log with specific color primaries
    if let Some(cp) = color_primaries {
        match cp {
            ColorPrimaries::Bt2020 => {
                // Could be S-Log3, V-Log, etc.
                if codec_lower.contains("sony") || codec_lower.contains("mxf") {
                    return (Some(LogFormat::SLog3), 0.7);
                }
            }
            ColorPrimaries::Smpte428 | ColorPrimaries::Smpte431 | ColorPrimaries::Smpte432 => {
                // DCI-P3 primaries often used with log
                return (Some(LogFormat::Unknown), 0.5);
            }
            _ => {}
        }
    }

    // Check container format for hints
    if let Some(format_name) = ictx.format().name().to_str() {
        let fmt_lower = format_name.to_lowercase();
        if fmt_lower.contains("mov") || fmt_lower.contains("mp4") {
            // QuickTime/MOV often contains camera metadata
            return (Some(LogFormat::Unknown), 0.4);
        }
    }

    (None, 0.0)
}

/// Check vendor-specific metadata in stream and container
fn check_vendor_metadata(ictx: &Input, stream: &ffmpeg_next::Stream) -> Option<LogFormat> {
    // Check stream metadata dictionary
    let stream_metadata = stream.metadata();

    // Check for ARRI metadata
    if has_arri_metadata(&stream_metadata) {
        return Some(LogFormat::ArriLogC);
    }

    // Check for Sony metadata
    if let Some(log_format) = check_sony_metadata(&stream_metadata) {
        return Some(log_format);
    }

    // Check for Canon metadata
    if let Some(log_format) = check_canon_metadata(&stream_metadata) {
        return Some(log_format);
    }

    // Check for Panasonic metadata
    if let Some(log_format) = check_panasonic_metadata(&stream_metadata) {
        return Some(log_format);
    }

    // Check for RED metadata
    if let Some(log_format) = check_red_metadata(&stream_metadata) {
        return Some(log_format);
    }

    // Check for Nikon metadata
    if has_nikon_metadata(&stream_metadata) {
        return Some(LogFormat::NLog);
    }

    // Check for Fuji metadata
    if has_fuji_metadata(&stream_metadata) {
        return Some(LogFormat::FLog);
    }

    // Check for Blackmagic Design metadata
    if has_bmd_metadata(&stream_metadata) {
        return Some(LogFormat::BmdFilm);
    }

    // Check container metadata
    let container_metadata = ictx.metadata();
    if has_arri_metadata(&container_metadata) {
        return Some(LogFormat::ArriLogC);
    }
    if let Some(log_format) = check_sony_metadata(&container_metadata) {
        return Some(log_format);
    }
    if let Some(log_format) = check_canon_metadata(&container_metadata) {
        return Some(log_format);
    }
    if let Some(log_format) = check_panasonic_metadata(&container_metadata) {
        return Some(log_format);
    }
    if let Some(log_format) = check_red_metadata(&container_metadata) {
        return Some(log_format);
    }
    if has_nikon_metadata(&container_metadata) {
        return Some(LogFormat::NLog);
    }
    if has_fuji_metadata(&container_metadata) {
        return Some(LogFormat::FLog);
    }
    if has_bmd_metadata(&container_metadata) {
        return Some(LogFormat::BmdFilm);
    }

    None
}

/// Check for ARRI metadata
fn has_arri_metadata(metadata: &DictionaryRef) -> bool {
    // ARRI uses specific tags like "arri", "logc", etc.
    for (key, _) in metadata.iter() {
        let key_lower = key.to_lowercase();
        if key_lower.contains("arri") || key_lower.contains("logc") {
            return true;
        }
    }
    false
}

/// Check for Sony metadata
fn check_sony_metadata(metadata: &DictionaryRef) -> Option<LogFormat> {
    for (key, value) in metadata.iter() {
        let key_lower = key.to_lowercase();
        let value_lower = value.to_lowercase();

        if key_lower.contains("sony") || key_lower.contains("slog") {
            if value_lower.contains("slog3") || value_lower.contains("s-log3") {
                return Some(LogFormat::SLog3);
            }
            if value_lower.contains("slog2") || value_lower.contains("s-log2") {
                return Some(LogFormat::SLog2);
            }
            if value_lower.contains("slog") || value_lower.contains("s-log") {
                return Some(LogFormat::SLog);
            }
        }
    }
    None
}

/// Check for Canon metadata
fn check_canon_metadata(metadata: &DictionaryRef) -> Option<LogFormat> {
    for (key, value) in metadata.iter() {
        let key_lower = key.to_lowercase();
        let value_lower = value.to_lowercase();

        if key_lower.contains("canon") || key_lower.contains("clog") {
            if value_lower.contains("clog3") || value_lower.contains("c-log3") {
                return Some(LogFormat::CLog3);
            }
            if value_lower.contains("clog2") || value_lower.contains("c-log2") {
                return Some(LogFormat::CLog2);
            }
            if value_lower.contains("clog") || value_lower.contains("c-log") {
                return Some(LogFormat::CLog);
            }
        }
    }
    None
}

/// Check for Panasonic metadata
fn check_panasonic_metadata(metadata: &DictionaryRef) -> Option<LogFormat> {
    for (key, value) in metadata.iter() {
        let key_lower = key.to_lowercase();
        let value_lower = value.to_lowercase();

        if key_lower.contains("panasonic") || key_lower.contains("vlog") || key_lower.contains("v-log") {
            if value_lower.contains("vlog") || value_lower.contains("v-log") {
                return Some(LogFormat::VLog);
            }
        }
    }
    None
}

/// Check for RED metadata
fn check_red_metadata(metadata: &DictionaryRef) -> Option<LogFormat> {
    for (key, value) in metadata.iter() {
        let key_lower = key.to_lowercase();
        let value_lower = value.to_lowercase();

        if key_lower.contains("red") || key_lower.contains("log3g10") || key_lower.contains("logfilm") {
            if value_lower.contains("log3g10") || value_lower.contains("log3g10") {
                return Some(LogFormat::RedLog3G10);
            }
            if value_lower.contains("logfilm") {
                return Some(LogFormat::RedLogFilm);
            }
        }
    }
    None
}

/// Check for Nikon metadata
fn has_nikon_metadata(metadata: &DictionaryRef) -> bool {
    for (key, value) in metadata.iter() {
        let key_lower = key.to_lowercase();
        let value_lower = value.to_lowercase();
        if key_lower.contains("nikon") || value_lower.contains("n-log") || value_lower.contains("nlog") {
            return true;
        }
    }
    false
}

/// Check for Fuji metadata
fn has_fuji_metadata(metadata: &DictionaryRef) -> bool {
    for (key, value) in metadata.iter() {
        let key_lower = key.to_lowercase();
        let value_lower = value.to_lowercase();
        if key_lower.contains("fuji") || key_lower.contains("fujifilm") || value_lower.contains("f-log") || value_lower.contains("flog") {
            return true;
        }
    }
    false
}

/// Check for Blackmagic Design metadata
fn has_bmd_metadata(metadata: &DictionaryRef) -> bool {
    for (key, value) in metadata.iter() {
        let key_lower = key.to_lowercase();
        let value_lower = value.to_lowercase();
        if key_lower.contains("blackmagic") || key_lower.contains("bmd") || value_lower.contains("bmd film") || value_lower.contains("bmdfilm") {
            return true;
        }
    }
    false
}