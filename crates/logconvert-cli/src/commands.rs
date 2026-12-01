//! CLI command definitions for LogConvert

use crate::core::{self as core};
use clap::{Parser, Subcommand, ValueEnum};
use indicatif::{ProgressBar, ProgressStyle};
use std::path::PathBuf;
use std::time::Duration;

/// Log format variants for CLI
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum CliLogFormat {
    Rec709,
    LogC3,
    LogC4,
    SLog2,
    SLog3,
    VLog,
    VLogL,
    CanonLog,
    CLog2,
    CLog3,
    RedLog3G10,
    AppleLog,
    Linear,
}

impl From<CliLogFormat> for core::color::LogFormat {
    fn from(fmt: CliLogFormat) -> Self {
        match fmt {
            CliLogFormat::Rec709 => core::color::LogFormat::Rec709,
            CliLogFormat::LogC3 => core::color::LogFormat::LogC3,
            CliLogFormat::LogC4 => core::color::LogFormat::LogC4,
            CliLogFormat::SLog2 => core::color::LogFormat::SLog2,
            CliLogFormat::SLog3 => core::color::LogFormat::SLog3,
            CliLogFormat::VLog => core::color::LogFormat::VLog,
            CliLogFormat::VLogL => core::color::LogFormat::VLogL,
            CliLogFormat::CanonLog => core::color::LogFormat::CanonLog,
            CliLogFormat::CLog2 => core::color::LogFormat::CLog2,
            CliLogFormat::CLog3 => core::color::LogFormat::CLog3,
            CliLogFormat::RedLog3G10 => core::color::LogFormat::RedLog3G10,
            CliLogFormat::AppleLog => core::color::LogFormat::AppleLog,
            CliLogFormat::Linear => core::color::LogFormat::Linear,
        }
    }
}

/// Video codec options
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum CliCodec {
    ProRes422,
    ProRes422HQ,
    ProRes422LT,
    ProRes4444,
    ProRes4444XQ,
    H264,
    Hevc,
    DnxhrHqx,
    DnxhrHq,
    RawVideo,
}

impl From<CliCodec> for core::pipeline::Codec {
    fn from(codec: CliCodec) -> Self {
        match codec {
            CliCodec::ProRes422 => core::pipeline::Codec::ProRes422,
            CliCodec::ProRes422HQ => core::pipeline::Codec::ProRes422HQ,
            CliCodec::ProRes422LT => core::pipeline::Codec::ProRes422LT,
            CliCodec::ProRes4444 => core::pipeline::Codec::ProRes4444,
            CliCodec::ProRes4444XQ => core::pipeline::Codec::ProRes4444XQ,
            CliCodec::H264 => core::pipeline::Codec::H264,
            CliCodec::Hevc => core::pipeline::Codec::Hevc,
            CliCodec::DnxhrHqx => core::pipeline::Codec::DnxhrHqx,
            CliCodec::DnxhrHq => core::pipeline::Codec::DnxhrHq,
            CliCodec::RawVideo => core::pipeline::Codec::RawVideo,
        }
    }
}

/// Container format
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum CliContainer {
    Mov,
    Mp4,
    Mxf,
    Mkv,
}

impl From<CliContainer> for core::pipeline::Container {
    fn from(container: CliContainer) -> Self {
        match container {
            CliContainer::Mov => core::pipeline::Container::Mov,
            CliContainer::Mp4 => core::pipeline::Container::Mp4,
            CliContainer::Mxf => core::pipeline::Container::Mxf,
            CliContainer::Mkv => core::pipeline::Container::Mkv,
        }
    }
}

/// Main CLI arguments
#[derive(Parser, Debug)]
#[command(name = "logconvert", version, about = "LogConvert - Video log conversion tool")]
pub struct Args {
    #[command(subcommand)]
    pub command: Commands,

    /// Verbose output
    #[arg(short, long, global = true)]
    pub verbose: bool,
}

/// CLI subcommands
#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Convert a video file to a target log format
    Convert {
        /// Input video file
        input: PathBuf,

        /// Target log format
        #[arg(long)]
        to_log: CliLogFormat,

        /// LUT file to apply (.cube, .3dl, .look)
        #[arg(long)]
        lut: Option<PathBuf>,

        /// Grade parameters JSON file
        #[arg(long)]
        grade: Option<PathBuf>,

        /// Output file
        #[arg(short, long)]
        output: PathBuf,

        /// Output codec
        #[arg(long)]
        codec: Option<CliCodec>,

        /// Output container format
        #[arg(long, default_value = "mov")]
        container: CliContainer,

        /// Bit depth (8, 10, 12, 16)
        #[arg(long, default_value = "10")]
        bit_depth: u8,

        /// Preserve metadata from input
        #[arg(long)]
        preserve_metadata: bool,
    },

    /// Batch convert multiple files
    Batch {
        /// Input video files
        inputs: Vec<PathBuf>,

        /// Target log format
        #[arg(long)]
        to_log: CliLogFormat,

        /// Preset name
        #[arg(long)]
        preset: String,

        /// Output directory
        #[arg(short, long)]
        output_dir: Option<PathBuf>,
    },

    /// Probe video file metadata
    Probe {
        /// Input video file
        input: PathBuf,

        /// Output as JSON
        #[arg(long)]
        json: bool,
    },

    /// Bake LUTs with grade parameters
    LutBake {
        /// Grade parameters JSON file
        grade: PathBuf,

        /// LUT files to bake
        #[arg(long)]
        lut: Vec<PathBuf>,

        /// Intensity for each LUT
        #[arg(long)]
        intensity: Vec<f32>,

        /// Grid size (17, 33, 65)
        #[arg(long, default_value = "33")]
        grid_size: u32,

        /// Output LUT file
        #[arg(short, long)]
        output: PathBuf,
    },
}

impl Commands {
    /// Execute the command
    pub async fn execute(self) -> anyhow::Result<()> {
        match self {
            Commands::Convert {
                input,
                to_log,
                lut,
                grade,
                output,
                codec,
                container,
                bit_depth,
                preserve_metadata,
            } => {
                convert_command(input, to_log, lut, grade, output, codec, container, bit_depth, preserve_metadata).await
            }
            Commands::Batch {
                inputs,
                to_log,
                preset,
                output_dir,
            } => {
                batch_command(inputs, to_log, preset, output_dir).await
            }
            Commands::Probe { input, json } => {
                probe_command(input, json).await
            }
            Commands::LutBake {
                grade,
                lut,
                intensity,
                grid_size,
                output,
            } => {
                lut_bake_command(grade, lut, intensity, grid_size, output).await
            }
        }
    }
}

/// Convert a single video file
async fn convert_command(
    input: PathBuf,
    to_log: CliLogFormat,
    lut: Option<PathBuf>,
    grade: Option<PathBuf>,
    output: PathBuf,
    codec: Option<CliCodec>,
    container: CliContainer,
    bit_depth: u8,
    preserve_metadata: bool,
) -> anyhow::Result<()> {
    let luts = if let Some(lut_path) = lut {
        vec![core::lut_parser::parse_cube(&std::fs::read(&lut_path)?)?]
    } else {
        vec![]
    };

    let grade_params = if let Some(grade_path) = grade {
        let content = std::fs::read_to_string(&grade_path)?;
        serde_json::from_str(&content)?
    } else {
        core::grade::GradeParams::default()
    };

    let pipeline = core::pipeline::ConversionPipeline {
        input: core::pipeline::VideoInput::File(input),
        target_log: to_log.into(),
        color_config: core::color::ColorConfig::Custom {
            matrix: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            curve: core::color::CurveParams::default(),
        },
        luts,
        grade: grade_params,
        output: core::pipeline::OutputConfig {
            codec: codec.unwrap_or(CliCodec::ProRes422).into(),
            profile: "hq".to_string(),
            bit_depth,
            color_tags: core::pipeline::ColorTags::default(),
            container: container.into(),
            output_path: output.clone(),
            preserve_metadata,
            overwrite: false,
        },
    };

    let pb = ProgressBar::new_spinner();
    pb.set_style(ProgressStyle::default_spinner()
        .template("{spinner:.green} {msg}")
        .unwrap()
        .tick_strings(&["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"]));
    pb.set_message(format!("Converting {} to {}...", input.display(), output.display()));
    pb.enable_steady_tick(Duration::from_millis(100));

    let result = core::pipeline::convert(pipeline)?;

    pb.finish_with_message(format!("Done! Output: {} ({} frames)", result.path.display(), result.frames_processed));
    Ok(())
}

/// Batch convert multiple files
async fn batch_command(
    inputs: Vec<PathBuf>,
    to_log: CliLogFormat,
    preset: String,
    output_dir: Option<PathBuf>,
) -> anyhow::Result<()> {
    let pb = ProgressBar::new(inputs.len() as u64);
    pb.set_style(ProgressStyle::default_bar()
        .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} ({eta})")
        .unwrap()
        .progress_chars("#>-"));

    pb.set_message("Batch converting...");

    for (i, input) in inputs.iter().enumerate() {
        pb.inc(1);
        let stem = input.file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("output");
        let ext = if let Some(ref dir) = output_dir {
            "mov"
        } else {
            input.extension().and_then(|s| s.to_str()).unwrap_or("mov")
        };

        let output = output_dir.as_ref().map(|d| d.join(format!("{}.{}", stem, ext)))
            .unwrap_or_else(|| input.with_file_name(format!("{}_{}.{}", stem, "converted", ext)));

        let pipeline = core::pipeline::ConversionPipeline {
            input: core::pipeline::VideoInput::File(input),
            target_log: to_log.into(),
            color_config: core::color::ColorConfig::Custom {
                matrix: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                curve: core::color::CurveParams::default(),
            },
            luts: vec![],
            grade: core::grade::GradeParams::default(),
            output: core::pipeline::OutputConfig {
                codec: core::pipeline::Codec::ProRes422,
                profile: preset.clone(),
                bit_depth: 10,
                color_tags: core::pipeline::ColorTags::default(),
                container: core::pipeline::Container::Mov,
                output_path: output,
                preserve_metadata: true,
                overwrite: false,
            },
        };

        match core::pipeline::convert(pipeline) {
            Ok(result) => {
                pb.println(format!("  -> {} ({} frames)", result.path.display(), result.frames_processed));
            }
            Err(e) => {
                pb.println(format!("  -> ERROR: {}", e));
            }
        }
    }

    pb.finish_with_message("Batch conversion complete!");
    Ok(())
}

/// Probe video file metadata
async fn probe_command(input: PathBuf, json: bool) -> anyhow::Result<()> {
    let metadata = core::probe(&input)?;

    if json {
        println!("{}", serde_json::to_string_pretty(&metadata)?);
    } else {
        println!("File: {}", input.display());
        println!("  Resolution: {}x{}", metadata.width, metadata.height);
        println!("  Bit depth: {}", metadata.bit_depth);
        println!("  Codec: {}", metadata.codec);
        println!("  Duration: {:.2}s", metadata.duration_seconds);
        println!("  Frame rate: {}", metadata.frame_rate);
        if let Some(log_format) = metadata.detected_log_format {
            println!("  Detected log format: {:?}", log_format);
        }
        if let Some(primaries) = metadata.color_primaries {
            println!("  Color primaries: {:?}", primaries);
        }
        if let Some(transfer) = metadata.transfer_characteristic {
            println!("  Transfer: {:?}", transfer);
        }
        if let Some(matrix) = metadata.matrix_coefficients {
            println!("  Matrix: {:?}", matrix);
        }
    }
    Ok(())
}

/// Bake LUTs with grade parameters
async fn lut_bake_command(
    grade: PathBuf,
    lut: Vec<PathBuf>,
    intensity: Vec<f32>,
    grid_size: u32,
    output: PathBuf,
) -> anyhow::Result<()> {
    println!("Baking LUT with grid size {} to {}", grid_size, output.display());
    // TODO: Implement LUT baking using core::lut::bake_luts
    println!("LUT baking not yet fully implemented");
    Ok(())
}