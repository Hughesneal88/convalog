//! Golden Master Tests & Color Accuracy Validation
//!
//! This module implements comprehensive color accuracy validation against
//! DaVinci Resolve reference frames using SSIM, delta-E, and other metrics.

use image::{ImageBuffer, Rgb};
use logconvert_core::{
    color::{ColorConfig, CurveParams, LogFormat},
    grade::GradeParams,
    lut::Lut3D,
    pipeline::{ColorConfig, ConversionPipeline, ConversionResult, OutputConfig, VideoInput},
};
use std::path::Path;
use std::path::Path;
use std::sync::Arc;

/// Frame comparison result with multiple metrics
#[derive(Debug, Clone)]
pub struct FrameComparisonResult {
    pub ssim: f32,
    pub delta_e: f32,
    pub max_error: f32,
    pub mean_error: f32,
    pub rmse: f32,
    pub psnr: f32,
}

/// Reference frame data for golden master testing
#[derive(Debug, Clone)]
pub struct ReferenceFrame {
    pub path: String,
    pub format: String,
    pub width: u32,
    pub height: u32,
    pub bit_depth: u8,
    pub color_space: String,
    pub expected_log_format: String,
    pub expected_color_space: String,
}

/// Golden master test configuration
#[derive(Debug, Clone)]
pub struct GoldenMasterConfig {
    pub reference_frames_dir: String,
    pub tolerance: FrameTolerance,
    pub test_formats: Vec<TestFormat>,
}

#[derive(Debug, Clone)]
pub struct FrameTolerance {
    pub max_delta_e: f32,
    pub min_ssim: f32,
    pub max_rmse: f32,
    pub min_psnr: f32,
}

#[derive(Debug, Clone)]
pub struct TestFormat {
    pub name: String,
    pub input_log: String,
    pub target_log: String,
    pub reference_frame: String,
    pub tolerance: FrameTolerance,
}

impl Default for FrameTolerance {
    fn default() -> Self {
        Self {
            max_delta_e: 2.0,
            min_ssim: 0.99,
            max_rmse: 0.02,
            min_psnr: 30.0,
        }
    }
}

/// Load reference frame from file
fn load_reference_frame(
    path: &Path,
) -> Result<ImageBuffer<Rgb<f32>, Vec<f32>>, Box<dyn std::error::Error>> {
    let img = image::open(path)?;
    let rgb32f = img.to_rgb32f();
    Ok(rgb32f)
}

/// Load test input frame
fn load_test_frame(
    path: &Path,
) -> Result<ImageBuffer<Rgb<f32>, Vec<f32>>, Box<dyn std::error::Error>> {
    load_reference_frame(path)
}

/// Calculate SSIM between two images
fn calculate_ssim(
    img1: &ImageBuffer<Rgb<f32>, Vec<f32>>,
    img2: &ImageBuffer<Rgb<f32>, Vec<f32>>,
) -> f32 {
    // SSIM implementation based on Wang et al.
    // Simplified version for RGB images
    let (width, height) = img1.dimensions();
    assert_eq!(img2.dimensions(), (width, height));

    const C1: f32 = 0.01 * 0.01;
    const C2: f32 = 0.03 * 0.03;

    let mut mu1_sum = 0.0;
    let mut mu2_sum = 0.0;
    let mut sigma1_sq_sum = 0.0;
    let mut sigma2_sq_sum = 0.0;
    let mut sigma12_sum = 0.0;
    let pixel_count = (width * height) as f32;

    for y in 0..height {
        for x in 0..width {
            let p1 = img1.get_pixel(x, y);
            let p2 = img2.get_pixel(x, y);

            let l1 = 0.2126 * p1[0] + 0.7152 * p1[1] + 0.0722 * p1[2];
            let l2 = 0.2126 * p2[0] + 0.7152 * p2[1] + 0.0722 * p2[2];

            mu1_sum += l1;
            mu2_sum += l2;
            sigma1_sq_sum += l1 * l1;
            sigma2_sq_sum += l2 * l2;
            sigma12_sum += l1 * l2;
        }
    }

    let mu1 = mu1_sum / pixel_count;
    let mu2 = mu2_sum / pixel_count;
    let sigma1_sq = sigma1_sq_sum / pixel_count - mu1 * mu1;
    let sigma2_sq = sigma2_sq_sum / pixel_count - mu2 * mu2;
    let sigma12 = sigma12_sum / pixel_count - mu1 * mu2;

    let numerator = (2.0 * mu1 * mu2 + C1) * (2.0 * sigma12 + C2);
    let denominator = (mu1 * mu1 + mu2 * mu2 + C1) * (sigma1_sq + sigma2_sq + C2);

    (numerator / denominator).min(1.0).max(0.0)
}

/// Calculate delta-E 2000 between two colors
fn delta_e_2000(lab1: [f32; 3], lab2: [f32; 3]) -> f32 {
    // CIEDE2000 implementation (simplified)
    let [l1, a1, b1] = lab1;
    let [l2, a2, b2] = lab2;

    let delta_l = l2 - l1;
    let c1 = (a1 * a1 + b1 * b1).sqrt();
    let c2 = (a2 * a2 + b2 * b2).sqrt();
    let delta_c = c2 - c1;

    let h1 = if a1 == 0.0 && b1 == 0.0 {
        0.0
    } else {
        b1.atan2(a1)
    };
    let h2 = if a2 == 0.0 && b2 == 0.0 {
        0.0
    } else {
        b2.atan2(a2)
    };

    let delta_h = if (h1 - h2).abs() > std::f32::consts::PI {
        (h1 - h2).abs() - 2.0 * std::f32::consts::PI
    } else {
        (h1 - h2).abs()
    };

    let delta_h = 2.0 * (l1 * l2).sqrt() * (delta_h / 2.0).sin();

    let delta_l = delta_l;
    let delta_c = c2 - c1;

    let sl = 1.0 + 0.015 * (l1 - 50.0).powi(2) / (20.0 + (l1 - 50.0).powi(2)).sqrt();
    let sc = 1.0 + 0.045 * c1;
    let sh = 1.0 + 0.015 * c1;

    let delta_l_prime = delta_l / sl;
    let delta_c_prime = delta_c / sc;
    let delta_h_prime = delta_h / sh;

    (delta_l_prime.powi(2) + delta_c_prime.powi(2) + delta_h_prime.powi(2)).sqrt()
}

/// Convert RGB to Lab color space
fn rgb_to_lab(rgb: [f32; 3]) -> [f32; 3] {
    // Simplified RGB to Lab conversion (assuming sRGB input)
    let r = rgb[0].powf(2.2);
    let g = rgb[1].powf(2.2);
    let b = rgb[2].powf(2.2);

    // sRGB to XYZ
    let x = 0.4124 * r + 0.3576 * g + 0.1805 * b;
    let y = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    let z = 0.0193 * r + 0.1192 * g + 0.9505 * b;

    // XYZ to Lab (D65 white point)
    let xn = 0.95047;
    let yn = 1.0;
    let zn = 1.08883;

    let fx = (x / xn).cbrt();
    let fy = (y / yn).cbrt();
    let fz = (z / zn).cbrt();

    let l = 116.0 * fy - 16.0;
    let a = 500.0 * (fx - fy);
    let b = 200.0 * (fy - fz);

    [l.max(0.0), a, b]
}

/// Compare two frames and return comprehensive metrics
pub fn compare_frames(
    reference: &ImageBuffer<Rgb<f32>, Vec<f32>>,
    test: &ImageBuffer<Rgb<f32>, Vec<f32>>,
) -> FrameComparisonResult {
    assert_eq!(reference.dimensions(), test.dimensions());

    let (width, height) = reference.dimensions();
    let pixel_count = (width * height) as f32;

    let mut ssim_sum = 0.0;
    let mut delta_e_sum = 0.0;
    let mut max_error = 0.0;
    let mut error_sum = 0.0;
    let mut mse_sum = 0.0;

    for y in 0..height {
        for x in 0..width {
            let ref_pixel = reference.get_pixel(x, y);
            let test_pixel = test.get_pixel(x, y);

            let ref_rgb = [ref_pixel[0], ref_pixel[1], ref_pixel[2]];
            let test_rgb = [test_pixel[0], test_pixel[1], test_pixel[2]];

            // SSIM (luminance only for speed)
            let ref_luma = 0.2126 * ref_pixel[0] + 0.7152 * ref_pixel[1] + 0.0722 * ref_pixel[2];
            let test_luma =
                0.2126 * test_pixel[0] + 0.7152 * test_pixel[1] + 0.0722 * test_pixel[2];
            // Simplified SSIM contribution
            let luma_diff = (ref_luma - test_luma).abs();
            ssim_sum += 1.0 - luma_diff.min(1.0);

            // Delta-E
            let ref_lab = rgb_to_lab([ref_pixel[0], ref_pixel[1], ref_pixel[2]]);
            let test_lab = rgb_to_lab([test_pixel[0], test_pixel[1], test_pixel[2]]);
            let delta_e = delta_e_2000(
                [ref_lab[0], ref_lab[1], ref_lab[2]],
                [test_lab[0], test_lab[1], test_lab[2]],
            );
            delta_e_sum += delta_e;

            // Max error
            let max_pixel_error = ref_rgb
                .iter()
                .zip(test_rgb.iter())
                .map(|(r, t)| (r - t).abs())
                .fold(0.0, f32::max);
            max_error = max_error.max(max_pixel_error);

            // Mean error
            let mean_error = ref_rgb
                .iter()
                .zip(test_rgb.iter())
                .map(|(r, t)| (r - t).abs())
                .sum::<f32>()
                / 3.0;
            error_sum += mean_error;

            // MSE
            let mse = ref_rgb
                .iter()
                .zip(test_rgb.iter())
                .map(|(r, t)| (r - t).powi(2))
                .sum::<f32>()
                / 3.0;
            mse_sum += mse;
        }
    }

    let ssim = ssim_sum / pixel_count;
    let mean_delta_e = delta_e_sum / pixel_count;
    let mean_error = error_sum / pixel_count;
    let rmse = (mse_sum / pixel_count).sqrt();
    let max_err = max_error;
    let psnr = if mse_sum > 0.0 {
        20.0 * (1.0 / (mse_sum / pixel_count)).log10()
    } else {
        100.0
    };

    FrameComparisonResult {
        ssim,
        delta_e: mean_delta_e,
        max_error: max_err,
        mean_error,
        rmse,
        psnr,
    }
}

/// Test configuration for golden master tests
#[derive(Debug, Clone)]
pub struct GoldenMasterTestConfig {
    pub reference_dir: String,
    pub test_formats: Vec<TestFormat>,
    pub tolerance: FrameTolerance,
}

impl Default for GoldenMasterTestConfig {
    fn default() -> Self {
        Self {
            reference_dir: "tests/golden_master/reference_frames".to_string(),
            test_formats: vec![
                TestFormat {
                    name: "ARRI LogC to LogC3".to_string(),
                    input_log: "LogC3".to_string(),
                    target_log: "LogC3".to_string(),
                    reference_frame: "arri_logc_to_logc3.exr".to_string(),
                    tolerance: FrameTolerance::default(),
                },
                TestFormat {
                    name: "Sony S-Log3 to LogC3".to_string(),
                    input_log: "SLog3".to_string(),
                    target_log: "LogC3".to_string(),
                    reference_frame: "sony_slog3_to_logc3.exr".to_string(),
                    tolerance: FrameTolerance::default(),
                },
                TestFormat {
                    name: "Panasonic V-Log to LogC3".to_string(),
                    input_log: "VLog".to_string(),
                    target_log: "LogC3".to_string(),
                    reference_frame: "panasonic_vlog_to_logc3.exr".to_string(),
                    tolerance: FrameTolerance::default(),
                },
                TestFormat {
                    name: "Canon Log3 to LogC3".to_string(),
                    input_log: "CLog3".to_string(),
                    target_log: "LogC3".to_string(),
                    reference_frame: "canon_clog3_to_logc3.exr".to_string(),
                    tolerance: FrameTolerance::default(),
                },
            ],
            tolerance: FrameTolerance::default(),
        }
    }
}

/// Run a single golden master test
async fn run_golden_master_test(
    test_format: &TestFormat,
    config: &GoldenMasterTestConfig,
) -> Result<FrameComparisonResult, Box<dyn std::error::Error>> {
    let reference_path = format!("{}/{}", config.reference_dir, test_format.reference_frame);
    let reference_frame = load_reference_frame(&Path::new(&reference_path))?;

    // Build conversion pipeline
    let pipeline = ConversionPipeline {
        input: VideoInput::File(
            format!("test_assets/{}", test_format.input_log.to_lowercase()).into(),
        ),
        target_log: LogFormat::from_str(&test_format.target_log).unwrap_or(LogFormat::LogC3),
        color_config: ColorConfig::Custom {
            matrix: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            curve: CurveParams::default(),
        },
        luts: vec![],
        grade: GradeParams::default(),
        output: OutputConfig::default().with_codec(logconvert_core::pipeline::Codec::ProRes422),
    };

    // Run conversion
    let output = crate::pipeline::convert(pipeline)?;

    // Load output frame
    let output_frame = load_test_frame(&output.path)?;

    // Load reference frame
    let reference_frame = load_reference_frame(&Path::new(&format!(
        "{}/{}",
        "tests/golden_master/reference_frames", test_format.reference_frame
    )))?;

    // Compare
    let result = compare_frames(&reference_frame, &output_frame);

    Ok(result)
}

/// Verify test result against tolerance
fn verify_tolerance(result: &FrameComparisonResult, tolerance: &FrameTolerance) -> Vec<String> {
    let mut errors = Vec::new();

    if result.delta_e > tolerance.max_delta_e {
        errors.push(format!(
            "Delta-E {:.4} exceeds tolerance {:.4}",
            result.delta_e, tolerance.max_delta_e
        ));
    }

    if result.ssim < tolerance.min_ssim {
        errors.push(format!(
            "SSIM {:.4} below minimum {:.4}",
            result.ssim, tolerance.min_ssim
        ));
    }

    if result.rmse > tolerance.max_rmse {
        errors.push(format!(
            "RMSE {:.4} exceeds tolerance {:.4}",
            result.rmse, tolerance.max_rmse
        ));
    }

    if result.psnr < tolerance.min_psnr {
        errors.push(format!(
            "PSNR {:.2} dB below minimum {:.2} dB",
            result.psnr, tolerance.min_psnr
        ));
    }

    errors
}

/// Main test runner for golden master tests
pub async fn run_golden_master_tests(
    config: GoldenMasterTestConfig,
) -> Result<TestReport, Box<dyn std::error::Error>> {
    let mut report = TestReport {
        total_tests: config.test_formats.len(),
        passed: 0,
        failed: 0,
        results: Vec::new(),
    };

    for test_format in &config.test_formats {
        println!("Running test: {}", test_format.name);

        match run_golden_master_test(test_format, &config).await {
            Ok(result) => {
                let errors = verify_tolerance(&result, &test_format.tolerance);
                if errors.is_empty() {
                    report.passed += 1;
                    report.results.push(TestResult {
                        name: test_format.name.clone(),
                        passed: true,
                        result,
                        errors: Vec::new(),
                    });
                    println!("  ✓ PASSED: {}", test_format.name);
                } else {
                    report.failed += 1;
                    report.results.push(TestResult {
                        name: test_format.name.clone(),
                        passed: false,
                        result,
                        errors,
                    });
                    println!("  ✗ FAILED: {}", test_format.name);
                    for error in &errors {
                        println!("    - {}", error);
                    }
                }
            }
            Err(e) => {
                report.failed += 1;
                report.results.push(TestResult {
                    name: test_format.name.clone(),
                    passed: false,
                    result: FrameComparisonResult {
                        ssim: 0.0,
                        delta_e: f32::INFINITY,
                        max_error: 1.0,
                        mean_error: 1.0,
                        rmse: 1.0,
                        psnr: 0.0,
                    },
                    errors: vec![e.to_string()],
                });
                println!("  ✗ ERROR: {} - {}", test_format.name, e);
            }
        }
    }

    Ok(report)
}

#[derive(Debug, Clone)]
pub struct TestReport {
    pub total_tests: usize,
    pub passed: usize,
    pub failed: usize,
    pub results: Vec<TestResult>,
}

#[derive(Debug, Clone)]
pub struct TestResult {
    pub name: String,
    pub passed: bool,
    pub result: FrameComparisonResult,
    pub errors: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ssim_identical_images() {
        let img1 =
            ImageBuffer::from_fn(10, 10, |x, y| Rgb([x as f32 / 10.0, y as f32 / 10.0, 0.5]));
        let img2 = img1.clone();
        let result = compare_frames(&img1, &img2);
        assert!((result.ssim - 1.0).abs() < 0.001);
        assert!(result.delta_e < 0.001);
    }

    #[test]
    fn test_delta_e_identical() {
        let lab1 = [50.0, 0.0, 0.0];
        let lab2 = [50.0, 0.0, 0.0];
        let delta = delta_e_2000(lab1, lab2);
        assert!(delta < 0.001);
    }

    #[test]
    fn test_delta_e_known_values() {
        // Known delta-E values for verification
        let lab1 = [50.0, 0.0, 0.0];
        let lab2 = [50.0, 10.0, 0.0]; // 10 units in a*
        let delta = delta_e_2000([50.0, 0.0, 0.0], [50.0, 10.0, 0.0]);
        assert!((delta - 10.0).abs() < 1.0); // Approximately 10 delta-E
    }

    #[test]
    fn test_rgb_to_lab() {
        let white = [1.0, 1.0, 1.0];
        let lab = rgb_to_lab(white);
        assert!((lab[0] - 100.0).abs() < 1.0); // L* = 100 for white
        assert!(lab[1].abs() < 1.0); // a* ≈ 0
        assert!(lab[2].abs() < 1.0); // b* ≈ 0

        let black = [0.0, 0.0, 0.0];
        let lab = rgb_to_lab(black);
        assert!((lab[0] - 0.0).abs() < 1.0); // L* = 0 for black
    }

    #[test]
    fn test_rgb_to_lab_roundtrip() {
        let rgb = [0.5, 0.3, 0.8];
        let lab = rgb_to_lab(rgb);
        // Can't easily test roundtrip without Lab to RGB, but check ranges
        assert!(lab[0] >= 0.0 && lab[0] <= 100.0);
        assert!(lab[1] >= -128.0 && lab[1] <= 127.0);
        assert!(lab[2] >= -128.0 && lab[2] <= 127.0);
    }

    #[test]
    fn test_compare_frames_identical() {
        let img = ImageBuffer::from_fn(10, 10, |x, y| Rgb([x as f32 / 10.0, y as f32 / 10.0, 0.5]));
        let result = compare_frames(&img, &img);
        assert!((result.ssim - 1.0).abs() < 0.001);
        assert!(result.delta_e < 0.01);
        assert!(result.max_error < 0.001);
    }

    #[test]
    fn test_compare_frames_different() {
        let img1 = ImageBuffer::from_fn(10, 10, |_, _| Rgb([0.5, 0.5, 0.5]));
        let img2 = ImageBuffer::from_fn(10, 10, |_, _| Rgb([0.0, 0.0, 0.0]));
        let result = compare_frames(&img1, &img2);
        assert!(result.delta_e > 0.5);
        assert!(result.max_error > 0.5);
    }

    #[test]
    fn test_ssim_edge_cases() {
        // All zeros
        let img1 = ImageBuffer::from_fn(4, 4, |_, _| Rgb([0.0, 0.0, 0.0]));
        let img2 = img1.clone();
        let result = compare_frames(&img1, &img2);
        assert!((result.ssim - 1.0).abs() < 0.001);

        // All ones
        let img1 = ImageBuffer::from_fn(4, 4, |_, _| Rgb([1.0, 1.0, 1.0]));
        let img2 = img1.clone();
        let result = compare_frames(&img1, &img2);
        assert!((result.ssim - 1.0).abs() < 0.001);
    }

    #[test]
    fn test_delta_e_known_values() {
        // Test known delta-E values
        let delta = delta_e_2000([50.0, 0.0, 0.0], [50.0, 10.0, 0.0]);
        // Should be approximately 10 (pure a* difference)
        assert!((delta - 10.0).abs() < 2.0);
    }
}
