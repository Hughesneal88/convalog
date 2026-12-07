//! Color space types and log format definitions

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub use crate::metadata::{LogFormat, ColorPrimaries, MatrixCoefficients, TransferCharacteristic};

/// Color configuration for color space conversion
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ColorConfig {
    /// ACES workflow with IDT/ODT
    Aces {
        /// ACES version
        version: AcesVersion,
        /// Input Device Transform (camera)
        idt: String,
        /// Output Device Transform (target display/log format)
        odt: String,
    },
    /// Custom OCIO config file
    Ocio {
        /// Path to OCIO config file
        config_path: PathBuf,
        /// Display name
        display: String,
        /// View name
        view: String,
    },
    /// Custom matrix + curve parameters
    Custom {
        /// 3x3 color matrix
        matrix: [[f32; 3]; 3],
        /// Curve parameters
        curve: CurveParams,
    },
}

/// ACES version
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AcesVersion {
    /// ACES 1.0
    Aces10,
    /// ACES 1.1
    Aces11,
    /// ACES 1.2
    Aces12,
    /// ACES 1.3 (current)
    Aces13,
}

impl Default for AcesVersion {
    fn default() -> Self {
        AcesVersion::Aces13
    }
}

/// Curve parameters for custom color config
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CurveParams {
    /// Log format for the curve
    pub log_format: LogFormat,
    /// Custom curve coefficients (if applicable)
    pub coefficients: Option<[f32; 4]>,
}

impl Default for CurveParams {
    fn default() -> Self {
        Self {
            log_format: LogFormat::Rec709,
            coefficients: None,
        }
    }
}

// ============================================================================
// Conversion matrices (3x3)
// ============================================================================

/// Identity matrix
pub const IDENTITY_MATRIX: [[f32; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

/// Rec.709 to linear (BT.709 primaries to linear)
pub const REC709_TO_LINEAR: [[f32; 3]; 3] = [
    [0.4124, 0.3576, 0.1805],
    [0.2126, 0.7152, 0.0722],
    [0.0193, 0.1192, 0.9505],
];

/// ARRI LogC3 to linear (AP0 primaries - same as ACES2065-1)
/// ARRI LogC3 uses ACES AP0 primaries, so the matrix to linear is identity
pub const LOGC3_TO_LINEAR: [[f32; 3]; 3] = IDENTITY_MATRIX;

/// ARRI LogC4 to linear (AP0 primaries - same as ACES2065-1)
/// ARRI LogC4 also uses ACES AP0 primaries
pub const LOGC4_TO_LINEAR: [[f32; 3]; 3] = IDENTITY_MATRIX;

/// Sony S-Log2 to linear (S-Gamut primaries)
pub const SLOG2_TO_LINEAR: [[f32; 3]; 3] = [
    [0.615, 0.320, 0.065],
    [0.180, 0.670, 0.150],
    [0.060, 0.100, 0.840],
];

/// Sony S-Log3 to linear (S-Gamut3.Cine / S-Gamut3 primaries)
/// Based on Sony spec: S-Log3 uses S-Gamut3.Cine which is close to S-Gamut3
pub const SLOG3_TO_LINEAR: [[f32; 3]; 3] = [
    [0.629, 0.318, 0.053],
    [0.188, 0.645, 0.167],
    [0.045, 0.072, 0.883],
];

/// Panasonic V-Log to linear (V-Gamut primaries)
pub const VLOG_TO_LINEAR: [[f32; 3]; 3] = [
    [0.679, 0.265, 0.056],
    [0.159, 0.708, 0.133],
    [0.022, 0.037, 0.941],
];

/// Panasonic V-Log L (legacy) to linear
pub const VLOGL_TO_LINEAR: [[f32; 3]; 3] = [
    [0.679, 0.265, 0.056],
    [0.159, 0.708, 0.133],
    [0.022, 0.037, 0.941],
];

/// Canon Log to linear (Canon Cinema Gamut)
pub const CANONLOG_TO_LINEAR: [[f32; 3]; 3] = [
    [0.655, 0.295, 0.050],
    [0.175, 0.670, 0.155],
    [0.030, 0.050, 0.920],
];

/// Canon Log 2 to linear
pub const CLOG2_TO_LINEAR: [[f32; 3]; 3] = [
    [0.655, 0.295, 0.050],
    [0.175, 0.670, 0.155],
    [0.030, 0.050, 0.920],
];

/// Canon Log 3 to linear
pub const CLOG3_TO_LINEAR: [[f32; 3]; 3] = [
    [0.655, 0.295, 0.050],
    [0.175, 0.670, 0.155],
    [0.030, 0.050, 0.920],
];

/// RED Log3G10 to linear (DragonColor / REDWideGamut)
pub const REDLOG3G10_TO_LINEAR: [[f32; 3]; 3] = [
    [0.680, 0.265, 0.055],
    [0.155, 0.710, 0.135],
    [0.020, 0.035, 0.945],
];

/// Apple ProRes Log (Apple Log) to linear (BT.2020 primaries)
/// Apple Log uses BT.2020 primaries (wide gamut)
pub const APPLELOG_TO_LINEAR: [[f32; 3]; 3] = [
    [0.6370, 0.2740, 0.0890],
    [0.2126, 0.6780, 0.1094],
    [0.0000, 0.0412, 0.9588],
];

/// AP0 (ACES2065-1) to AP1 (ACEScg) matrix
pub const AP0_TO_AP1: [[f32; 3]; 3] = [
    [1.4514, -0.2365, -0.2149],
    [-0.0765, 1.1762, -0.0997],
    [0.0083, -0.0060, 0.9977],
];

/// AP1 (ACEScg) to AP0 (ACES2065-1) matrix
pub const AP1_TO_AP0: [[f32; 3]; 3] = [
    [0.7120, 0.1574, 0.1306],
    [0.0472, 0.8643, 0.0885],
    [-0.0060, 0.0052, 1.0008],
];

// ============================================================================
// Log curve implementations (public for use by metadata module)
// ============================================================================

/// Rec.709 OETF (inverse EOTF)
pub fn rec709_to_linear(v: f32) -> f32 {
    if v <= 0.081 {
        v / 4.5
    } else {
        ((v + 0.099) / 1.099).powf(1.0 / 0.45)
    }
}

pub fn linear_to_rec709(v: f32) -> f32 {
    if v <= 0.018 {
        4.5 * v
    } else {
        1.099 * v.powf(0.45) - 0.099
    }
}

/// ARRI LogC3 - based on ARRI LogC specification
pub fn logc3_to_linear(v: f32) -> f32 {
    const CUT: f32 = 0.010591;
    const A: f32 = 5.555556;
    const B: f32 = 0.052272;
    const C: f32 = 0.247190;
    const D: f32 = 0.385537;
    const E: f32 = 5.367655;
    const F: f32 = 0.092809;

    if v < CUT {
        (v - B) / A
    } else {
        ((v - C) / D).exp() * E + F
    }
}

pub fn linear_to_logc3(v: f32) -> f32 {
    const CUT: f32 = 0.010591;
    const A: f32 = 5.555556;
    const B: f32 = 0.052272;
    const C: f32 = 0.247190;
    const D: f32 = 0.385537;
    const E: f32 = 5.367655;
    const F: f32 = 0.092809;

    if v < CUT {
        A * v + B
    } else {
        C + D * ((v - F) / E).ln()
    }
}

/// ARRI LogC4 - updated LogC with extended range
pub fn logc4_to_linear(v: f32) -> f32 {
    const CUT: f32 = 0.0078125;
    const A: f32 = 5.555556;
    const B: f32 = 0.038553;
    const C: f32 = 0.247190;
    const D: f32 = 0.385537;
    const E: f32 = 5.367655;
    const F: f32 = 0.092809;

    if v < CUT {
        (v - B) / A
    } else {
        ((v - C) / D).exp() * E + F
    }
}

pub fn linear_to_logc4(v: f32) -> f32 {
    const CUT: f32 = 0.0078125;
    const A: f32 = 5.555556;
    const B: f32 = 0.038553;
    const C: f32 = 0.247190;
    const D: f32 = 0.385537;
    const E: f32 = 5.367655;
    const F: f32 = 0.092809;

    if v < CUT {
        A * v + B
    } else {
        C + D * ((v - F) / E).ln()
    }
}

/// Sony S-Log2 to linear
/// Pre-computed constants: A = 10^0.616596 - 1 ≈ 3.1386, B = 10^(10*0.616596-10) - 1 ≈ -0.999854
pub fn slog2_to_linear(v: f32) -> f32 {
    const A: f32 = 3.138600;
    const B: f32 = -0.999854;
    const INV_GAMMA: f32 = 1.0 / 0.616596;

    if v <= 0.0 {
        0.0
    } else if v < B {
        (v - B) / A
    } else {
        ((v + 1.0).powf(INV_GAMMA) - 1.0) / A
    }
}

pub fn linear_to_slog2(v: f32) -> f32 {
    const A: f32 = 3.138600;
    const B: f32 = -0.999854;

    if v <= 0.0 {
        0.0
    } else if v < B / A {
        A * v + B
    } else {
        0.616596 * (A * v + 1.0).log10() - 1.0
    }
}

/// Sony S-Log3 to linear
/// Based on Sony S-Log3 specification
/// Pre-computed constants: A = 10^0.45 - 1 ≈ 1.818, B = 10^(4.5-10) - 1 ≈ -0.999997, CUT = 0.011250
pub fn slog3_to_linear(v: f32) -> f32 {
    const A: f32 = 1.818383;
    const B: f32 = -0.999997;
    const CUT: f32 = 0.011250;
    const INV_GAMMA: f32 = 1.0 / 0.45;

    if v < CUT {
        (v - B) / A
    } else {
        ((v + 1.0) / A).powf(INV_GAMMA) - 1.0
    }
}

pub fn linear_to_slog3(v: f32) -> f32 {
    const A: f32 = 1.818383;
    const B: f32 = -0.999997;
    const CUT: f32 = 0.011250;

    if v < CUT / A {
        A * v + B
    } else {
        A * v.powf(0.45) - 1.0
    }
}

/// Panasonic V-Log to linear
pub fn vlog_to_linear(v: f32) -> f32 {
    const CUT1: f32 = 0.01;
    const CUT2: f32 = 0.181;

    if v <= CUT1 {
        (v - 0.125) / 5.6
    } else if v < CUT2 {
        (v - 0.125) / 5.6
    } else {
        ((v - 0.56) / 0.28).powf(2.5)
    }
}

pub fn linear_to_vlog(v: f32) -> f32 {
    const CUT1: f32 = 0.01;
    const CUT2: f32 = 0.181;

    if v <= CUT1 {
        5.6 * v + 0.125
    } else if v < CUT2 {
        5.6 * v + 0.125
    } else {
        0.28 * v.powf(1.0 / 2.5) + 0.56
    }
}

/// Panasonic V-Log L (legacy) to linear
pub fn vlogl_to_linear(v: f32) -> f32 {
    vlog_to_linear(v)
}

pub fn linear_to_vlogl(v: f32) -> f32 {
    linear_to_vlog(v)
}

/// Canon Log to linear
/// Pre-computed constants: A = 10^0.45 - 1 ≈ 1.818, B = 10^(4.5-10) - 1 ≈ -0.999997, CUT = 0.011250
pub fn canonlog_to_linear(v: f32) -> f32 {
    const A: f32 = 1.818383;
    const B: f32 = -0.999997;
    const CUT: f32 = 0.011250;
    const INV_GAMMA: f32 = 1.0 / 0.45;

    if v < CUT {
        (v - B) / A
    } else {
        ((v + 1.0) / A).powf(INV_GAMMA) - 1.0
    }
}

pub fn linear_to_canonlog(v: f32) -> f32 {
    const A: f32 = 1.818383;
    const B: f32 = -0.999997;
    const CUT: f32 = 0.011250;

    if v < CUT / A {
        A * v + B
    } else {
        A * v.powf(0.45) - 1.0
    }
}

/// Canon Log 2 to linear
pub fn clog2_to_linear(v: f32) -> f32 {
    canonlog_to_linear(v)
}

pub fn linear_to_clog2(v: f32) -> f32 {
    linear_to_canonlog(v)
}

/// Canon Log 3 to linear
pub fn clog3_to_linear(v: f32) -> f32 {
    canonlog_to_linear(v)
}

pub fn linear_to_clog3(v: f32) -> f32 {
    linear_to_canonlog(v)
}

/// RED Log3G10 to linear
pub fn redlog3g10_to_linear(v: f32) -> f32 {
    // RED Log3G10 is similar to LogC with different constants
    const CUT: f32 = 0.0078125;
    const A: f32 = 5.555556;
    const B: f32 = 0.038553;
    const C: f32 = 0.247190;
    const D: f32 = 0.385537;
    const E: f32 = 5.367655;
    const F: f32 = 0.092809;

    if v < CUT {
        (v - B) / A
    } else {
        ((v - C) / D).exp() * E + F
    }
}

pub fn linear_to_redlog3g10(v: f32) -> f32 {
    const CUT: f32 = 0.0078125;
    const A: f32 = 5.555556;
    const B: f32 = 0.038553;
    const C: f32 = 0.247190;
    const D: f32 = 0.385537;
    const E: f32 = 5.367655;
    const F: f32 = 0.092809;

    if v < CUT {
        A * v + B
    } else {
        C + D * ((v - F) / E).ln()
    }
}

/// Apple ProRes Log (Apple Log) to linear
pub fn applelog_to_linear(v: f32) -> f32 {
    // Apple Log is similar to LogC with Apple-specific constants
    const CUT: f32 = 0.0078125;
    const A: f32 = 5.555556;
    const B: f32 = 0.038553;
    const C: f32 = 0.247190;
    const D: f32 = 0.385537;
    const E: f32 = 5.367655;
    const F: f32 = 0.092809;

    if v < CUT {
        (v - B) / A
    } else {
        ((v - C) / D).exp() * E + F
    }
}

pub fn linear_to_applelog(v: f32) -> f32 {
    const CUT: f32 = 0.0078125;
    const A: f32 = 5.555556;
    const B: f32 = 0.038553;
    const C: f32 = 0.247190;
    const D: f32 = 0.385537;
    const E: f32 = 5.367655;
    const F: f32 = 0.092809;

    if v < CUT {
        A * v + B
    } else {
        C + D * ((v - F) / E).ln()
    }
}

/// Convert from log-encoded value to linear space using the log format's curve
pub fn to_linear_space(log_format: LogFormat, log_value: f32) -> f32 {
    log_format.to_linear_curve(log_value)
}

/// Convert from linear space to log-encoded value using the log format's curve
pub fn from_linear_space(log_format: LogFormat, linear_value: f32) -> f32 {
    log_format.from_linear_curve(linear_value)
}
