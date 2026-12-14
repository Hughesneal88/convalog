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
                size = parts[1]
                    .parse()
                    .map_err(|e| LogConvertError::Lut(format!("Invalid LUT_3D_SIZE: {}", e)))?;
                if size == 0 {
                    return Err(LogConvertError::Lut("LUT_3D_SIZE must be > 0".to_string()));
                }
            }
            "LUT_1D_SIZE" => {
                return Err(LogConvertError::Lut(
                    "1D LUT not supported in .cube parser, use parse_cube_1d".to_string(),
                ));
            }
            "DOMAIN_MIN" => {
                if parts.len() >= 4 {
                    domain_min[0] = parts[1].parse().map_err(|e| {
                        LogConvertError::Lut(format!("Invalid DOMAIN_MIN R: {}", e))
                    })?;
                    domain_min[1] = parts[2].parse().map_err(|e| {
                        LogConvertError::Lut(format!("Invalid DOMAIN_MIN G: {}", e))
                    })?;
                    domain_min[2] = parts[3].parse().map_err(|e| {
                        LogConvertError::Lut(format!("Invalid DOMAIN_MIN B: {}", e))
                    })?;
                } else {
                    return Err(LogConvertError::Lut(
                        "DOMAIN_MIN requires 3 values".to_string(),
                    ));
                }
            }
            "DOMAIN_MAX" => {
                if parts.len() >= 4 {
                    domain_max[0] = parts[1].parse().map_err(|e| {
                        LogConvertError::Lut(format!("Invalid DOMAIN_MAX R: {}", e))
                    })?;
                    domain_max[1] = parts[2].parse().map_err(|e| {
                        LogConvertError::Lut(format!("Invalid DOMAIN_MAX G: {}", e))
                    })?;
                    domain_max[2] = parts[3].parse().map_err(|e| {
                        LogConvertError::Lut(format!("Invalid DOMAIN_MAX B: {}", e))
                    })?;
                } else {
                    return Err(LogConvertError::Lut(
                        "DOMAIN_MAX requires 3 values".to_string(),
                    ));
                }
            }
            "TITLE" => {
                // Ignore title for now
            }
            "LUT_3D_INPUT_RANGE" => {
                if parts.len() >= 4 {
                    // Input range is typically two values: min max (or min max for each channel)
                    // For simplicity, we'll use the first two values for domain_min[0] and domain_max[0]
                    // but the spec says it can be 6 values (min/max per channel)
                    if parts.len() >= 7 {
                        // Full per-channel input range
                        domain_min[0] = parts[1].parse().map_err(|e| {
                            LogConvertError::Lut(format!("Invalid INPUT_RANGE R min: {}", e))
                        })?;
                        domain_max[0] = parts[2].parse().map_err(|e| {
                            LogConvertError::Lut(format!("Invalid INPUT_RANGE R max: {}", e))
                        })?;
                        domain_min[1] = parts[3].parse().map_err(|e| {
                            LogConvertError::Lut(format!("Invalid INPUT_RANGE G min: {}", e))
                        })?;
                        domain_max[1] = parts[4].parse().map_err(|e| {
                            LogConvertError::Lut(format!("Invalid INPUT_RANGE G max: {}", e))
                        })?;
                        domain_min[2] = parts[5].parse().map_err(|e| {
                            LogConvertError::Lut(format!("Invalid INPUT_RANGE B min: {}", e))
                        })?;
                        domain_max[2] = parts[6].parse().map_err(|e| {
                            LogConvertError::Lut(format!("Invalid INPUT_RANGE B max: {}", e))
                        })?;
                    } else if parts.len() >= 3 {
                        // Global input range applied to all channels
                        let min_val = parts[1].parse().map_err(|e| {
                            LogConvertError::Lut(format!("Invalid INPUT_RANGE min: {}", e))
                        })?;
                        let max_val = parts[2].parse().map_err(|e| {
                            LogConvertError::Lut(format!("Invalid INPUT_RANGE max: {}", e))
                        })?;
                        domain_min = [min_val, min_val, min_val];
                        domain_max = [max_val, max_val, max_val];
                    }
                }
            }
            "LUT_3D_OUTPUT_RANGE" => {
                if parts.len() >= 4 {
                    // Similar to input range but for output
                    if parts.len() >= 7 {
                        // We could store output range separately if needed
                    }
                }
            }
            _ => {
                // Data line - three float values
                if parts.len() >= 3 {
                    let r = parts[0]
                        .parse()
                        .map_err(|e| LogConvertError::Lut(format!("Invalid R value: {}", e)))?;
                    let g = parts[1]
                        .parse()
                        .map_err(|e| LogConvertError::Lut(format!("Invalid G value: {}", e)))?;
                    let b = parts[2]
                        .parse()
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
        return Err(LogConvertError::Lut(format!(
            "Data size mismatch: expected {} values, got {}",
            expected,
            values.len()
        )));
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
                size = parts[1]
                    .parse()
                    .map_err(|e| LogConvertError::Lut(format!("Invalid LUT_1D_SIZE: {}", e)))?;
            }
            "DOMAIN_MIN" => {
                if parts.len() >= 2 {
                    domain_min[0] = parts[1]
                        .parse()
                        .map_err(|e| LogConvertError::Lut(format!("Invalid DOMAIN_MIN: {}", e)))?;
                } else {
                    return Err(LogConvertError::Lut(
                        "DOMAIN_MIN requires 1 value".to_string(),
                    ));
                }
            }
            "DOMAIN_MAX" => {
                if parts.len() >= 2 {
                    domain_max[0] = parts[1]
                        .parse()
                        .map_err(|e| LogConvertError::Lut(format!("Invalid DOMAIN_MAX: {}", e)))?;
                } else {
                    return Err(LogConvertError::Lut(
                        "DOMAIN_MAX requires 1 value".to_string(),
                    ));
                }
            }
            _ => {
                // Data line - single float value
                if parts.len() >= 1 {
                    let v = parts[0]
                        .parse()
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
        return Err(LogConvertError::Lut(format!(
            "Data size mismatch: expected {} values, got {}",
            size,
            values.len()
        )));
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

    // Read header - first non-comment line should be the size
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
        return Err(LogConvertError::Lut(
            "Missing size in .3dl file".to_string(),
        ));
    }

    let mut values = Vec::new();

    // Check for 1D shaper lines (optional)
    // Lustre .3dl format: after size, there may be 1D shaper LUTs
    // Each shaper has its own size line followed by that many single values
    // We'll skip them for now but count lines to get to the 3D data
    let mut in_shapers = true;

    // If the next lines after size have single values, they're likely shapers
    // We'll check if the first non-comment line has 1 or 3 values
    let mut temp_lines = lines.by_ref();
    let mut first_data_line = None;
    for line in temp_lines.by_ref() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with("//") {
            continue;
        }
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() == 1 {
            // This looks like a shaper data line (single value)
            in_shapers = true;
            break;
        } else if parts.len() >= 3 {
            // This looks like 3D data
            in_shapers = false;
            first_data_line = Some(line.to_string());
            break;
        }
    }

    // If we're in shapers, skip them
    if in_shapers {
        // Skip all shaper data - we don't parse shapers yet
        // Shaper format: size line, then size single values, repeated for each shaper
        // For now, just skip lines until we find 3-value lines
        for line in lines.by_ref() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with("//") {
                continue;
            }
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 3 {
                // Found 3D data, process this line
                let r = parts[0]
                    .parse()
                    .map_err(|e| LogConvertError::Lut(format!("Invalid R value: {}", e)))?;
                let g = parts[1]
                    .parse()
                    .map_err(|e| LogConvertError::Lut(format!("Invalid G value: {}", e)))?;
                let b = parts[2]
                    .parse()
                    .map_err(|e| LogConvertError::Lut(format!("Invalid B value: {}", e)))?;
                values.push([r, g, b]);
                break;
            }
        }
    } else if let Some(line) = first_data_line {
        // Process the first data line we found
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() >= 3 {
            let r = parts[0]
                .parse()
                .map_err(|e| LogConvertError::Lut(format!("Invalid R value: {}", e)))?;
            let g = parts[1]
                .parse()
                .map_err(|e| LogConvertError::Lut(format!("Invalid G value: {}", e)))?;
            let b = parts[2]
                .parse()
                .map_err(|e| LogConvertError::Lut(format!("Invalid B value: {}", e)))?;
            values.push([r, g, b]);
        }
    }

    // Process remaining 3D data lines
    for line in lines {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with("//") {
            continue;
        }

        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() >= 3 {
            let r = parts[0]
                .parse()
                .map_err(|e| LogConvertError::Lut(format!("Invalid R value: {}", e)))?;
            let g = parts[1]
                .parse()
                .map_err(|e| LogConvertError::Lut(format!("Invalid G value: {}", e)))?;
            let b = parts[2]
                .parse()
                .map_err(|e| LogConvertError::Lut(format!("Invalid B value: {}", e)))?;
            values.push([r, g, b]);
        }
    }

    let expected = (size * size * size) as usize;
    if values.len() != expected {
        return Err(LogConvertError::Lut(format!(
            "3DL data size mismatch: expected {} values, got {}",
            expected,
            values.len()
        )));
    }

    Ok(Lut3D::new(size, values, domain_min, domain_max))
}

/// Parse .look format (Sony format)
/// Note: Sony .look format is a binary format, not text-based like .cube.
/// This is a placeholder implementation - full binary parsing requires
/// understanding the proprietary Sony format specification.
pub fn parse_look(data: &[u8]) -> Result<Lut3D> {
    // Check if it might be a text-based format (some .look files are text)
    if let Ok(text) = std::str::from_utf8(data) {
        // Try to parse as .cube format if it looks like text
        if text.contains("LUT_3D_SIZE") || text.contains("LUT_1D_SIZE") {
            return parse_cube(data);
        }
    }

    // Binary .look format - not yet implemented
    Err(LogConvertError::Lut(
        "Sony .look format parsing not yet implemented. Binary format requires proprietary specification.".to_string()
    ))
}

/// Export LUT3D to .cube format
pub fn to_cube(lut: &Lut3D) -> String {
    let mut output = String::new();

    output.push_str("# Generated by LogConvert\n");
    output.push_str(&format!("LUT_3D_SIZE {}\n", lut.size));
    output.push_str(&format!(
        "DOMAIN_MIN {} {} {}\n",
        lut.domain_min[0], lut.domain_min[1], lut.domain_min[2]
    ));
    output.push_str(&format!(
        "DOMAIN_MAX {} {} {}\n",
        lut.domain_max[0], lut.domain_max[1], lut.domain_max[2]
    ));

    for (_i, &[r, g, b]) in lut.data.iter().enumerate() {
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
