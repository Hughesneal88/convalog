//! FFmpeg pipeline for video decode/process/encode

use crate::{ColorConfig, CurveParams, LogFormat};
use crate::error::{LogConvertError, Result};
use crate::grade::{apply_grade, GradeParams};
use crate::lut::{apply_lut, Lut3D};
use crate::metadata::VideoMetadata;
use crate::probe::probe;
use ffmpeg_next::codec::Context;
use ffmpeg_next::format::context::{Input, Output};
use ffmpeg_next::frame::Video as VideoFrame;
use ffmpeg_next::media::Type;
use ffmpeg_next::software::scaling::{Context as SwsContext, Flags};
use ffmpeg_next::util::frame::Video as VideoFrameMut;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Helper to get all three planes of a video frame at once.
/// This avoids multiple mutable borrow errors since planes are non-overlapping.
fn get_planes_mut(frame: &mut VideoFrame) -> (&mut [u8], &mut [u8], &mut [u8]) {
    // Planes are non-overlapping, so we can safely get multiple mutable references
    // using raw pointers. This is safe because each plane is a separate memory region.
    unsafe {
        let y = frame.data_mut(0).as_mut_ptr();
        let u = frame.data_mut(1).as_mut_ptr();
        let v = frame.data_mut(2).as_mut_ptr();

        let y_len = frame.data(0).len();
        let u_len = frame.data(1).len();
        let v_len = frame.data(2).len();

        (
            std::slice::from_raw_parts_mut(y, y_len),
            std::slice::from_raw_parts_mut(u, u_len),
            std::slice::from_raw_parts_mut(v, v_len),
        )
    }
}

/// Video input source
#[derive(Debug, Clone)]
pub enum VideoInput {
    /// Input from file
    File(PathBuf),
    /// Input from raw frames (for testing)
    Frames(Vec<VideoFrame>),
}

/// Video codec options
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Codec {
    /// Apple ProRes 422
    ProRes422,
    /// Apple ProRes 422 HQ
    ProRes422HQ,
    /// Apple ProRes 422 LT
    ProRes422LT,
    /// Apple ProRes 4444
    ProRes4444,
    /// Apple ProRes 4444 XQ
    ProRes4444XQ,
    /// H.264
    H264,
    /// H.265/HEVC
    Hevc,
    /// DNxHR HQX
    DnxhrHqx,
    /// DNxHR HQ
    DnxhrHq,
    /// Uncompressed
    RawVideo,
}

impl Codec {
    /// Get FFmpeg codec name
    pub fn ffmpeg_name(&self) -> &'static str {
        match self {
            Codec::ProRes422 => "prores_ks",
            Codec::ProRes422HQ => "prores_ks",
            Codec::ProRes422LT => "prores_ks",
            Codec::ProRes4444 => "prores_ks",
            Codec::ProRes4444XQ => "prores_ks",
            Codec::H264 => "libx264",
            Codec::Hevc => "libx265",
            Codec::DnxhrHqx => "dnxhr",
            Codec::DnxhrHq => "dnxhr",
            Codec::RawVideo => "rawvideo",
        }
    }

    /// Get default profile for codec
    pub fn default_profile(&self) -> &'static str {
        match self {
            Codec::ProRes422 => "3",       // ProRes 422
            Codec::ProRes422HQ => "4",     // ProRes 422 HQ
            Codec::ProRes422LT => "2",     // ProRes 422 LT
            Codec::ProRes4444 => "4444",   // ProRes 4444
            Codec::ProRes4444XQ => "4444", // ProRes 4444 XQ
            Codec::H264 => "high",
            Codec::Hevc => "main",
            Codec::DnxhrHqx => "hqx",
            Codec::DnxhrHq => "hq",
            Codec::RawVideo => "",
        }
    }

    /// Get default pixel format for codec
    pub fn default_pixel_format(&self, bit_depth: u8) -> &'static str {
        match self {
            Codec::ProRes422 | Codec::ProRes422HQ | Codec::ProRes422LT => {
                if bit_depth >= 10 {
                    "yuv422p10le"
                } else {
                    "yuv422p"
                }
            }
            Codec::ProRes4444 | Codec::ProRes4444XQ => {
                if bit_depth >= 10 {
                    "yuv444p10le"
                } else {
                    "yuv444p"
                }
            }
            Codec::H264 | Codec::Hevc => {
                if bit_depth >= 10 {
                    "yuv420p10le"
                } else {
                    "yuv420p"
                }
            }
            Codec::DnxhrHqx | Codec::DnxhrHq => {
                if bit_depth >= 10 {
                    "yuv422p10le"
                } else {
                    "yuv422p"
                }
            }
            Codec::RawVideo => {
                if bit_depth >= 10 {
                    "gbrp10le"
                } else {
                    "gbrp"
                }
            }
        }
    }
}

/// Video container format
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Container {
    /// QuickTime/MOV
    Mov,
    /// MP4
    Mp4,
    /// MXF
    Mxf,
    /// Matroska
    Mkv,
}

impl Container {
    /// Get FFmpeg format name
    pub fn ffmpeg_name(&self) -> &'static str {
        match self {
            Container::Mov => "mov",
            Container::Mp4 => "mp4",
            Container::Mxf => "mxf",
            Container::Mkv => "matroska",
        }
    }

    /// Get default file extension
    pub fn extension(&self) -> &'static str {
        match self {
            Container::Mov => "mov",
            Container::Mp4 => "mp4",
            Container::Mxf => "mxf",
            Container::Mkv => "mkv",
        }
    }
}

/// Color tags for output video
#[derive(Debug, Clone, Default)]
pub struct ColorTags {
    /// Color primaries
    pub primaries: Option<u32>,
    /// Transfer characteristic
    pub transfer: Option<u32>,
    /// Matrix coefficients
    pub matrix: Option<u32>,
}

/// Output configuration
#[derive(Debug, Clone)]
pub struct OutputConfig {
    /// Video codec
    pub codec: Codec,
    /// Codec profile
    pub profile: String,
    /// Bit depth (8, 10, 12, 16)
    pub bit_depth: u8,
    /// Color tags
    pub color_tags: ColorTags,
    /// Container format
    pub container: Container,
    /// Output path (directory or full path)
    pub output_path: PathBuf,
    /// Whether to preserve metadata from input
    pub preserve_metadata: bool,
    /// Overwrite existing files
    pub overwrite: bool,
}

impl Default for OutputConfig {
    fn default() -> Self {
        Self {
            codec: Codec::ProRes422,
            profile: Codec::ProRes422.default_profile().to_string(),
            bit_depth: 10,
            color_tags: ColorTags::default(),
            container: Container::Mov,
            output_path: PathBuf::from("output"),
            preserve_metadata: false,
            overwrite: false,
        }
    }
}

impl OutputConfig {
    /// Set codec
    pub fn with_codec(mut self, codec: Codec) -> Self {
        self.codec = codec;
        self.profile = codec.default_profile().to_string();
        self
    }

    /// Set bit depth
    pub fn with_bit_depth(mut self, bit_depth: u8) -> Self {
        self.bit_depth = bit_depth;
        self
    }

    /// Set container
    pub fn with_container(mut self, container: Container) -> Self {
        self.container = container;
        self
    }

    /// Set output path
    pub fn with_output_path(mut self, path: PathBuf) -> Self {
        self.output_path = path;
        self
    }

    /// Set metadata preservation
    pub fn with_preserve_metadata(mut self, preserve: bool) -> Self {
        self.preserve_metadata = preserve;
        self
    }

    /// Set overwrite flag
    pub fn with_overwrite(mut self, overwrite: bool) -> Self {
        self.overwrite = overwrite;
        self
    }
}

/// Video frame data in planar f32 format
#[derive(Debug, Clone)]
pub struct VideoFrameData {
    /// Width
    pub width: u32,
    /// Height
    pub height: u32,
    /// Planar data (R, G, B or Y, U, V planes)
    pub planes: [Vec<f32>; 3],
    /// Stride (bytes per row) for each plane
    pub strides: [usize; 3],
    /// Timestamp
    pub timestamp: Duration,
    /// Frame number
    pub frame_number: u64,
}

/// Conversion pipeline configuration
#[derive(Debug, Clone)]
pub struct ConversionPipeline {
    /// Input video source
    pub input: VideoInput,
    /// Target log format for output
    pub target_log: LogFormat,
    /// Input log format override (for manual override/detection)
    pub input_log: Option<LogFormat>,
    /// Color configuration for conversion
    pub color_config: ColorConfig,
    /// LUTs to apply in sequence
    pub luts: Vec<Lut3D>,
    /// Grading parameters
    pub grade: crate::grade::GradeParams,
    /// Output configuration
    pub output: OutputConfig,
}

/// Conversion result
#[derive(Debug, Clone)]
pub struct ConversionResult {
    /// Output file path
    pub path: PathBuf,
    /// Number of frames processed
    pub frames_processed: u64,
    /// Processing time
    pub processing_time: Duration,
    /// Output metadata
    pub metadata: Option<VideoMetadata>,
}

/// Main conversion function
pub fn convert(pipeline: ConversionPipeline) -> Result<ConversionResult> {
    let start_time = std::time::Instant::now();

    // Probe input to get metadata
    let input_path = match &pipeline.input {
        VideoInput::File(path) => path,
        VideoInput::Frames(_) => {
            return Err(LogConvertError::Pipeline(
                "Frame input not supported yet".to_string(),
            ))
        }
    };

    let input_metadata = probe(input_path)?;

    // Open input
    let mut ictx = Input::open(input_path)
        .map_err(|e| LogConvertError::Pipeline(format!("Failed to open input: {}", e)))?;

    ictx.find_stream_info(None)
        .map_err(|e| LogConvertError::Pipeline(format!("Failed to find stream info: {}", e)))?;

    // Find video stream
    let video_stream_idx = ictx
        .streams()
        .best(Type::Video)
        .ok_or_else(|| LogConvertError::Pipeline("No video stream found".to_string()))?
        .index();

    // Create decoder
    let decoder = create_decoder(&ictx, video_stream_idx)?;

    // Create output path
    let output_path = generate_output_path(&pipeline, input_path)?;

    // Create output context
    let mut octx = Output::new(&output_path)
        .map_err(|e| LogConvertError::Pipeline(format!("Failed to create output: {}", e)))?;

    // Create encoder
    let encoder = create_encoder(&mut octx, &pipeline, &input_metadata)?;

    // Initialize scaler for format conversion
    let mut scaler = create_scaler(&decoder, &encoder)?;

    // Process frames
    let mut frames_processed = 0u64;
    let mut decode_buffer = Vec::new();

    for (stream, packet) in ictx.packets() {
        if stream.index() != video_stream_idx {
            continue;
        }

        decoder
            .send_packet(&packet)
            .map_err(|e| LogConvertError::Pipeline(format!("Failed to send packet: {}", e)))?;

        let mut frame = VideoFrame::empty();
        while decoder.receive_frame(&mut frame).is_ok() {
            // Convert frame to planar f32
            let frame_data = convert_frame_to_f32(&frame, &mut scaler)?;

            // Apply color transforms
            let processed_data = process_frame(frame_data, &pipeline)?;

            // Convert back to FFmpeg frame
            let output_frame = convert_f32_to_frame(processed_data, &encoder)?;

            // Encode
            encoder
                .send_frame(&output_frame)
                .map_err(|e| LogConvertError::Pipeline(format!("Failed to send frame: {}", e)))?;

            let mut encoded_packet = ffmpeg_next::Packet::empty();
            while encoder.receive_packet(&mut encoded_packet).is_ok() {
                encoded_packet.write(&mut octx).map_err(|e| {
                    LogConvertError::Pipeline(format!("Failed to write packet: {}", e))
                })?;
            }

            frames_processed += 1;
        }
    }

    // Flush encoder
    encoder
        .send_frame(None)
        .map_err(|e| LogConvertError::Pipeline(format!("Failed to flush encoder: {}", e)))?;

    let mut encoded_packet = ffmpeg_next::Packet::empty();
    while encoder.receive_packet(&mut encoded_packet).is_ok() {
        encoded_packet.write(&mut octx).map_err(|e| {
            LogConvertError::Pipeline(format!("Failed to write flush packet: {}", e))
        })?;
    }

    // Write trailer
    // Preserve metadata if requested
    if pipeline.output.preserve_metadata {
        preserve_metadata(&ictx, &mut octx)?;
    }

    octx.write_trailer()
        .map_err(|e| LogConvertError::Pipeline(format!("Failed to write trailer: {}", e)))?;

    let processing_time = start_time.elapsed();

    Ok(ConversionResult {
        path: output_path,
        frames_processed,
        processing_time,
        metadata: if pipeline.output.preserve_metadata {
            Some(input_metadata)
        } else {
            None
        },
    })
}

/// Create decoder for input stream
fn create_decoder(ictx: &Input, stream_idx: usize) -> Result<Context> {
    let stream = ictx
        .stream(stream_idx)
        .ok_or_else(|| LogConvertError::Pipeline("Stream not found".to_string()))?;

    let codec_params = stream.parameters();
    let decoder = Context::new()
        .map_err(|e| LogConvertError::Pipeline(format!("Failed to create decoder: {}", e)))?;

    decoder
        .set_parameters(&codec_params)
        .map_err(|e| LogConvertError::Pipeline(format!("Failed to set decoder params: {}", e)))?;

    decoder
        .open()
        .map_err(|e| LogConvertError::Pipeline(format!("Failed to open decoder: {}", e)))?;

    Ok(decoder)
}

/// Create encoder for output stream
fn create_encoder(
    octx: &mut Output,
    pipeline: &ConversionPipeline,
    input_metadata: &VideoMetadata,
) -> Result<Context> {
    let codec = pipeline.output.codec;
    let bit_depth = pipeline.output.bit_depth;

    let mut encoder = Context::new_with_codec(codec.ffmpeg_name())
        .map_err(|e| LogConvertError::Pipeline(format!("Failed to create encoder: {}", e)))?;

    // Set encoder parameters
    encoder.set_width(input_metadata.width);
    encoder.set_height(input_metadata.height);
    encoder.set_format(
        ffmpeg_next::format::Pixel::from_str(codec.default_pixel_format(bit_depth))
            .map_err(|e| LogConvertError::Pipeline(format!("Invalid pixel format: {}", e)))?,
    );

    // Use input frame rate instead of hardcoded 30fps
    let time_base = parse_input_frame_rate(input_metadata)?;
    encoder.set_time_base(time_base);

    // Calculate bitrate based on resolution, fps, bit depth, and codec
    let bitrate = calculate_bitrate(
        input_metadata.width,
        input_metadata.height,
        parse_input_frame_rate(input_metadata)?,
        bit_depth,
        codec.ffmpeg_name(),
        Some(pipeline.output.profile.as_str()),
    );
    encoder.set_bit_rate(bitrate);

    // Apply color tags to encoder
    apply_color_tags_to_encoder(
        &mut encoder,
        &pipeline.output.color_tags,
        &pipeline.target_log,
    )?;

    // Set codec-specific options
    if let Some(priv_data) = encoder.priv_data() {
        // Profile
        priv_data
            .set("profile", pipeline.output.profile.as_str())
            .map_err(|e| LogConvertError::Pipeline(format!("Failed to set profile: {}", e)))?;
    }

    encoder
        .open()
        .map_err(|e| LogConvertError::Pipeline(format!("Failed to open encoder: {}", e)))?;

    // Add stream to output
    octx.add_stream(encoder.clone())
        .map_err(|e| LogConvertError::Pipeline(format!("Failed to add stream: {}", e)))?;

    Ok(encoder)
}

/// Parse input frame rate from metadata
fn parse_input_frame_rate(input_metadata: &VideoMetadata) -> Result<(i32, i32)> {
    // Use the frame_rate from VideoMetadata (Rational type)
    // Rational has numerator and denominator
    let fps = input_metadata.frame_rate;
    Ok((fps.0, fps.1))
}

/// Apply color tags to encoder
fn apply_color_tags_to_encoder(
    encoder: &mut Context,
    color_tags: &ColorTags,
    target_log: &crate::color::LogFormat,
) -> Result<()> {
    // Set color primaries
    if let Some(primaries) = color_tags.primaries {
        encoder
            .set_color_primaries(ffmpeg_next::ColorPrimaries::from(primaries))
            .map_err(|e| {
                LogConvertError::Pipeline(format!("Failed to set color primaries: {}", e))
            })?;
    } else {
        // Set default based on target log format
        let default_primaries = match target_log {
            crate::color::LogFormat::LogC3 | crate::color::LogFormat::LogC4 => {
                ffmpeg_next::ColorPrimaries::BT2020
            }
            crate::color::LogFormat::SLog3 | crate::color::LogFormat::SLog2 => {
                ffmpeg_next::ColorPrimaries::BT2020
            }
            crate::color::LogFormat::VLog | crate::color::LogFormat::VLogL => {
                ffmpeg_next::ColorPrimaries::BT2020
            }
            crate::color::LogFormat::CLog3 | crate::color::LogFormat::CLog2 => {
                ffmpeg_next::ColorPrimaries::BT2020
            }
            crate::color::LogFormat::Rec709 => ffmpeg_next::ColorPrimaries::BT709,
            _ => ffmpeg_next::ColorPrimaries::BT709,
        };
        encoder
            .set_color_primaries(default_primaries)
            .map_err(|e| {
                LogConvertError::Pipeline(format!("Failed to set color primaries: {}", e))
            })?;
    }

    // Set transfer characteristic
    if let Some(transfer) = color_tags.transfer {
        encoder
            .set_color_transfer_characteristic(ffmpeg_next::ColorTransferCharacteristic::from(
                transfer,
            ))
            .map_err(|e| {
                LogConvertError::Pipeline(format!("Failed to set transfer characteristic: {}", e))
            })?;
    } else {
        // Set default based on target log format
        let default_transfer = match target_log {
            crate::color::LogFormat::LogC3 => ffmpeg_next::ColorTransferCharacteristic::Log316,
            crate::color::LogFormat::LogC4 => ffmpeg_next::ColorTransferCharacteristic::Log316,
            crate::color::LogFormat::SLog3 => ffmpeg_next::ColorTransferCharacteristic::SMPTE2084, // S-Log3 uses PQ-like
            crate::color::LogFormat::SLog2 => ffmpeg_next::ColorTransferCharacteristic::Log316,
            crate::color::LogFormat::VLog => ffmpeg_next::ColorTransferCharacteristic::SMPTE2084,
            crate::color::LogFormat::VLogL => ffmpeg_next::ColorTransferCharacteristic::SMPTE2084,
            crate::color::LogFormat::CLog3 => ffmpeg_next::ColorTransferCharacteristic::SMPTE2084,
            crate::color::LogFormat::CLog2 => ffmpeg_next::ColorTransferCharacteristic::SMPTE2084,
            crate::color::LogFormat::Rec709 => ffmpeg_next::ColorTransferCharacteristic::BT709,
            crate::color::LogFormat::Linear => ffmpeg_next::ColorTransferCharacteristic::Linear,
            _ => ffmpeg_next::ColorTransferCharacteristic::BT709,
        };
        encoder
            .set_color_transfer_characteristic(default_transfer)
            .map_err(|e| {
                LogConvertError::Pipeline(format!("Failed to set transfer characteristic: {}", e))
            })?;
    }

    // Set matrix coefficients
    if let Some(matrix) = color_tags.matrix {
        encoder
            .set_color_space(ffmpeg_next::ColorSpace::from(matrix))
            .map_err(|e| {
                LogConvertError::Pipeline(format!("Failed to set matrix coefficients: {}", e))
            })?;
    } else {
        // Set default based on target log format
        let default_matrix = match target_log {
            crate::color::LogFormat::LogC3 | crate::color::LogFormat::LogC4 => {
                ffmpeg_next::ColorSpace::BT2020NC
            }
            crate::color::LogFormat::SLog3 | crate::color::LogFormat::SLog2 => {
                ffmpeg_next::ColorSpace::BT2020NC
            }
            crate::color::LogFormat::VLog | crate::color::LogFormat::VLogL => {
                ffmpeg_next::ColorSpace::BT2020NC
            }
            crate::color::LogFormat::CLog3 | crate::color::LogFormat::CLog2 => {
                ffmpeg_next::ColorSpace::BT2020NC
            }
            crate::color::LogFormat::Rec709 => ffmpeg_next::ColorSpace::BT709,
            _ => ffmpeg_next::ColorSpace::BT709,
        };
        encoder.set_color_space(default_matrix).map_err(|e| {
            LogConvertError::Pipeline(format!("Failed to set matrix coefficients: {}", e))
        })?;
    }

    Ok(())
}

/// Create scaler for format conversion
fn create_scaler(decoder: &Context, encoder: &Context) -> Result<SwsContext> {
    let sws = SwsContext::get(
        decoder.format(),
        decoder.width(),
        decoder.height(),
        encoder.format(),
        encoder.width(),
        encoder.height(),
        Flags::BILINEAR,
    )
    .map_err(|e| LogConvertError::Pipeline(format!("Failed to create scaler: {}", e)))?;

    Ok(sws)
}

/// Convert FFmpeg frame to planar f32
fn convert_frame_to_f32(frame: &VideoFrame, scaler: &mut SwsContext) -> Result<VideoFrameData> {
    // Scale frame to target format
    let mut scaled_frame = VideoFrameMut::empty();
    scaler
        .run(frame, &mut scaled_frame)
        .map_err(|e| LogConvertError::Pipeline(format!("Failed to scale frame: {}", e)))?;

    // Extract planar data
    let width = scaled_frame.width() as u32;
    let height = scaled_frame.height() as u32;
    let format = scaled_frame.format();
    let planes_data = scaled_frame.data();

    let mut planes = [Vec::new(), Vec::new(), Vec::new()];
    let mut strides = [0, 0, 0];

    // Dispatch based on actual pixel format
    for (i, plane_data) in planes_data.iter().enumerate().take(3) {
        let stride = scaled_frame.stride(i);
        strides[i] = stride as usize;

        // Convert based on actual pixel format
        let data = match format {
            // 8-bit planar formats
            ffmpeg_next::format::Pixel::YUV420P
            | ffmpeg_next::format::Pixel::YUV422P
            | ffmpeg_next::format::Pixel::YUV444P
            | ffmpeg_next::format::Pixel::GBRP => {
                plane_data.iter().map(|&b| b as f32 / 255.0).collect()
            }
            // 10-bit packed (16-bit per component, little-endian)
            ffmpeg_next::format::Pixel::YUV420P10LE
            | ffmpeg_next::format::Pixel::YUV422P10LE
            | ffmpeg_next::format::Pixel::YUV444P10LE
            | ffmpeg_next::format::Pixel::GBRP10LE => {
                plane_data
                    .chunks_exact(2)
                    .map(|chunk| {
                        let val = u16::from_le_bytes([chunk[0], chunk[1]]) as f32;
                        val / 1023.0 // Normalize 10-bit to [0, 1]
                    })
                    .collect()
            }
            // 10-bit packed big-endian
            ffmpeg_next::format::Pixel::YUV420P10BE
            | ffmpeg_next::format::Pixel::YUV422P10BE
            | ffmpeg_next::format::Pixel::YUV444P10BE
            | ffmpeg_next::format::Pixel::GBRP10BE => plane_data
                .chunks_exact(2)
                .map(|chunk| {
                    let val = u16::from_be_bytes([chunk[0], chunk[1]]) as f32;
                    val / 1023.0
                })
                .collect(),
            // 12-bit packed
            ffmpeg_next::format::Pixel::YUV420P12LE
            | ffmpeg_next::format::Pixel::YUV422P12LE
            | ffmpeg_next::format::Pixel::YUV444P12LE
            | ffmpeg_next::format::Pixel::GBRP12LE => {
                plane_data
                    .chunks_exact(2)
                    .map(|chunk| {
                        let val = u16::from_le_bytes([chunk[0], chunk[1]]) as f32;
                        val / 4095.0 // Normalize 12-bit to [0, 1]
                    })
                    .collect()
            }
            // 16-bit packed
            ffmpeg_next::format::Pixel::YUV420P16LE
            | ffmpeg_next::format::Pixel::YUV422P16LE
            | ffmpeg_next::format::Pixel::YUV444P16LE
            | ffmpeg_next::format::Pixel::GBRP16LE => {
                plane_data
                    .chunks_exact(2)
                    .map(|chunk| {
                        let val = u16::from_le_bytes([chunk[0], chunk[1]]) as f32;
                        val / 65535.0 // Normalize 16-bit to [0, 1]
                    })
                    .collect()
            }
            // 9/10-bit in 16-bit container (some formats)
            _ => {
                // Fallback: assume 8-bit
                plane_data.iter().map(|&b| b as f32 / 255.0).collect()
            }
        };

        planes[i] = data;
    }

    // Get timestamp and frame number from original frame
    let timestamp = Duration::from_nanos(frame.timestamp() as u64);
    let frame_number = frame.number();

    Ok(VideoFrameData {
        width,
        height,
        planes,
        strides,
        timestamp,
        frame_number,
    })
}

/// Process frame with color transforms
fn process_frame(
    mut frame: VideoFrameData,
    pipeline: &ConversionPipeline,
) -> Result<VideoFrameData> {
    // Get input log format from probe (we need to pass this in or detect it)
    // For now, we'll use the target_log as a hint for input log format
    // In a full implementation, this would come from probe() metadata

    // 1. Input log to linear (using detected log format or default)
    // Convert from input log format to linear
    if let Some(input_log) = detect_input_log_format(&frame, &pipeline) {
        frame = log_to_linear(frame, input_log)?;
    } else {
        // Default: assume linear input (no conversion)
    }

    // 2. Apply LUTs in sequence
    for lut in &pipeline.luts {
        frame = apply_lut(&frame, lut)?;
    }

    // 3. Apply grade
    // Convert planar to interleaved for processing
    let mut interleaved = Vec::with_capacity((frame.width * frame.height * 3) as usize);
    for y in 0..frame.height as usize {
        for x in 0..frame.width as usize {
            let idx = y * frame.width as usize + x;
            interleaved.push(frame.planes[0][idx]);
            interleaved.push(frame.planes[1][idx]);
            interleaved.push(frame.planes[2][idx]);
        }
    }

    // Apply grade to each pixel
    for chunk in interleaved.chunks_exact_mut(3) {
        let pixel = [chunk[0], chunk[1], chunk[2]];
        let processed = crate::grade::apply_grade(&pixel, &pipeline.grade);
        chunk[0] = processed[0];
        chunk[1] = processed[1];
        chunk[2] = processed[2];
    }

    // Convert back to planar
    for y in 0..frame.height as usize {
        for x in 0..frame.width as usize {
            let idx = y * frame.width as usize + x;
            let inter_idx = idx * 3;
            frame.planes[0][idx] = interleaved[inter_idx];
            frame.planes[1][idx] = interleaved[inter_idx + 1];
            frame.planes[2][idx] = interleaved[inter_idx + 2];
        }
    }

    // 4. Linear to target log (using target_log from pipeline)
    frame = linear_to_log(frame, pipeline.target_log)?;

    Ok(frame)
}

/// Detect input log format from frame metadata or pipeline config
fn detect_input_log_format(
    _frame: &VideoFrameData,
    pipeline: &ConversionPipeline,
) -> Option<crate::color::LogFormat> {
    // First check if input_log is explicitly provided in the pipeline config
    if let Some(input_log) = pipeline.input_log {
        return Some(input_log);
    }

    // In a full implementation, this would use probe metadata from the input file
    // For now, we'll use the target_log as a hint, or default based on common patterns
    // A full implementation would pass the VideoMetadata from probe() to the pipeline
    None // Return None to indicate we don't have input log format info yet
}

/// Convert from log format to linear
fn log_to_linear(
    mut frame: VideoFrameData,
    input_log: crate::color::LogFormat,
) -> Result<VideoFrameData> {
    let width = frame.width as usize;
    let height = frame.height as usize;

    for y in 0..height {
        for x in 0..width {
            let idx = y * width + x;
            let pixel = [
                frame.planes[0][idx],
                frame.planes[1][idx],
                frame.planes[2][idx],
            ];
            // Apply inverse log curve (log to linear)
            let linear_pixel = [
                input_log.from_linear_curve(pixel[0]),
                input_log.from_linear_curve(pixel[1]),
                input_log.from_linear_curve(pixel[2]),
            ];
            frame.planes[0][idx] = linear_pixel[0];
            frame.planes[1][idx] = linear_pixel[1];
            frame.planes[2][idx] = linear_pixel[2];
        }
    }
    Ok(frame)
}

/// Convert from linear to target log format
fn linear_to_log(
    mut frame: VideoFrameData,
    target_log: crate::color::LogFormat,
) -> Result<VideoFrameData> {
    let width = frame.width as usize;
    let height = frame.height as usize;

    for y in 0..height {
        for x in 0..width {
            let idx = y * width + x;
            let pixel = [
                frame.planes[0][idx],
                frame.planes[1][idx],
                frame.planes[2][idx],
            ];
            // Apply log curve (linear to log)
            let log_pixel = [
                target_log.to_linear_curve(pixel[0]),
                target_log.to_linear_curve(pixel[1]),
                target_log.to_linear_curve(pixel[2]),
            ];
            frame.planes[0][idx] = log_pixel[0];
            frame.planes[1][idx] = log_pixel[1];
            frame.planes[2][idx] = log_pixel[2];
        }
    }
    Ok(frame)
}

/// Apply LUT to frame data
fn apply_lut(frame: &VideoFrameData, lut: &crate::lut::Lut3D) -> Result<VideoFrameData> {
    let mut result = frame.clone();
    let width = frame.width as usize;
    let height = frame.height as usize;

    for y in 0..height {
        for x in 0..width {
            let idx = y * width + x;
            let pixel = [
                frame.planes[0][idx],
                frame.planes[1][idx],
                frame.planes[2][idx],
            ];
            let processed = lut.interpolate(pixel);
            result.planes[0][idx] = processed[0];
            result.planes[1][idx] = processed[1];
            result.planes[2][idx] = processed[2];
        }
    }
    Ok(result)
}

/// Convert f32 planar to FFmpeg frame
fn convert_f32_to_frame(frame: VideoFrameData, encoder: &Context) -> Result<VideoFrame> {
    use ffmpeg_next::format::Pixel;
    use ffmpeg_next::frame::Video as VideoFrameMut;

    // Get target pixel format from encoder
    let target_format = encoder.format();
    let width = frame.width;
    let height = frame.height;

    // Allocate output frame
    let mut out_frame = VideoFrameMut::new(target_format, width, height).map_err(|e| {
        LogConvertError::Pipeline(format!("Failed to allocate output frame: {}", e))
    })?;

    // Convert based on target pixel format
    match target_format {
        Pixel::YUV422P10LE | Pixel::YUV422P => {
            convert_rgb_to_yuv422(&frame, &mut out_frame, bit_depth_from_format(target_format))?;
        }
        Pixel::YUV444P10LE | Pixel::YUV444P => {
            convert_rgb_to_yuv444(&frame, &mut out_frame, bit_depth_from_format(target_format))?;
        }
        Pixel::YUV420P10LE | Pixel::YUV420P => {
            convert_rgb_to_yuv420(&frame, &mut out_frame, bit_depth_from_format(target_format))?;
        }
        Pixel::GBRP10LE | Pixel::GBRP => {
            // RGB planar - direct copy with normalization
            copy_rgb_planar(&frame, &mut out_frame, bit_depth_from_format(target_format))?;
        }
        _ => {
            return Err(LogConvertError::Pipeline(format!(
                "Unsupported output pixel format: {:?}",
                target_format
            )));
        }
    }

    Ok(out_frame)
}

/// Get bit depth from pixel format
fn bit_depth_from_format(fmt: ffmpeg_next::format::Pixel) -> u8 {
    match fmt {
        ffmpeg_next::format::Pixel::YUV422P10LE
        | ffmpeg_next::format::Pixel::YUV444P10LE
        | ffmpeg_next::format::Pixel::YUV420P10LE
        | ffmpeg_next::format::Pixel::GBRP10LE
        | ffmpeg_next::format::Pixel::YUV422P12LE
        | ffmpeg_next::format::Pixel::YUV444P12LE
        | ffmpeg_next::format::Pixel::YUV420P12LE
        | ffmpeg_next::format::Pixel::GBRP12LE => 10,
        ffmpeg_next::format::Pixel::YUV422P14LE
        | ffmpeg_next::format::Pixel::YUV444P14LE
        | ffmpeg_next::format::Pixel::YUV420P14LE
        | ffmpeg_next::format::Pixel::GBRP14LE => 12,
        ffmpeg_next::format::Pixel::YUV422P16LE
        | ffmpeg_next::format::Pixel::YUV444P16LE
        | ffmpeg_next::format::Pixel::YUV420P16LE
        | ffmpeg_next::format::Pixel::GBRP16LE => 16,
        _ => 8,
    }
}

/// Convert RGB planar f32 to YUV422P (10-bit or 8-bit)
fn convert_rgb_to_yuv422(
    frame: &VideoFrameData,
    out_frame: &mut ffmpeg_next::frame::Video,
    bit_depth: u8,
) -> Result<()> {
    let width = frame.width as usize;
    let height = frame.height as usize;
    let max_val = if bit_depth >= 10 { 1023.0 } else { 255.0 };

    // YUV422: Y plane is full resolution, U/V are half horizontal resolution
    let y_stride = out_frame.stride(0) as usize;
    let uv_stride = out_frame.stride(1) as usize; // U and V have same stride

    let (y_plane, u_plane, v_plane) = get_planes_mut(out_frame);

    for y in 0..height {
        let y_row = y * y_stride;
        let uv_row = y * uv_stride;

        for x in 0..width {
            let idx = y * width + x;
            let r = frame.planes[0][idx];
            let g = frame.planes[1][idx];
            let b = frame.planes[2][idx];

            // RGB to YUV conversion (BT.709 coefficients)
            let y_val = 0.2126 * r + 0.7152 * g + 0.0722 * b;
            let u_val = -0.1146 * r - 0.3854 * g + 0.5000 * b + 0.5;
            let v_val = 0.5000 * r - 0.4542 * g - 0.0458 * b + 0.5;

            // Write Y for every pixel
            let y_scaled = (y_val * max_val).clamp(0.0, max_val) as u16;
            let y_bytes = y_scaled.to_le_bytes();
            let y_offset = y_row + x * (2); // 2 bytes per sample for 10-bit
            if y_offset + 1 < y_plane.len() {
                y_plane[y_offset] = y_bytes[0];
                y_plane[y_offset + 1] = y_bytes[1];
            }

            // Write U/V for every other pixel (4:2:2 subsampling)
            if x % 2 == 0 {
                let uv_x = x / 2;
                let u_scaled = (u_val * max_val).clamp(0.0, max_val) as u16;
                let v_scaled = (v_val * max_val).clamp(0.0, max_val) as u16;
                let u_bytes = u_scaled.to_le_bytes();
                let v_bytes = v_scaled.to_le_bytes();
                let uv_offset = uv_row + uv_x * 2;
                if uv_offset + 1 < u_plane.len() && uv_offset + 1 < v_plane.len() {
                    u_plane[uv_offset] = u_bytes[0];
                    u_plane[uv_offset + 1] = u_bytes[1];
                    v_plane[uv_offset] = v_bytes[0];
                    v_plane[uv_offset + 1] = v_bytes[1];
                }
            }
        }
    }

    Ok(())
}

/// Convert RGB planar f32 to YUV444P (10-bit or 8-bit)
fn convert_rgb_to_yuv444(
    frame: &VideoFrameData,
    out_frame: &mut ffmpeg_next::frame::Video,
    bit_depth: u8,
) -> Result<()> {
    let width = frame.width as usize;
    let height = frame.height as usize;
    let max_val = if bit_depth >= 10 { 1023.0 } else { 255.0 };

    let y_stride = out_frame.stride(0) as usize;
    let uv_stride = out_frame.stride(1) as usize;

    let (y_plane, u_plane, v_plane) = get_planes_mut(out_frame);

    for y in 0..height {
        let _row = y * y_stride;

        for x in 0..width {
            let idx = y * width + x;
            let r = frame.planes[0][idx];
            let g = frame.planes[1][idx];
            let b = frame.planes[2][idx];

            let y_val = 0.2126 * r + 0.7152 * g + 0.0722 * b;
            let u_val = -0.1146 * r - 0.3854 * g + 0.5000 * b + 0.5;
            let v_val = 0.5000 * r - 0.4542 * g - 0.0458 * b + 0.5;

            let y_scaled = (y_val * max_val).clamp(0.0, max_val) as u16;
            let u_scaled = (u_val * max_val).clamp(0.0, max_val) as u16;
            let v_scaled = (v_val * max_val).clamp(0.0, max_val) as u16;

            let offset = y * y_stride + x * 2;
            if offset + 1 < y_plane.len() {
                let y_bytes = y_scaled.to_le_bytes();
                y_plane[offset] = y_bytes[0];
                y_plane[offset + 1] = y_bytes[1];
            }

            let uv_offset = y * uv_stride + x * 2;
            if uv_offset + 1 < u_plane.len() && uv_offset + 1 < v_plane.len() {
                let u_bytes = u_scaled.to_le_bytes();
                let v_bytes = v_scaled.to_le_bytes();
                u_plane[uv_offset] = u_bytes[0];
                u_plane[uv_offset + 1] = u_bytes[1];
                v_plane[uv_offset] = v_bytes[0];
                v_plane[uv_offset + 1] = v_bytes[1];
            }
        }
    }

    Ok(())
}

/// Convert RGB planar f32 to YUV420P (10-bit or 8-bit)
fn convert_rgb_to_yuv420(
    frame: &VideoFrameData,
    out_frame: &mut ffmpeg_next::frame::Video,
    bit_depth: u8,
) -> Result<()> {
    let width = frame.width as usize;
    let height = frame.height as usize;
    let max_val = if bit_depth >= 10 { 1023.0 } else { 255.0 };

    let y_stride = out_frame.stride(0) as usize;
    let uv_stride = out_frame.stride(1) as usize; // U and V have half width/height stride

    let (y_plane, u_plane, v_plane) = get_planes_mut(out_frame);

    for y in 0..height {
        let _y_row = y * y_stride;

        for x in 0..width {
            let idx = y * width + x;
            let r = frame.planes[0][idx];
            let g = frame.planes[1][idx];
            let b = frame.planes[2][idx];

            let y_val = 0.2126 * r + 0.7152 * g + 0.0722 * b;
            let u_val = -0.1146 * r - 0.3854 * g + 0.5000 * b + 0.5;
            let v_val = 0.5000 * r - 0.4542 * g - 0.0458 * b + 0.5;

            let y_scaled = (y_val * max_val).clamp(0.0, max_val) as u16;
            let y_bytes = y_scaled.to_le_bytes();
            let y_offset = y * y_stride + x * 2;
            if y_offset + 1 < y_plane.len() {
                y_plane[y_offset] = y_bytes[0];
                y_plane[y_offset + 1] = y_bytes[1];
            }

            // UV at quarter resolution (4:2:0)
            if y % 2 == 0 && x % 2 == 0 {
                let uv_y = y / 2;
                let uv_x = x / 2;
                let uv_row = uv_y * uv_stride;
                let uv_offset = uv_row + uv_x * 2;

                if uv_offset + 1 < u_plane.len() && uv_offset + 1 < v_plane.len() {
                    let u_scaled = (u_val * max_val).clamp(0.0, max_val) as u16;
                    let v_scaled = (v_val * max_val).clamp(0.0, max_val) as u16;
                    let u_bytes = u_scaled.to_le_bytes();
                    let v_bytes = v_scaled.to_le_bytes();
                    u_plane[uv_offset] = u_bytes[0];
                    u_plane[uv_offset + 1] = u_bytes[1];
                    v_plane[uv_offset] = v_bytes[0];
                    v_plane[uv_offset + 1] = v_bytes[1];
                }
            }
        }
    }

    Ok(())
}

/// Copy RGB planar f32 to GBR planar (for raw video / ProRes 4444)
fn copy_rgb_planar(
    frame: &VideoFrameData,
    out_frame: &mut ffmpeg_next::frame::Video,
    bit_depth: u8,
) -> Result<()> {
    let width = frame.width as usize;
    let height = frame.height as usize;
    let max_val = if bit_depth >= 10 { 1023.0 } else { 255.0 };

    for plane_idx in 0..3 {
        let stride = out_frame.stride(plane_idx) as usize;
        let out_plane = out_frame.data_mut(plane_idx);
        let in_plane = &frame.planes[plane_idx];

        for y in 0..height {
            let _row = y * stride;
            for x in 0..width {
                let idx = y * width + x;
                let val = (in_plane[idx] * max_val).clamp(0.0, max_val) as u16;
                let bytes = val.to_le_bytes();
                let offset = y * stride + x * 2;
                if offset + 1 < out_plane.len() {
                    out_plane[offset] = bytes[0];
                    out_plane[offset + 1] = bytes[1];
                }
            }
        }
    }

    Ok(())
}

/// Generate output path from input path and pipeline config
fn generate_output_path(pipeline: &ConversionPipeline, input_path: &Path) -> Result<PathBuf> {
    let stem = input_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("output");

    let ext = pipeline.output.container.extension();
    let filename = format!(
        "{}_{}.{}",
        stem,
        pipeline.target_log.to_string().to_lowercase(),
        ext
    );

    let output_path = if pipeline.output.output_path.is_dir() {
        pipeline.output.output_path.join(filename)
    } else {
        pipeline.output.output_path.with_file_name(filename)
    };

    Ok(output_path)
}

/// Preserve metadata from input to output
fn preserve_metadata(ictx: &Input, octx: &mut Output) -> Result<()> {
    // Copy global metadata
    let input_metadata = ictx.metadata();
    let mut output_metadata = octx.metadata_mut();

    for (key, value) in input_metadata.iter() {
        // Skip internal FFmpeg metadata keys
        if !key.starts_with("encoder") && !key.starts_with("creation_time") {
            output_metadata.set(key, value).map_err(|e| {
                LogConvertError::Pipeline(format!("Failed to set metadata '{}': {}", key, e))
            })?;
        }
    }

    // Copy chapter information if present
    for chapter in ictx.chapters() {
        let mut out_chapter = octx
            .add_chapter(
                chapter.id(),
                chapter.time_base(),
                chapter.start(),
                chapter.end(),
                "", // title (empty string as default)
            )
            .map_err(|e| LogConvertError::Pipeline(format!("Failed to add chapter: {}", e)))?;

        // Set chapter metadata - set_metadata takes key and value, returns ()
        for (key, value) in chapter.metadata().iter() {
            out_chapter.set_metadata(key, value);
        }
    }

    // Copy side data (timecode, etc.) from video stream
    if let Some(input_stream) = ictx.streams().best(ffmpeg_next::media::Type::Video) {
        for side_data in input_stream.side_data() {
            // Copy timecode side data
            if matches!(side_data, ffmpeg_next::SideDataType::Timecode) {
                // Note: Full side data copying requires more complex handling
                // This is a placeholder for the concept
            }
        }
    }

    Ok(())
}

/// Calculate bitrate based on resolution, fps, bit depth, and codec
fn calculate_bitrate(
    width: u32,
    height: u32,
    frame_rate: (i32, i32),
    bit_depth: u8,
    codec_name: &str,
    profile: Option<&str>,
) -> u64 {
    // Calculate pixels per second
    let pixels_per_frame = (width * height) as f64;
    let fps = frame_rate.0 as f64 / frame_rate.1 as f64;
    let pixels_per_second = pixels_per_frame * fps;

    // Base bitrate per pixel (bits per pixel) based on codec and profile
    let base_bpp = match codec_name {
        "prores_ks" => match profile {
            Some("4444") | Some("4444xq") => 20.0, // ProRes 4444/4444XQ ~20 bpp
            Some("4") => 14.0,                       // ProRes 422 HQ ~14 bpp
            Some("3") => 10.0,                       // ProRes 422 ~10 bpp
            Some("2") => 7.0,                        // ProRes 422 LT ~7 bpp
            Some("1") => 5.0,                        // ProRes 422 Proxy ~5 bpp
            _ => 10.0,                               // Default ProRes 422 ~10 bpp
        },
        "libx264" => match profile {
            Some("high") => 0.15,    // H.264 High profile ~0.15 bpp
            Some("main") => 0.12,    // H.264 Main profile ~0.12 bpp
            Some("baseline") => 0.1, // H.264 Baseline ~0.1 bpp
            _ => 0.15,
        },
        "libx265" => match profile {
            Some("main") => 0.08,    // HEVC Main ~0.08 bpp
            Some("main10") => 0.07,  // HEVC Main 10 ~0.07 bpp
            _ => 0.08,
        },
        "dnxhr" => match profile {
            Some("hqx") => 12.0,  // DNxHR HQX ~12 bpp
            Some("hq") => 9.0,    // DNxHR HQ ~9 bpp
            Some("sq") => 5.0,    // DNxHR SQ ~5 bpp
            Some("lb") => 3.0,    // DNxHR LB ~3 bpp
            _ => 9.0,
        },
        "rawvideo" => 24.0 * (bit_depth as f64 / 8.0), // Raw video: bits per pixel * channels
        _ => 10.0, // Default fallback ~10 bpp
    };

    // Adjust for bit depth (higher bit depth = more bits per pixel)
    let bit_depth_factor = bit_depth as f64 / 8.0;

    // Calculate target bitrate in bits per second
    let bitrate_bps = pixels_per_second * base_bpp * bit_depth_factor;

    // Clamp to reasonable bounds (1 Mbps to 2 Gbps)
    bitrate_bps.clamp(1_000_000.0, 2_000_000_000.0) as u64
}
