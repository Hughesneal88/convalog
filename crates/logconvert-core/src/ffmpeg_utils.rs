//! FFmpeg utility functions

use crate::error::{LogConvertError, Result};
use ffmpeg_next::{format::Pixel, Codec, Rational};
use std::path::Path;

/// Get FFmpeg codec by name
pub fn find_codec(name: &str) -> Result<Codec> {
    Codec::encoder(name)
        .ok_or_else(|| LogConvertError::Ffmpeg(format!("Codec not found: {}", name)))
}

/// Parse pixel format string
pub fn parse_pixel_format(fmt: &str) -> Result<Pixel> {
    Pixel::from_str(fmt)
        .map_err(|e| LogConvertError::Ffmpeg(format!("Invalid pixel format '{}': {}", fmt, e)))
}

/// Parse rational string (e.g., "30000/1001")
pub fn parse_rational(s: &str) -> Result<Rational> {
    let parts: Vec<&str> = s.split('/').collect();
    if parts.len() != 2 {
        return Err(LogConvertError::Ffmpeg(format!("Invalid rational: {}", s)));
    }
    let num = parts[0]
        .parse::<i32>()
        .map_err(|e| LogConvertError::Ffmpeg(format!("Invalid numerator: {}", e)))?;
    let den = parts[1]
        .parse::<i32>()
        .map_err(|e| LogConvertError::Ffmpeg(format!("Invalid denominator: {}", e)))?;
    Ok(Rational::new(num, den))
}

/// Get video stream info from file
pub fn get_video_stream_info(path: &Path) -> Result<VideoStreamInfo> {
    use ffmpeg_next::format::context::Input;

    let mut ictx = Input::open(path)
        .map_err(|e| LogConvertError::Ffmpeg(format!("Failed to open input: {}", e)))?;

    ictx.find_stream_info(None)
        .map_err(|e| LogConvertError::Ffmpeg(format!("Failed to find stream info: {}", e)))?;

    let stream = ictx
        .streams()
        .best(ffmpeg_next::media::Type::Video)
        .ok_or_else(|| LogConvertError::Ffmpeg("No video stream found".to_string()))?;

    let params = stream.parameters();

    Ok(VideoStreamInfo {
        width: params.width(),
        height: params.height(),
        codec: params.codec().name().to_string(),
        format: format!("{:?}", params.format()),
        frame_rate: stream.avg_frame_rate().to_string(),
        time_base: stream.time_base().to_string(),
        duration: stream
            .duration()
            .map(|d| d as f64 * stream.time_base().0 as f64 / stream.time_base().1 as f64),
        bit_rate: params.bit_rate(),
    })
}

/// Video stream information
#[derive(Debug, Clone)]
pub struct VideoStreamInfo {
    pub width: u32,
    pub height: u32,
    pub codec: String,
    pub format: String,
    pub frame_rate: String,
    pub time_base: String,
    pub duration: Option<f64>,
    pub bit_rate: u64,
}

/// Check if codec supports pixel format
pub fn codec_supports_pixel_format(codec: &str, pixel_fmt: Pixel) -> bool {
    // This is a simplified check - in reality you'd query FFmpeg
    match codec {
        "prores_ks" => matches!(
            pixel_fmt,
            Pixel::YUV422P10LE | Pixel::YUV422P | Pixel::YUV444P10LE | Pixel::YUV444P
        ),
        "libx264" | "libx265" => matches!(
            pixel_fmt,
            Pixel::YUV420P | Pixel::YUV420P10LE | Pixel::YUV422P | Pixel::YUV422P10LE
        ),
        "dnxhr" => matches!(pixel_fmt, Pixel::YUV422P | Pixel::YUV422P10LE),
        _ => true, // Assume supported for unknown codecs
    }
}

/// Get optimal pixel format for codec and bit depth
pub fn optimal_pixel_format(codec: &str, bit_depth: u8) -> Pixel {
    match codec {
        "prores_ks" => {
            if bit_depth >= 10 {
                Pixel::YUV422P10LE
            } else {
                Pixel::YUV422P
            }
        }
        "libx264" | "libx265" => {
            if bit_depth >= 10 {
                Pixel::YUV420P10LE
            } else {
                Pixel::YUV420P
            }
        }
        "dnxhr" => {
            if bit_depth >= 10 {
                Pixel::YUV422P10LE
            } else {
                Pixel::YUV422P
            }
        }
        _ => Pixel::YUV420P,
    }
}

/// Set encoder options for ProRes
pub fn set_prores_options(
    priv_data: &mut ffmpeg_next::Dictionary,
    profile: &str,
    bit_depth: u8,
) -> Result<()> {
    // Set profile (0=proxy, 1=lt, 2=standard, 3=hq, 4=4444, 5=4444xq)
    let profile_num = match profile {
        "proxy" => "0",
        "lt" => "1",
        "standard" => "2",
        "3" | "hq" => "3",
        "4444" => "4",
        "4444xq" => "5",
        _ => "3",
    };
    priv_data.set("profile", profile_num)?;

    // Set quantizer matrix
    priv_data.set("quant_mat", "3")?; // Standard matrix

    // Vendor identifier
    priv_data.set("vendor", "apl0")?; // Apple

    Ok(())
}

/// Set encoder options for H.264/H.265
pub fn set_h264_options(
    priv_data: &mut ffmpeg_next::Dictionary,
    preset: &str,
    crf: u32,
) -> Result<()> {
    priv_data.set("preset", preset)?;
    priv_data.set("crf", crf.to_string())?;
    Ok(())
}

/// Set encoder options for DNxHR
pub fn set_dnxhr_options(priv_data: &mut ffmpeg_next::Dictionary, profile: &str) -> Result<()> {
    let profile_num = match profile {
        "lb" => "1",
        "sq" => "2",
        "hq" => "3",
        "hqx" => "4",
        _ => "3",
    };
    priv_data.set("profile", profile_num)?;
    Ok(())
}

/// Calculate optimal bitrate for resolution, frame rate, and codec profile
pub fn calculate_bitrate(
    width: u32,
    height: u32,
    fps: Rational,
    bit_depth: u8,
    codec: &str,
    profile: Option<&str>,
) -> u64 {
    let pixels = (width * height) as f64;
    let fps_val = fps.0 as f64 / fps.1 as f64;
    let bit_depth_factor = (bit_depth as f64) / 8.0;

    // Rough bitrate estimates (Mbps) for different codecs
    let base_mbps = match codec {
        "prores_ks" => {
            // ProRes bitrates from Apple spec - use provided profile or guess from resolution
            let profile_name =
                profile.unwrap_or_else(|| profile_name_from_resolution(width, height));
            match profile_name {
                "proxy" => 45.0,
                "lt" => 102.0,
                "standard" => 147.0,
                "hq" => 220.0,
                "4444" => 330.0,
                "4444xq" => 500.0,
                _ => 220.0,
            }
        }
        "libx264" | "libx265" => {
            // H.264/HEVC: ~0.1-0.2 bpp * pixels * fps
            0.15 * pixels * fps_val / 1_000_000.0
        }
        "dnxhr" => {
            let profile_name =
                profile.unwrap_or_else(|| profile_name_from_resolution(width, height));
            match profile_name {
                "lb" => 36.0,
                "sq" => 145.0,
                "hq" => 220.0,
                "hqx" => 220.0,
                _ => 220.0,
            }
        }
        _ => 100.0,
    };

    (base_mbps * 1_000_000.0 * bit_depth_factor) as u64
}

fn profile_name_from_resolution(width: u32, height: u32) -> &'static str {
    match (width, height) {
        (1920, 1080) => "hq",
        (3840, 2160) => "4444",
        _ => "hq",
    }
}
