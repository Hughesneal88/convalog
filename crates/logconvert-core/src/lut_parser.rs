//! LUT file format parsers (.cube, .3dl, .look)

use crate::error::{LogConvertError, Result};
use crate::lut::{Lut1D, Lut3D};

/// Parse .cube format (Irida/Resolve format)
pub fn parse_cube(data: &[u8]) -> Result<Lut3D> {
    let text = std::str::from_utf8(data)
        .map_err(|e| LogConvertError::Lut(format!("Invalid UTF-8 in .cube file: {}", e)))?;

    let mut size = 0u32;
    let mut domain_min = [0.0f32, 0.0, 0.0];
    let mut domain_max = [1.0f32, 1.0, 1.0];
    let mut values = Vec::new();
    let mut data_started = false;

    for line in text.lines() {
        let line = line.trim();

        // Skip comments and empty lines
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.is_empty() {
            continue;
        }

        match parts[0].to_uppercase().as_str() {
            "LUT_3D_SIZE" => {
                size = parts[1].parse()
                    .map_err(|e| LogConvertError::Lut(format!("Invalid LUT_3D_SIZE: {}", e)))?;
                if size == 0 {
                    return Err(LogConvertError::Lut("LUT_3D_SIZE must be > 0".to_string()));
                }
            }
            "LUT_1D_SIZE" => {
                return Err(LogConvertError::Lut("1D LUT not supported in .cube parser, use parse_cube_1d".to_string()));
            }
            "DOMAIN_MIN" => {
                if parts.len() >= 4 {
                    domain_min[0] = parts[1].parse().unwrap_or(0.0);
                    domain_min[1] = parts[2].parse().unwrap_or(0.0);
                    domain_min[2] = parts[3].parse().unwrap_or(0.0);
                }
            }
            "DOMAIN_MAX" => {
                if parts.len() >= 4 {
                    domain_max[0] = parts[1].parse().unwrap_or(1.0);
                    domain_max[1] = parts[2].parse().unwrap_or(1.0);
                    domain_max[2] = parts[3].parse().unwrap_or(1.0);
                }
            }
            "TITLE" | "LUT_3D_INPUT_RANGE" | "LUT_3D_OUTPUT_RANGE" => {
                // Ignore these metadata fields for now
            }
            _ => {
                // Data line - three float values
                if parts.len() >= 3 {
                    let r = parts[0].parse()
                        .map_err(|e| LogConvertError::Lut(format!("Invalid R value: {}", e)))?;
                    let g = parts[1].parse()
                        .map_err(|e| LogConvertError::Lut(format!("Invalid G value: {}", e)))?;
                    let b = parts[2].parse()
                        .map_err(|e| LogConvertError::Lut(format!("Invalid B value: {}", e)))?;
                    values.push([r, g, b]);
                    data_started = true;
                }
            }
        }
    }

    if size == 0 {
        return Err(LogConvertError::Lut("Missing LUT_3D_SIZE".to_string()));
    }

    let expected = (size * size * size) as usize;
    if values.len() != expected {
        return Err(LogConvertError::Lut(
            format!("Data size mismatch: expected {} values, got {}", expected, values.len())
        ));
    }

    Ok(Lut3D::new(size, values, domain_min, domain_max))
}

/// Parse .cube format for 1D LUT
pub fn parse_cube_1d(data: &[u8]) -> Result<Lut1D> {
    let text = std::str::from_utf8(data)
        .map_err(|e| LogConvertError::Lut(format!("Invalid UTF-8 in .cube file: {}", e)))?;

    let mut size = 0u32;
    let mut domain_min = [0.0f32];
    let mut domain_max = [1.0f32];
    let mut values = Vec::new();

    for line in text.lines() {
        let line = line.trim();

        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.is_empty() {
            continue;
        }

        match parts[0].to_uppercase().as_str() {
            "LUT_1D_SIZE" => {
                size = parts[1].parse()
                    .map_err(|e| LogConvertError::Lut(format!("Invalid LUT_1D_SIZE: {}", e)))?;
            }
            "DOMAIN_MIN" => {
                if parts.len() >= 2 {
                    domain_min[0] = parts[1].parse().unwrap_or(0.0);
                }
            }
            "DOMAIN_MAX" => {
                if parts.len() >= 2 {
                    domain_max[0] = parts[1].parse().unwrap_or(1.0);
                }
            }
            _ => {
                // Data line - single float value
                if parts.len() >= 1 {
                    let v = parts[0].parse()
                        .map_err(|e| LogConvertError::Lut(format!("Invalid value: {}", e)))?;
                    values.push(v);
                }
            }
        }
    }

    if size == 0 {
        return Err(LogConvertError::Lut("Missing LUT_1D_SIZE".to_string()));
    }

    if values.len() != size as usize {
        return Err(LogConvertError::Lut(
            format!("Data size mismatch: expected {} values, got {}", size, values.len())
        ));
    }

    Ok(Lut1D::new(size, values, domain_min, domain_max))
}

/// Parse .3dl format (Lustre format)
pub fn parse_3dl(data: &[u8]) -> Result<Lut3D> {
    let text = std::str::from_utf8(data)
        .map_err(|e| LogConvertError::Lut(format!("Invalid UTF-8 in .3dl file: {}", e)))?;

    let mut lines = text.lines().peekable();

    // Skip header lines until we find the size
    let mut size = 0u32;
    let mut domain_min = [0.0f32, 0.0, 0.0];
    let mut domain_max = [1.0f32, 1.0, 1.0];

    // Read header
    for line in lines.by_ref() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('#') || line.starts_with("//") {
            continue;
        }

        // First non-comment line should be the size
        if let Ok(s) = line.parse::<u32>() {
            size = s;
            break;
        }
    }

    if size == 0 {
        return Err(LogConvertError::Lut("Missing size in .3dl file".to_string()));
    }

    // Check for 1D shaper lines (optional)
    // Format: 3dlut\n<size>\n[1d_shaper_data...]\n[3d_data...]
    // For simplicity, we'll assume no 1D shapers for now

    let mut values = Vec::new();
    for line in lines {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with("//") {
            continue;
        }

        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() >= 3 {
            let r = parts[0].parse()
                .map_err(|e| LogConvertError::Lut(format!("Invalid R value: {}", e)))?;
            let g = parts[1].parse()
                .map_err(|e| LogConvertError::Lut(format!("Invalid G value: {}", e)))?;
            let b = parts[2].parse()
                .map_err(|e| LogConvertError::Lut(format!("Invalid B value: {}", e)))?;
            values.push([r, g, b]);
        }
    }

    let expected = (size * size * size) as usize;
    if values.len() != expected {
        return Err(LogConvertError::Lut(
            format!("3DL data size mismatch: expected {} values, got {}", expected, values.len())
        ));
    }

    Ok(Lut3D::new(size, values, domain_min, domain_max))
}

/// Parse .look format (Sony format) - basic support
pub fn parse_look(data: &[u8]) -> Result<Lut3D> {
    let text = std::str::from_utf8(data)
        .map_err(|e| LogConvertError::Lut(format!("Invalid UTF-8 in .look file: {}", e)))?;

    // .look format is similar to .cube but with different header
    // For now, try to parse as .cube
    parse_cube(data)
}

/// Export LUT3D to .cube format
pub fn to_cube(lut: &Lut3D) -> String {
    let mut output = String::new();

    output.push_str("# Generated by LogConvert\n");
    output.push_str(&format!("LUT_3D_SIZE {}\n", lut.size));
    output.push_str(&format!("DOMAIN_MIN {} {} {}\n", lut.domain_min[0], lut.domain_min[1], lut.domain_min[2]));
    output.push_str(&format!("DOMAIN_MAX {} {} {}\n", lut.domain_max[0], lut.domain_max[1], lut.domain_max[2]));

    for (i, &[r, g, b]) in lut.data.iter().enumerate() {
        output.push_str(&format!("{} {} {}\n", r, g, b));
    }

    output
}

/// Export LUT3D to .3dl format
pub fn to_3dl(lut: &Lut3D) -> String {
    let mut output = String::new();

    output.push_str("3dlut\n");
    output.push_str(&format!("{}\n", lut.size));

    for &[r, g, b] in &lut.data {
        output.push_str(&format!("{} {} {}\n", r, g, b));
    }

    output
}