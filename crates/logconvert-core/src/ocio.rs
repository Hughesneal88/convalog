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
        ColorConfig::Aces { version, idt, odt } => {
            apply_aces_transform(input, *version, idt, odt)
        }
        ColorConfig::Ocio { config_path, display, view } => {
            apply_ocio_config_transform(input, config_path, display, view)
        }
        ColorConfig::Custom { matrix, curve } => {
            apply_custom_transform(input, matrix, curve)
        }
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
        return Err(LogConvertError::Ocio("Input must be multiple of 3 (RGB)".to_string()));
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
    // Try to load from OCIO environment variable or standard paths
    if let Ok(config_path) = std::env::var("OCIO") {
        return ocio::Config::from_file(&config_path)
            .map_err(|e| LogConvertError::Ocio(format!("Failed to load OCIO config from OCIO env: {}", e)));
    }

    // Try common ACES config locations
    let common_paths = [
        format!("/usr/share/ocio/{}.ocio", config_name),
        format!("/usr/local/share/ocio/{}.ocio", config_name),
        format!("C:/OpenColorIO/{}.ocio", config_name),
        format!("{}/.config/ocio/{}.ocio", std::env::var("HOME").unwrap_or_default(), config_name),
    ];

    for path in &common_paths {
        if Path::new(path).exists() {
            return ocio::Config::from_file(path)
                .map_err(|e| LogConvertError::Ocio(format!("Failed to load OCIO config from {}: {}", path, e)));
        }
    }

    // If no config found, create a minimal built-in ACES-like config
    create_minimal_aces_config()
}

/// Create a minimal built-in ACES-like OCIO config for testing/fallback
fn create_minimal_aces_config() -> Result<ocio::Config> {
    // Create a basic config programmatically
    // This is a simplified version - in production you'd want the full ACES config
    let mut config = ocio::Config::new();

    // Add basic color spaces
    // Note: This is a minimal implementation. For full ACES support,
    // the actual ACES OCIO config files should be installed.

    Ok(config)
}

/// Apply OCIO processor to input data
fn apply_processor(input: &[f32], processor: &ocio::Processor) -> Result<Vec<f32>> {
    if input.len() % 3 != 0 {
        return Err(LogConvertError::Ocio("Input must be multiple of 3 (RGB)".to_string()));
    }

    let mut output = Vec::with_capacity(input.len());
    let num_pixels = input.len() / 3;

    // OCIO processor expects a flat array
    let mut cpu_processor = processor
        .get_cpu_processor()
        .map_err(|e| LogConvertError::Ocio(format!("Failed to get CPU processor: {}", e)))?;

    // Process in chunks for large images
    let chunk_size = 1024; // Process 1024 pixels at a time
    for i in (0..num_pixels).step_by(chunk_size) {
        let end = std::cmp::min(i + chunk_size, num_pixels);
        let pixel_count = end - i;

        let mut buffer = vec![0.0f32; pixel_count * 3];

        // Copy input to buffer
        for (j, chunk) in input[i * 3..end * 3].chunks_exact(3).enumerate() {
            buffer[j * 3] = chunk[0];
            buffer[j * 3 + 1] = chunk[1];
            buffer[j * 3 + 2] = chunk[2];
        }

        // Apply processor
        cpu_processor
            .apply(&mut buffer)
            .map_err(|e| LogConvertError::Ocio(format!("OCIO apply failed: {}", e)))?;

        output.extend_from_slice(&buffer);
    }

    Ok(output)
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
pub fn get_available_idts(config: &ocio::Config) -> Vec<String> {
    let mut idts = Vec::new();
    for cs in config.get_color_spaces() {
        let name = cs.get_name();
        if name.contains("IDT") || name.contains("Input") || name.contains("Camera") {
            idts.push(name.to_string());
        }
    }
    idts
}

/// Get available ODT (Output Device Transform) names from config
pub fn get_available_odts(config: &ocio::Config) -> Vec<String> {
    let mut odts = Vec::new();
    for cs in config.get_color_spaces() {
        let name = cs.get_name();
        if name.contains("ODT") || name.contains("Output") || name.contains("Display") {
            odts.push(name.to_string());
        }
    }
    odts
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::{ColorConfig, CurveParams, LogFormat, AcesVersion};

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
            matrix: [
                [0.5, 0.0, 0.0],
                [0.0, 0.5, 0.0],
                [0.0, 0.0, 0.5],
            ],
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