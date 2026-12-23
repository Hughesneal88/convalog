//! Tests for color space types and ACES/OCIO integration

use logconvert_core::ocio::apply_ocio_transform;
use logconvert_core::{AcesVersion, ColorConfig, CurveParams, LogFormat};

#[test]
fn test_log_format_conversion_matrices() {
    let slog3 = LogFormat::SLog3;
    let matrix = slog3.to_linear_matrix();
    // Verify matrix values match Sony spec
    assert!((matrix[0][0] - 0.629).abs() < 0.001);
}

#[test]
fn test_log_format_to_linear_curve() {
    let slog3 = LogFormat::SLog3;
    // Test S-Log3 to linear conversion
    let linear = slog3.to_linear_curve(0.18); // 18% gray
                                              // S-Log3: 0.18 maps to ~0.413 in linear (per Sony spec)
    assert!((linear - 0.413).abs() < 0.01);
}

#[test]
fn test_log_format_from_linear_curve() {
    let slog3 = LogFormat::SLog3;
    // Test linear to S-Log3 conversion
    let log = slog3.from_linear_curve(0.413);
    // Linear 0.413 maps to ~0.18 in S-Log3
    assert!((log - 0.18).abs() < 0.01);
}

#[test]
fn test_log_format_matrices_ap0_ap1() {
    let slog3 = LogFormat::SLog3;

    // Test AP0 to AP1 matrix
    let ap0_to_ap1 = slog3.matrix_ap0_to_ap1();
    assert_eq!(ap0_to_ap1.len(), 3);
    assert_eq!(ap0_to_ap1[0].len(), 3);

    // Test AP1 to AP0 matrix
    let ap1_to_ap0 = slog3.matrix_ap1_to_ap0();
    assert_eq!(ap1_to_ap0.len(), 3);
    assert_eq!(ap1_to_ap0[0].len(), 3);

    // Verify they are inverses (approximately)
    let identity = multiply_matrices(&ap0_to_ap1, &ap1_to_ap0);
    for (i, row) in identity.iter().enumerate() {
        for (j, &val) in row.iter().enumerate() {
            let expected = if i == j { 1.0 } else { 0.0 };
            assert!((val - expected).abs() < 0.01);
        }
    }
}

#[test]
fn test_all_log_formats_have_matrices() {
    let formats = [
        LogFormat::Rec709,
        LogFormat::LogC3,
        LogFormat::LogC4,
        LogFormat::SLog2,
        LogFormat::SLog3,
        LogFormat::VLog,
        LogFormat::VLogL,
        LogFormat::CanonLog,
        LogFormat::CLog2,
        LogFormat::CLog3,
        LogFormat::RedLog3G10,
        LogFormat::AppleLog,
        LogFormat::Linear,
    ];

    for format in formats {
        let matrix = format.to_linear_matrix();
        assert_eq!(matrix.len(), 3);
        assert_eq!(matrix[0].len(), 3);

        let ap0_to_ap1 = format.matrix_ap0_to_ap1();
        assert_eq!(ap0_to_ap1.len(), 3);

        let ap1_to_ap0 = format.matrix_ap1_to_ap0();
        assert_eq!(ap1_to_ap0.len(), 3);
    }
}

#[test]
fn test_color_config_aces() {
    let config = ColorConfig::Aces {
        version: AcesVersion::Aces13,
        idt: "ARRI".to_string(),
        odt: "LogC3".to_string(),
    };

    match config {
        ColorConfig::Aces { version, idt, odt } => {
            assert_eq!(version, AcesVersion::Aces13);
            assert_eq!(idt, "ARRI");
            assert_eq!(odt, "LogC3");
        }
        _ => panic!("Expected Aces variant"),
    }
}

#[test]
fn test_color_config_ocio() {
    let config = ColorConfig::Ocio {
        config_path: std::path::PathBuf::from("/path/to/config.ocio"),
        display: "sRGB".to_string(),
        view: "ACES 1.3".to_string(),
    };

    match config {
        ColorConfig::Ocio {
            config_path,
            display,
            view,
        } => {
            assert_eq!(
                config_path,
                std::path::PathBuf::from("/path/to/config.ocio")
            );
            assert_eq!(display, "sRGB");
            assert_eq!(view, "ACES 1.3");
        }
        _ => panic!("Expected Ocio variant"),
    }
}

#[test]
fn test_color_config_custom() {
    let config = ColorConfig::Custom {
        matrix: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        curve: CurveParams::default(),
    };

    match config {
        ColorConfig::Custom { matrix, curve: _ } => {
            assert_eq!(matrix, [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
        }
        _ => panic!("Expected Custom variant"),
    }
}

#[test]
fn test_apply_ocio_transform() {
    // Test with a simple input (3 pixels RGB)
    let input = vec![0.18, 0.18, 0.18, 0.5, 0.5, 0.5, 0.9, 0.9, 0.9];
    let config = ColorConfig::Custom {
        matrix: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        curve: CurveParams::default(),
    };

    let output = apply_ocio_transform(&input, &config).unwrap();
    assert_eq!(output.len(), input.len());
    // With identity matrix and default curve, output should equal input
    for (i, &val) in input.iter().enumerate() {
        assert!((output[i] - val).abs() < 0.001);
    }
}

fn multiply_matrices(a: &[[f32; 3]], b: &[[f32; 3]]) -> [[f32; 3]; 3] {
    let mut result = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            for k in 0..3 {
                result[i][j] += a[i][k] * b[k][j];
            }
        }
    }
    result
}
