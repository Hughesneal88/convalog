//! CLI command definitions for LogConvert

use clap::{Parser, Subcommand, ValueEnum};
use indicatif::{ProgressBar, ProgressStyle};
use logconvert_core as core;
use std::path::PathBuf;
use std::time::Duration;

/// Parse bit depth from string
fn parse_bit_depth(s: &str) -> Result<u8, String> {
    match s {
        "8" => Ok(8),
        "10" => Ok(10),
        "12" => Ok(12),
        "16" => Ok(16),
        _ => Err("bit depth must be 8, 10, 12, or 16".to_string()),
    }
}

/// Log format variants for CLI
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
#[value(rename_all = "lowercase")]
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
#[value(rename_all = "lowercase")]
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
#[command(
    name = "logconvert",
    version,
    about = "LogConvert - Video log conversion tool"
)]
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

        /// LUT files to apply (.cube, .3dl, .look)
        #[arg(long)]
        lut: Vec<PathBuf>,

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
        #[arg(long, default_value = "10", value_parser = parse_bit_depth)]
        bit_depth: u8,

        /// Overwrite output file if it exists
        #[arg(long)]
        overwrite: bool,

        /// Input log format (for override/detection)
        #[arg(long)]
        from_log: Option<CliLogFormat>,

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

        /// Output codec
        #[arg(long)]
        codec: Option<CliCodec>,

        /// Output container format
        #[arg(long, default_value = "mov")]
        container: CliContainer,

        /// Bit depth (8, 10, 12, 16)
        #[arg(long, default_value = "10", value_parser = parse_bit_depth)]
        bit_depth: u8,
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
                overwrite,
                from_log,
                preserve_metadata,
            } => {
                convert_command(
                    input,
                    to_log,
                    lut,
                    grade,
                    output,
                    codec,
                    container,
                    bit_depth,
                    overwrite,
                    from_log,
                    preserve_metadata,
                )
                .await
            }
            Commands::Batch {
                inputs,
                to_log,
                preset,
                output_dir,
                codec,
                container,
                bit_depth,
            } => {
                batch_command(
                    inputs, to_log, preset, output_dir, codec, container, bit_depth,
                )
                .await
            }
            Commands::Probe { input, json } => probe_command(input, json).await,
            Commands::LutBake {
                grade,
                lut,
                intensity,
                grid_size,
                output,
            } => lut_bake_command(grade, lut, intensity, grid_size, output).await,
        }
    }
}

/// Validate grade parameters
fn validate_grade_params(params: &core::grade::GradeParams) -> anyhow::Result<()> {
    // Validate primary grade
    let primary = &params.primary;

    // Validate lift/gamma/gain/offset ranges (should be reasonable values)
    for &val in &primary.lift {
        if val < -1.0 || val > 1.0 {
            return Err(anyhow::anyhow!(
                "Primary lift values must be between -1.0 and 1.0"
            ));
        }
    }
    for &val in &primary.gamma {
        if val <= 0.0 || val > 10.0 {
            return Err(anyhow::anyhow!(
                "Primary gamma values must be positive and reasonable"
            ));
        }
    }
    for &val in &primary.gain {
        if val < 0.0 || val > 10.0 {
            return Err(anyhow::anyhow!(
                "Primary gain values must be non-negative and reasonable"
            ));
        }
    }
    for &val in &primary.offset {
        if val < -1.0 || val > 1.0 {
            return Err(anyhow::anyhow!(
                "Primary offset values must be between -1.0 and 1.0"
            ));
        }
    }

    // Validate contrast/pivot
    if primary.contrast <= 0.0 || primary.contrast > 10.0 {
        return Err(anyhow::anyhow!("Contrast must be positive and reasonable"));
    }
    if primary.pivot < 0.0 || primary.pivot > 1.0 {
        return Err(anyhow::anyhow!("Pivot must be between 0.0 and 1.0"));
    }

    // Validate saturation
    if params.primary.saturation < 0.0 || params.primary.saturation > 10.0 {
        return Err(anyhow::anyhow!(
            "Saturation must be non-negative and reasonable"
        ));
    }

    // Validate temperature/tint (reasonable ranges)
    if params.primary.temperature < -100.0 || params.primary.temperature > 100.0 {
        return Err(anyhow::anyhow!("Temperature must be reasonable"));
    }
    if params.primary.tint < -100.0 || params.primary.tint > 100.0 {
        return Err(anyhow::anyhow!("Tint must be reasonable"));
    }

    // Validate curves
    let validate_curve = |name: &str, curve: &Vec<[f32; 2]>| -> anyhow::Result<()> {
        if curve.is_empty() {
            return Err(anyhow::anyhow!("{} curve cannot be empty", name));
        }
        if curve.len() < 2 {
            return Err(anyhow::anyhow!(
                "{} curve must have at least 2 points",
                name
            ));
        }
        // Check x values are sorted
        for i in 1..curve.len() {
            if curve[i][0] <= curve[i - 1][0] {
                return Err(anyhow::anyhow!(
                    "{} curve x values must be strictly increasing",
                    name
                ));
            }
        }
        // Check y values are in reasonable range
        for point in curve {
            if point[0] < 0.0 || point[0] > 1.0 {
                return Err(anyhow::anyhow!("{} curve x values must be in [0, 1]", name));
            }
            if point[1] < -1.0 || point[1] > 2.0 {
                return Err(anyhow::anyhow!(
                    "{} curve y values must be in reasonable range",
                    name
                ));
            }
        }
        Ok(())
    };

    validate_curve("master", &params.curves.master)?;
    validate_curve("red", &params.curves.red)?;
    validate_curve("green", &params.curves.green)?;
    validate_curve("blue", &params.curves.blue)?;
    validate_curve("hue_vs_hue", &params.curves.hue_vs_hue)?;
    validate_curve("hue_vs_sat", &params.curves.hue_vs_sat)?;
    validate_curve("luma_vs_sat", &params.curves.luma_vs_sat)?;
    validate_curve("sat_vs_sat", &params.curves.sat_vs_sat)?;

    // Validate qualifiers
    for (i, qualifier) in params.qualifiers.iter().enumerate() {
        if qualifier.hue_center < 0.0 || qualifier.hue_center >= 360.0 {
            return Err(anyhow::anyhow!(
                "Qualifier {}: hue_center must be in [0, 360)",
                i
            ));
        }
        if qualifier.hue_width <= 0.0 || qualifier.hue_width > 360.0 {
            return Err(anyhow::anyhow!(
                "Qualifier {}: hue_width must be in (0, 360]",
                i
            ));
        }
        if qualifier.saturation_min < 0.0 || qualifier.saturation_min > 1.0 {
            return Err(anyhow::anyhow!(
                "Qualifier {}: saturation_min must be in [0, 1]",
                i
            ));
        }
        if qualifier.saturation_max < 0.0 || qualifier.saturation_max > 1.0 {
            return Err(anyhow::anyhow!(
                "Qualifier {}: saturation_max must be in [0, 1]",
                i
            ));
        }
        if qualifier.saturation_min > qualifier.saturation_max {
            return Err(anyhow::anyhow!(
                "Qualifier {}: saturation_min must be <= saturation_max",
                i
            ));
        }
        if qualifier.luma_min < 0.0 || qualifier.luma_min > 1.0 {
            return Err(anyhow::anyhow!(
                "Qualifier {}: luma_min must be in [0, 1]",
                i
            ));
        }
        if qualifier.luma_max < 0.0 || qualifier.luma_max > 1.0 {
            return Err(anyhow::anyhow!(
                "Qualifier {}: luma_max must be in [0, 1]",
                i
            ));
        }
        if qualifier.luma_min > qualifier.luma_max {
            return Err(anyhow::anyhow!(
                "Qualifier {}: luma_min must be <= luma_max",
                i
            ));
        }
        if qualifier.softness < 0.0 || qualifier.softness > 100.0 {
            return Err(anyhow::anyhow!(
                "Qualifier {}: softness must be non-negative and reasonable",
                i
            ));
        }
    }

    // Validate creative grade
    let creative = &params.creative;
    if creative.lut_blend < 0.0 || creative.lut_blend > 1.0 {
        return Err(anyhow::anyhow!("Creative lut_blend must be in [0, 1]"));
    }
    if creative.halation < 0.0 || creative.halation > 10.0 {
        return Err(anyhow::anyhow!(
            "Creative halation must be non-negative and reasonable"
        ));
    }
    if creative.grain < 0.0 || creative.grain > 10.0 {
        return Err(anyhow::anyhow!(
            "Creative grain must be non-negative and reasonable"
        ));
    }
    if creative.gate_weave < 0.0 || creative.gate_weave > 10.0 {
        return Err(anyhow::anyhow!(
            "Creative gate_weave must be non-negative and reasonable"
        ));
    }
    if creative.vignette < 0.0 || creative.vignette > 1.0 {
        return Err(anyhow::anyhow!("Creative vignette must be in [0, 1]"));
    }

    Ok(())
}

/// Create ColorConfig for a target log format
fn color_config_for_log_format(log_format: CliLogFormat) -> core::color::ColorConfig {
    use logconvert_core::color::{CurveParams, LogFormat};
    let log_fmt: LogFormat = log_format.into();

    // Get the matrix for the target log format
    let matrix = log_fmt.to_linear_matrix();

    // Use the curve parameters for this log format
    let curve = CurveParams {
        log_format: log_format.into(),
        coefficients: None,
    };

    core::color::ColorConfig::Custom { matrix, curve }
}

/// Convert a single video file
#[allow(clippy::too_many_arguments)]
async fn convert_command(
    input: PathBuf,
    to_log: CliLogFormat,
    lut: Vec<PathBuf>,
    grade: Option<PathBuf>,
    output: PathBuf,
    codec: Option<CliCodec>,
    container: CliContainer,
    bit_depth: u8,
    overwrite: bool,
    from_log: Option<CliLogFormat>,
    preserve_metadata: bool,
) -> anyhow::Result<()> {
    let luts: Vec<core::lut::Lut3D> = lut
        .iter()
        .map(|lut_path| core::lut_parser::parse_cube(&std::fs::read(lut_path)?))
        .collect::<Result<Vec<_>, _>>()?;

    let grade_params = if let Some(grade_path) = grade {
        let content = std::fs::read_to_string(&grade_path)?;
        let params: core::grade::GradeParams = serde_json::from_str(&content)
            .map_err(|e| anyhow::anyhow!("Invalid grade JSON: {}", e))?;
        validate_grade_params(&params)?;
        params
    } else {
        core::grade::GradeParams::default()
    };

    let pipeline = core::pipeline::ConversionPipeline {
        input: core::pipeline::VideoInput::File(input.clone()),
        target_log: to_log.into(),
        input_log: from_log.map(|f| f.into()),
        color_config: color_config_for_log_format(to_log),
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
            overwrite,
        },
    };

    let pb = ProgressBar::new_spinner();
    pb.set_style(
        ProgressStyle::default_spinner()
            .template("{spinner:.green} {msg}")
            .unwrap()
            .tick_strings(&["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"]),
    );
    pb.set_message(format!(
        "Converting {} to {}...",
        input.display(),
        output.display()
    ));
    pb.enable_steady_tick(Duration::from_millis(100));

    let result = core::pipeline::convert(pipeline)?;

    pb.finish_with_message(format!(
        "Done! Output: {} ({} frames)",
        result.path.display(),
        result.frames_processed
    ));
    Ok(())
}

/// Batch convert multiple files
#[allow(clippy::too_many_arguments)]
async fn batch_command(
    inputs: Vec<PathBuf>,
    to_log: CliLogFormat,
    _preset: String,
    output_dir: Option<PathBuf>,
    codec: Option<CliCodec>,
    container: CliContainer,
    bit_depth: u8,
) -> anyhow::Result<()> {
    let pb = ProgressBar::new(inputs.len() as u64);
    pb.set_style(
        ProgressStyle::default_bar()
            .template(
                "{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} ({eta})",
            )
            .unwrap()
            .progress_chars("#>-"),
    );

    pb.set_message("Batch converting...");

    for input in inputs.iter() {
        pb.inc(1);
        let stem = input
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("output");
        let ext = if output_dir.is_some() {
            "mov"
        } else {
            input.extension().and_then(|s| s.to_str()).unwrap_or("mov")
        };

        let output = output_dir
            .as_ref()
            .map(|d| d.join(format!("{}.{}", stem, ext)))
            .unwrap_or_else(|| input.with_file_name(format!("{}_{}.{}", stem, "converted", ext)));

        let pipeline = core::pipeline::ConversionPipeline {
            input: core::pipeline::VideoInput::File(input.to_path_buf()),
            target_log: to_log.into(),
            input_log: None,
            color_config: color_config_for_log_format(to_log),
            luts: vec![],
            grade: core::grade::GradeParams::default(),
            output: core::pipeline::OutputConfig {
                codec: codec.unwrap_or(CliCodec::ProRes422).into(),
                profile: "hq".to_string(),
                bit_depth,
                color_tags: core::pipeline::ColorTags::default(),
                container: container.into(),
                output_path: output,
                preserve_metadata: true,
                overwrite: false,
            },
        };

        match core::pipeline::convert(pipeline) {
            Ok(result) => {
                pb.println(format!(
                    "  -> {} ({} frames)",
                    result.path.display(),
                    result.frames_processed
                ));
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
    let metadata = core::probe(&input).map_err(|e| anyhow::anyhow!("Failed to probe: {}", e))?;

    if json {
        println!("{}", serde_json::to_string_pretty(&metadata)?);
    } else {
        println!("File: {}", input.display());
        println!("  Resolution: {}x{}", metadata.width, metadata.height);
        println!("  Bit depth: {}", metadata.bit_depth);
        println!("  Codec: {}", metadata.codec);
        println!("  Duration: {:.2}s", metadata.duration_seconds);
        println!(
            "  Frame rate: {}/{}",
            metadata.frame_rate.0, metadata.frame_rate.1
        );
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
    println!(
        "Baking LUT with grid size {} to {}",
        grid_size,
        output.display()
    );

    // Parse the grade parameters
    let grade_content = std::fs::read_to_string(&grade)?;
    let grade_params: core::grade::GradeParams = serde_json::from_str(&grade_content)?;

    // Parse the LUT files
    let luts: Vec<core::lut::Lut3D> = lut
        .iter()
        .map(|lut_path| core::lut_parser::parse_cube(&std::fs::read(lut_path)?))
        .collect::<Result<Vec<_>, _>>()?;

    // Check that intensity matches number of LUTs
    if !intensity.is_empty() && intensity.len() != luts.len() {
        return Err(anyhow::anyhow!(
            "Number of intensity values must match number of LUTs"
        ));
    }

    // Default intensity to 1.0 if not provided
    let intensities: Vec<f32> = if intensity.is_empty() {
        vec![1.0; luts.len()]
    } else {
        intensity
    };

    // Create LutLayer objects with intensity
    let layers: Vec<core::lut::LutLayer> = luts
        .into_iter()
        .zip(intensities)
        .map(|(lut, intensity)| core::lut::LutLayer {
            lut,
            intensity,
            mode: core::lut::BlendMode::Normal,
        })
        .collect();

    // Bake the LUTs
    let baked_lut = core::lut::bake_luts(
        &core::lut::Lut3D::identity(grid_size),
        &grade_params,
        &layers,
    )?;

    // Export the baked LUT
    let cube_data = core::lut_parser::to_cube(&baked_lut);
    std::fs::write(&output, cube_data)?;

    println!("LUT baked successfully to {}", output.display());
    Ok(())
}
