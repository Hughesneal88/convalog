//! Video metadata types

use ffmpeg_next::Rational;
use serde::{Deserialize, Serialize};

/// Color primaries as defined by FFmpeg (AVColorPrimaries)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(i32)]
pub enum ColorPrimaries {
    /// BT.709
    Bt709 = 1,
    /// BT.470 System M (BT.601-6 525)
    Bt470m = 4,
    /// BT.470 System B,G (BT.601-6 625)
    Bt470bg = 5,
    /// SMPTE 170M
    Smpte170m = 6,
    /// SMPTE 240M
    Smpte240m = 7,
    /// Generic film
    Film = 8,
    /// BT.2020
    Bt2020 = 9,
    /// SMPTE 428
    Smpte428 = 10,
    /// SMPTE 431
    Smpte431 = 11,
    /// SMPTE 432
    Smpte432 = 12,
    /// EBU 3213
    Ebu3213 = 22,
    /// Unknown
    Unknown = 255,
}

impl From<i32> for ColorPrimaries {
    fn from(value: i32) -> Self {
        match value {
            1 => ColorPrimaries::Bt709,
            4 => ColorPrimaries::Bt470m,
            5 => ColorPrimaries::Bt470bg,
            6 => ColorPrimaries::Smpte170m,
            7 => ColorPrimaries::Smpte240m,
            8 => ColorPrimaries::Film,
            9 => ColorPrimaries::Bt2020,
            10 => ColorPrimaries::Smpte428,
            11 => ColorPrimaries::Smpte431,
            12 => ColorPrimaries::Smpte432,
            22 => ColorPrimaries::Ebu3213,
            _ => ColorPrimaries::Unknown,
        }
    }
}

/// Transfer characteristics as defined by FFmpeg (AVColorTransferCharacteristic)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(i32)]
pub enum TransferCharacteristic {
    /// BT.709
    Bt709 = 1,
    /// BT.470 System M (BT.601-6 525)
    Bt470m = 4,
    /// BT.470 System B,G (BT.601-6 625)
    Bt470bg = 5,
    /// SMPTE 170M
    Smpte170m = 6,
    /// SMPTE 240M
    Smpte240m = 7,
    /// Linear
    Linear = 8,
    /// Logarithmic (100:1)
    Log100 = 9,
    /// Logarithmic (316:1)
    Log316 = 10,
    /// IEC 61966-2-4
    Iec61966_2_4 = 11,
    /// BT.1361
    Bt1361 = 12,
    /// IEC 61966-2-1 (sRGB)
    Iec61966_2_1 = 13,
    /// BT.2020 10-bit
    Bt2020_10 = 14,
    /// BT.2020 12-bit
    Bt2020_12 = 15,
    /// SMPTE 2084 (PQ)
    Smpte2084 = 16,
    /// SMPTE 428
    Smpte428 = 17,
    /// ARIB STD-B67 (HLG)
    AribStdB67 = 18,
    /// Unknown
    Unknown = 255,
}

impl From<i32> for TransferCharacteristic {
    fn from(value: i32) -> Self {
        match value {
            1 => TransferCharacteristic::Bt709,
            4 => TransferCharacteristic::Bt470m,
            5 => TransferCharacteristic::Bt470bg,
            6 => TransferCharacteristic::Smpte170m,
            7 => TransferCharacteristic::Smpte240m,
            8 => TransferCharacteristic::Linear,
            9 => TransferCharacteristic::Log100,
            10 => TransferCharacteristic::Log316,
            11 => TransferCharacteristic::Iec61966_2_4,
            12 => TransferCharacteristic::Bt1361,
            13 => TransferCharacteristic::Iec61966_2_1,
            14 => TransferCharacteristic::Bt2020_10,
            15 => TransferCharacteristic::Bt2020_12,
            16 => TransferCharacteristic::Smpte2084,
            17 => TransferCharacteristic::Smpte428,
            18 => TransferCharacteristic::AribStdB67,
            _ => TransferCharacteristic::Unknown,
        }
    }
}

/// Matrix coefficients as defined by FFmpeg (AVColorSpace)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(i32)]
pub enum MatrixCoefficients {
    /// RGB
    Rgb = 0,
    /// BT.709
    Bt709 = 1,
    /// FCC
    Fcc = 4,
    /// BT.470 System B,G (BT.601-6 625)
    Bt470bg = 5,
    /// SMPTE 170M (BT.601-6 525)
    Smpte170m = 6,
    /// SMPTE 240M
    Smpte240m = 7,
    /// YCgCo
    Ycgco = 8,
    /// BT.2020 non-constant luminance
    Bt2020nc = 9,
    /// BT.2020 constant luminance
    Bt2020c = 10,
    /// SMPTE 2085
    Smpte2085 = 11,
    /// Chroma-derived non-constant luminance
    ChromaDerivedNc = 12,
    /// Chroma-derived constant luminance
    ChromaDerivedC = 13,
    /// ICtCp
    Ictcp = 14,
    /// Unknown
    Unknown = 255,
}

impl From<i32> for MatrixCoefficients {
    fn from(value: i32) -> Self {
        match value {
            0 => MatrixCoefficients::Rgb,
            1 => MatrixCoefficients::Bt709,
            4 => MatrixCoefficients::Fcc,
            5 => MatrixCoefficients::Bt470bg,
            6 => MatrixCoefficients::Smpte170m,
            7 => MatrixCoefficients::Smpte240m,
            8 => MatrixCoefficients::Ycgco,
            9 => MatrixCoefficients::Bt2020nc,
            10 => MatrixCoefficients::Bt2020c,
            11 => MatrixCoefficients::Smpte2085,
            12 => MatrixCoefficients::ChromaDerivedNc,
            13 => MatrixCoefficients::ChromaDerivedC,
            14 => MatrixCoefficients::Ictcp,
            _ => MatrixCoefficients::Unknown,
        }
    }
}

/// Detected log format
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LogFormat {
    /// Sony S-Log3
    SLog3,
    /// Sony S-Log2
    SLog2,
    /// Sony S-Log
    SLog,
    /// Canon Log 3
    CLog3,
    /// Canon Log 2
    CLog2,
    /// Canon Log
    CLog,
    /// Panasonic V-Log
    VLog,
    /// Panasonic V-Log L (legacy)
    VLogL,
    /// ARRI LogC3
    LogC3,
    /// ARRI LogC4
    LogC4,
    /// ARRI LogC (all versions - alias for LogC3)
    ArriLogC,
    /// RED Log3G10
    RedLog3G10,
    /// RED LogFilm
    RedLogFilm,
    /// Nikon N-Log
    NLog,
    /// Fuji F-Log / F-Log2
    FLog,
    /// Fuji F-Log L (legacy)
    FLogL,
    /// Blackmagic Design Film (Gen 1-5)
    BmdFilm,
    /// Apple ProRes Log (Apple Log)
    AppleLog,
    /// Linear (no log curve)
    Linear,
    /// Generic/unknown log curve
    Unknown,
}

/// Video metadata extracted from a video file
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoMetadata {
    /// Video width in pixels
    pub width: u32,
    /// Video height in pixels
    pub height: u32,
    /// Bit depth per channel
    pub bit_depth: u8,
    /// Codec name (e.g., "prores", "h264", "hevc")
    pub codec: String,
    /// Color primaries
    pub color_primaries: Option<ColorPrimaries>,
    /// Transfer characteristic (gamma curve)
    pub transfer_characteristic: Option<TransferCharacteristic>,
    /// Matrix coefficients (color space)
    pub matrix_coefficients: Option<MatrixCoefficients>,
    /// Detected log format (if any)
    pub detected_log_format: Option<LogFormat>,
    /// Confidence in log format detection (0.0-1.0)
    pub confidence: f32,
    /// Duration in seconds
    pub duration_seconds: f64,
    /// Frame rate as rational
    pub frame_rate: Rational,
}