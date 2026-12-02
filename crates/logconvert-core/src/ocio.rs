//! OCIO (OpenColorIO) integration for ACES/color space transforms

use crate::color::{ColorConfig, CurveParams, LogFormat};
use crate::error::{LogConvertError, Result};
use std::path::Path;

/// Apply OCIO color transform to pixel data
///
/// Input: flat array of f32 RGB values (3 * num_pixels)
/// Output: transformed RGB values
pub fn apply_ocio_transform(input: &[f32], config: &ColorConfig) -> Result<Vec<f32>> {
    match config {
        ColorConfig::Aces { version, idt, odt } => apply_aces_transform(input, *version, idt, odt),
        ColorConfig::Ocio {
            config_path,
            display,
            view,
        } => apply_ocio_config_transform(input, config_path, display, view),
        ColorConfig::Custom { matrix, curve } => apply_custom_transform(input, matrix, curve),
    }
}

/// Apply ACES transform using OCIO
fn apply_aces_transform(
    input: &[f32],
    version: crate::color::AcesVersion,
    idt: &str,
    odt: &str,
) -> Result<Vec<f32>> {
    // Try to load ACES config from OCIO
    let config_name = match version {
        crate::color::AcesVersion::Aces10 => "aces_1.0",
        crate::color::AcesVersion::Aces11 => "aces_1.1",
        crate::color::AcesVersion::Aces12 => "aces_1.2",
        crate::color::AcesVersion::Aces13 => "aces_1.3",
    };

    // Try to find ACES config in standard locations or use built-in
    let ocio_config = load_aces_config(config_name)?;

    // Get the processor for IDT -> ODt
    let processor = ocio_config
        .get_processor(idt, odt)
        .map_err(|e| LogConvertError::Ocio(format!("Failed to get processor: {}", e)))?;

    // Apply transform
    apply_processor(input, &processor)
}

/// Apply custom OCIO config transform
fn apply_ocio_config_transform(
    input: &[f32],
    config_path: &Path,
    display: &str,
    view: &str,
) -> Result<Vec<f32>> {
    let ocio_config = ocio::Config::from_file(config_path)
        .map_err(|e| LogConvertError::Ocio(format!("Failed to load OCIO config: {}", e)))?;

    let processor = ocio_config
        .get_processor(display, view)
        .map_err(|e| LogConvertError::Ocio(format!("Failed to get processor: {}", e)))?;

    apply_processor(input, &processor)
}

/// Apply custom matrix + curve transform
fn apply_custom_transform(
    input: &[f32],
    matrix: &[[f32; 3]; 3],
    curve: &CurveParams,
) -> Result<Vec<f32>> {
    if input.len() % 3 != 0 {
        return Err(LogConvertError::Ocio(
            "Input must be multiple of 3 (RGB)".to_string(),
        ));
    }

    let mut output = Vec::with_capacity(input.len());

    for chunk in input.chunks_exact(3) {
        let r = chunk[0];
        let g = chunk[1];
        let b = chunk[2];

        // Apply 3x3 matrix
        let r_out = matrix[0][0] * r + matrix[0][1] * g + matrix[0][2] * b;
        let g_out = matrix[1][0] * r + matrix[1][1] * g + matrix[1][2] * b;
        let b_out = matrix[2][0] * r + matrix[2][1] * g + matrix[2][2] * b;

        // Apply curve (log format conversion)
        let r_out = curve.log_format.to_linear_curve(r_out.clamp(0.0, 1.0));
        let g_out = curve.log_format.to_linear_curve(g_out.clamp(0.0, 1.0));
        let b_out = curve.log_format.to_linear_curve(b_out.clamp(0.0, 1.0));

        output.push(r_out);
        output.push(g_out);
        output.push(b_out);
    }

    Ok(output)
}

/// Load ACES OCIO config from standard locations
fn load_aces_config(config_name: &str) -> Result<ocio::Config> {
    // Try to load from OCIO environment variable first (highest priority)
    if let Ok(config_path) = std::env::var("OCIO") {
        return ocio::Config::from_file(&config_path).map_err(|e| {
            LogConvertError::Ocio(format!("Failed to load OCIO config from OCIO env: {}", e))
        });
    }

    // Try platform-specific standard locations
    let common_paths = get_aces_config_paths(config_name);

    for path in &common_paths {
        if Path::new(path).exists() {
            return ocio::Config::from_file(path).map_err(|e| {
                LogConvertError::Ocio(format!("Failed to load OCIO config from {}: {}", path, e))
            });
        }
    }

    // If no config found, create a minimal built-in ACES-like config
    create_minimal_aces_config()
}

/// Get platform-appropriate ACES config paths
fn get_aces_config_paths(config_name: &str) -> Vec<String> {
    let mut paths = Vec::new();

    // Linux / Unix
    paths.push(format!("/usr/share/ocio/{}.ocio", config_name));
    paths.push(format!("/usr/local/share/ocio/{}.ocio", config_name));
    paths.push(format!("/opt/ocio/{}.ocio", config_name));

    // macOS
    if let Ok(home) = std::env::var("HOME") {
        paths.push(format!(
            "{}/Library/ColorSync/Profiles/{}.ocio",
            home, config_name
        ));
        paths.push(format!("{}/.config/ocio/{}.ocio", home, config_name));
    }

    // Windows
    if let Ok(program_files) = std::env::var("ProgramFiles") {
        paths.push(format!(
            "{}/OpenColorIO/{}.ocio",
            program_files, config_name
        ));
    }
    if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
        paths.push(format!(
            "{}/OpenColorIO/{}.ocio",
            local_app_data, config_name
        ));
    }

    // Current directory (for development)
    paths.push(format!("./{}.ocio", config_name));
    paths.push(format!("./config/{}.ocio", config_name));

    paths
}

/// Create a minimal built-in ACES-like OCIO config for testing/fallback
fn create_minimal_aces_config() -> Result<ocio::Config> {
    use ocio::{ColorSpace, Transform, TransformDirection};

    let mut config = ocio::Config::new();

    // Set search path for any referenced files
    config.set_search_path("");

    // ========================================================================
    // Color Spaces
    // ========================================================================

    // ACES2065-1 (AP0) - The ACES container/reference space
    let mut aces2065 = ColorSpace::new("ACES2065-1");
    aces2065.set_family("aces");
    aces2065.set_equality_group("aces2065");
    aces2065.set_description("ACES 2065-1 (AP0) - ACES container/reference space");
    aces2065.set_bit_depth(ocio::BitDepth::F32);
    aces2065.set_is_data(false);
    aces2065.set_allocation(ocio::Allocation::Uniform, [0.0, 1.0]);
    config
        .add_color_space(&aces2065)
        .map_err(|e| LogConvertError::Ocio(format!("Failed to add ACES2065-1: {}", e)))?;

    // ACEScg (AP1) - Working space for CG/VFX
    let mut acescg = ColorSpace::new("ACEScg");
    acescg.set_family("aces");
    acescg.set_equality_group("acescg");
    acescg.set_description("ACEScg (AP1) - ACES working space for CG/VFX");
    acescg.set_bit_depth(ocio::BitDepth::F32);
    acescg.set_is_data(false);
    acescg.set_allocation(ocio::Allocation::Uniform, [0.0, 1.0]);
    config
        .add_color_space(&acescg)
        .map_err(|e| LogConvertError::Ocio(format!("Failed to add ACEScg: {}", e)))?;

    // sRGB - Standard display space
    let mut srgb = ColorSpace::new("sRGB");
    srgb.set_family("display");
    srgb.set_equality_group("srgb");
    srgb.set_description("sRGB - Standard display color space");
    srgb.set_bit_depth(ocio::BitDepth::F32);
    srgb.set_is_data(false);
    srgb.set_allocation(ocio::Allocation::Uniform, [0.0, 1.0]);
    config
        .add_color_space(&srgb)
        .map_err(|e| LogConvertError::Ocio(format!("Failed to add sRGB: {}", e)))?;

    // Rec.709 - HDTV display space
    let mut rec709 = ColorSpace::new("Rec.709");
    rec709.set_family("display");
    rec709.set_equality_group("rec709");
    rec709.set_description("Rec.709 - HDTV display color space");
    rec709.set_bit_depth(ocio::BitDepth::F32);
    rec709.set_is_data(false);
    rec709.set_allocation(ocio::Allocation::Uniform, [0.0, 1.0]);
    config
        .add_color_space(&rec709)
        .map_err(|e| LogConvertError::Ocio(format!("Failed to add Rec.709: {}", e)))?;

    // Utility - Raw / Linear
    let mut utility_raw = ColorSpace::new("Utility - Raw");
    utility_raw.set_family("utility");
    utility_raw.set_description("Utility - Raw / Linear (no transform)");
    utility_raw.set_bit_depth(ocio::BitDepth::F32);
    utility_raw.set_is_data(false);
    utility_raw.set_allocation(ocio::Allocation::Uniform, [0.0, 1.0]);
    config
        .add_color_space(&utility_raw)
        .map_err(|e| LogConvertError::Ocio(format!("Failed to add Utility - Raw: {}", e)))?;

    // ========================================================================
    // Transforms (Matrix transforms between spaces)
    // ========================================================================

    // AP0 (ACES2065-1) -> AP1 (ACEScg) matrix transform
    let mut ap0_to_ap1 = Transform::new(ocio::TransformType::Matrix);
    ap0_to_ap1.set_direction(TransformDirection::Forward);
    ap0_to_ap1.set_matrix(&[
        1.4514, -0.2365, -0.2149, 0.0, -0.0765, 1.1762, -0.0997, 0.0, 0.0083, -0.0060, 0.9977, 0.0,
        0.0, 0.0, 0.0, 1.0,
    ]);
    ap0_to_ap1.set_src("ACES2065-1");
    ap0_to_ap1.set_dst("ACEScg");
    config
        .add_transform(&ap0_to_ap1)
        .map_err(|e| LogConvertError::Ocio(format!("Failed to add AP0->AP1: {}", e)))?;

    // AP1 (ACEScg) -> AP0 (ACES2065-1) matrix transform
    let mut ap1_to_ap0 = Transform::new(ocio::TransformType::Matrix);
    ap1_to_ap0.set_direction(TransformDirection::Forward);
    ap1_to_ap0.set_matrix(&[
        0.7120, 0.1574, 0.1306, 0.0, 0.0472, 0.8643, 0.0885, 0.0, -0.0060, 0.0052, 1.0008, 0.0,
        0.0, 0.0, 0.0, 1.0,
    ]);
    ap1_to_ap0.set_src("ACEScg");
    ap1_to_ap0.set_dst("ACES2065-1");
    config
        .add_transform(&ap1_to_ap0)
        .map_err(|e| LogConvertError::Ocio(format!("Failed to add AP1->AP0: {}", e)))?;

    // ACES2065-1 -> sRGB (simplified - uses matrix + approximate gamma)
    // For a proper implementation, this would need a full ODT transform
    let mut aces_to_srgb = Transform::new(ocio::TransformType::Matrix);
    aces_to_srgb.set_direction(TransformDirection::Forward);
    aces_to_srgb.set_matrix(&[
        0.59719, 0.35458, 0.04823, 0.0, 0.07600, 0.90834, 0.01566, 0.0, 0.02840, 0.13383, 0.83777,
        0.0, 0.0, 0.0, 0.0, 1.0,
    ]);
    aces_to_srgb.set_src("ACES2065-1");
    aces_to_srgb.set_dst("sRGB");
    config
        .add_transform(&aces_to_srgb)
        .map_err(|e| LogConvertError::Ocio(format!("Failed to add ACES->sRGB: {}", e)))?;

    // ACES2065-1 -> Rec.709 (simplified)
    let mut aces_to_rec709 = Transform::new(ocio::TransformType::Matrix);
    aces_to_rec709.set_direction(TransformDirection::Forward);
    aces_to_rec709.set_matrix(&[
        0.59719, 0.35458, 0.04823, 0.0, 0.07600, 0.90834, 0.01566, 0.0, 0.02840, 0.13383, 0.83777,
        0.0, 0.0, 0.0, 0.0, 1.0,
    ]);
    aces_to_rec709.set_src("ACES2065-1");
    aces_to_rec709.set_dst("Rec.709");
    config
        .add_transform(&aces_to_rec709)
        .map_err(|e| LogConvertError::Ocio(format!("Failed to add ACES->Rec.709: {}", e)))?;

    // Utility - Raw -> ACES2065-1 (identity - assumes input is already AP0)
    let mut raw_to_aces = Transform::new(ocio::TransformType::Matrix);
    raw_to_aces.set_direction(TransformDirection::Forward);
    raw_to_aces.set_matrix(&[
        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ]);
    raw_to_aces.set_src("Utility - Raw");
    raw_to_aces.set_dst("ACES2065-1");
    config
        .add_transform(&raw_to_aces)
        .map_err(|e| LogConvertError::Ocio(format!("Failed to add Raw->ACES: {}", e)))?;

    // ========================================================================
    // Set default roles
    // ========================================================================
    config
        .set_role(ocio::Role::SceneLinear, "ACES2065-1")
        .map_err(|e| LogConvertError::Ocio(format!("Failed to set scene_linear role: {}", e)))?;
    config
        .set_role(ocio::Role::CompositingLog, "ACEScg")
        .map_err(|e| LogConvertError::Ocio(format!("Failed to set compositing_log role: {}", e)))?;
    config
        .set_role(ocio::Role::Data, "Utility - Raw")
        .map_err(|e| LogConvertError::Ocio(format!("Failed to set data role: {}", e)))?;
    config
        .set_role(ocio::Role::Default, "ACES2065-1")
        .map_err(|e| LogConvertError::Ocio(format!("Failed to set default role: {}", e)))?;

    Ok(config)
}

/// Apply OCIO processor to input data
fn apply_processor(input: &[f32], processor: &ocio::Processor) -> Result<Vec<f32>> {
    if input.len() % 3 != 0 {
        return Err(LogConvertError::Ocio(
            "Input must be multiple of 3 (RGB)".to_string(),
        ));
    }

    // OCIO processor expects a flat array
    let mut cpu_processor = processor
        .get_cpu_processor()
        .map_err(|e| LogConvertError::Ocio(format!("Failed to get CPU processor: {}", e)))?;

    let mut buffer = input.to_vec();
    cpu_processor
        .apply(&mut buffer)
        .map_err(|e| LogConvertError::Ocio(format!("OCIO apply failed: {}", e)))?;

    Ok(buffer)
}

/// Build OCIO config for ACES workflow
pub fn build_aces_config(version: crate::color::AcesVersion) -> Result<ocio::Config> {
    let config_name = match version {
        crate::color::AcesVersion::Aces10 => "aces_1.0",
        crate::color::AcesVersion::Aces11 => "aces_1.1",
        crate::color::AcesVersion::Aces12 => "aces_1.2",
        crate::color::AcesVersion::Aces13 => "aces_1.3",
    };

    load_aces_config(config_name)
}

/// Get available IDT (Input Device Transform) names from config
/// Uses OCIO color space roles and categories for more reliable detection
pub fn get_available_idts(config: &ocio::Config) -> Vec<String> {
    let mut idts = Vec::new();
    for cs in config.get_color_spaces() {
        let name = cs.get_name();
        let family = cs.get_family();
        // Check for camera/input roles or families
        if family == "camera"
            || family == "input"
            || name.contains("IDT")
            || name.contains("Camera")
            || name.contains("Input")
            || name.contains("Log")
        {
            idts.push(name.to_string());
        }
    }
    // Also check for scene_linear role as potential IDT source
    if let Ok(role_name) = config.get_role(ocio::Role::SceneLinear) {
        if !idts.iter().any(|s| s == &role_name) {
            idts.push(role_name.to_string());
        }
    }
    idts
}

/// Get available ODT (Output Device Transform) names from config
/// Uses OCIO color space roles and categories for more reliable detection
pub fn get_available_odts(config: &ocio::Config) -> Vec<String> {
    let mut odts = Vec::new();
    for cs in config.get_color_spaces() {
        let name = cs.get_name();
        let family = cs.get_family();
        // Check for display/output roles or families
        if family == "display"
            || family == "output"
            || name.contains("ODT")
            || name.contains("Display")
            || name.contains("Output")
            || name.contains("sRGB")
            || name.contains("Rec.")
            || name.contains("P3")
        {
            odts.push(name.to_string());
        }
    }
    // Also check for reference roles
    for role in [ocio::Role::Reference, ocio::Role::Default] {
        if let Ok(role_name) = config.get_role(role) {
            if !odts.iter().any(|s| s == &role_name) {
                odts.push(role_name.to_string());
            }
        }
    }
    odts
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::{AcesVersion, ColorConfig, CurveParams, LogFormat};

    #[test]
    fn test_apply_custom_transform_identity() {
        let input = vec![0.18, 0.18, 0.18, 0.5, 0.5, 0.5];
        let config = ColorConfig::Custom {
            matrix: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            curve: CurveParams {
                log_format: LogFormat::Linear,
                coefficients: None,
            },
        };

        let output = apply_custom_transform(&input, &config.matrix, &config.curve).unwrap();

        // With identity matrix and Linear curve, output should equal input
        assert_eq!(output.len(), input.len());
        for (i, &val) in input.iter().enumerate() {
            assert!((output[i] - val).abs() < 0.001);
        }
    }

    #[test]
    fn test_apply_custom_transform_matrix() {
        let input = vec![1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let config = ColorConfig::Custom {
            matrix: [[0.5, 0.0, 0.0], [0.0, 0.5, 0.0], [0.0, 0.0, 0.5]],
            curve: CurveParams {
                log_format: LogFormat::Linear,
                coefficients: None,
            },
        };

        let output = apply_custom_transform(&input, &config.matrix, &config.curve).unwrap();

        // Matrix scales by 0.5
        assert!((output[0] - 0.5).abs() < 0.001);
        assert!((output[4] - 0.5).abs() < 0.001);
        assert!((output[8] - 0.5).abs() < 0.001);
    }

    #[test]
    fn test_apply_ocio_transform_custom() {
        let input = vec![0.18, 0.18, 0.18];
        let config = ColorConfig::Custom {
            matrix: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            curve: CurveParams {
                log_format: LogFormat::SLog3,
                coefficients: None,
            },
        };

        let output = apply_ocio_transform(&input, &config).unwrap();

        // Should apply S-Log3 to linear conversion
        assert_eq!(output.len(), 3);
        // S-Log3 0.18 -> linear ~0.413
        assert!((output[0] - 0.413).abs() < 0.02);
    }
}
