//! Tests for grading parameters and color math

use logconvert_core::grade::{GradeParams, PrimaryGrade, apply_primary, apply_grade};

#[test]
fn test_primary_grade_lgg() {
    let grade = GradeParams::default().with_lift([0.1, 0.0, -0.05]);
    let input = [0.5, 0.5, 0.5];
    let output = apply_primary(&input, &grade.primary);
    // Lift affects shadows: 0.5 * (1 - 0.5) + 0.1 ≈ 0.35
    assert!((output[0] - 0.35).abs() < 0.02);
}

#[test]
fn test_primary_grade_gamma() {
    let grade = GradeParams::default().with_gamma([1.5, 1.5, 1.5]);
    let input = [0.5, 0.5, 0.5];
    let output = apply_primary(&input, &grade.primary);
    // Gamma 1.5 on 0.5: 0.5^1.5 ≈ 0.354
    assert!((output[0] - 0.354).abs() < 0.02);
}

#[test]
fn test_primary_grade_gain() {
    let grade = GradeParams::default().with_gain([1.2, 1.2, 1.2]);
    let input = [0.5, 0.5, 0.5];
    let output = apply_primary(&input, &grade.primary);
    // Gain 1.2 on 0.5: 0.5 * 1.2 = 0.6
    assert!((output[0] - 0.6).abs() < 0.01);
}

#[test]
fn test_primary_grade_offset() {
    let grade = GradeParams::default().with_offset([0.1, 0.0, -0.1]);
    let input = [0.5, 0.5, 0.5];
    let output = apply_primary(&input, &grade.primary);
    // Offset adds directly
    assert!((output[0] - 0.6).abs() < 0.01);
    assert!((output[1] - 0.5).abs() < 0.01);
    assert!((output[2] - 0.4).abs() < 0.01);
}

#[test]
fn test_primary_grade_contrast_pivot() {
    let grade = GradeParams::default()
        .with_contrast(1.5)
        .with_pivot(0.5);
    let input = [0.5, 0.5, 0.5];
    let output = apply_primary(&input, &grade.primary);
    // At pivot point, contrast has no effect
    assert!((output[0] - 0.5).abs() < 0.01);

    // Test below pivot
    let input_below = [0.25, 0.25, 0.25];
    let output_below = apply_primary(&input_below, &grade.primary);
    // Should be darker
    assert!(output_below[0] < 0.25);

    // Test above pivot
    let input_above = [0.75, 0.75, 0.75];
    let output_above = apply_primary(&input_above, &grade.primary);
    // Should be brighter
    assert!(output_above[0] > 0.75);
}

#[test]
fn test_primary_grade_saturation() {
    let grade = GradeParams::default().with_saturation(0.5);
    let input = [0.8, 0.4, 0.4]; // Saturated red
    let output = apply_primary(&input, &grade.primary);
    // Luma should be preserved, saturation reduced
    let luma_in = 0.2126 * 0.8 + 0.7152 * 0.4 + 0.0722 * 0.4;
    let luma_out = 0.2126 * output[0] + 0.7152 * output[1] + 0.0722 * output[2];
    assert!((luma_out - luma_in).abs() < 0.02);
}

#[test]
fn test_primary_grade_temperature_tint() {
    let grade = GradeParams::default()
        .with_temperature(50.0)
        .with_tint(-20.0);
    let input = [0.5, 0.5, 0.5];
    let output = apply_primary(&input, &grade.primary);
    // Temperature positive = warmer (more red, less blue)
    assert!(output[0] > 0.5);
    assert!(output[2] < 0.5);
    // Tint negative = more green
    assert!(output[1] > 0.5);
}

#[test]
fn test_primary_grade_order() {
    // Test that operations are applied in correct order:
    // Lift → Gamma → Gain → Offset → Contrast/Pivot → Saturation → Temp/Tint
    let grade = GradeParams::default()
        .with_lift([0.1, 0.0, 0.0])
        .with_gamma([2.0, 2.0, 2.0])
        .with_gain([1.5, 1.5, 1.5]);

    let input = [0.5, 0.5, 0.5];
    let output = apply_primary(&input, &grade.primary);

    // Expected: ((0.5 + 0.1 * (1-0.5))^2 * 1.5)
    // = (0.55^2 * 1.5) = 0.3025 * 1.5 = 0.45375
    assert!((output[0] - 0.454).abs() < 0.01);
}

#[test]
fn test_curve_evaluation_catmull_rom() {
    use logconvert_core::grade::evaluate_curve;

    // Identity curve
    let curve = vec![[0.0, 0.0], [1.0, 1.0]];
    assert!((evaluate_curve(&curve, 0.0) - 0.0).abs() < 0.001);
    assert!((evaluate_curve(&curve, 0.5) - 0.5).abs() < 0.001);
    assert!((evaluate_curve(&curve, 1.0) - 1.0).abs() < 0.001);

    // Simple curve: x^2
    let curve = vec![[0.0, 0.0], [0.5, 0.25], [1.0, 1.0]];
    assert!((evaluate_curve(&curve, 0.0) - 0.0).abs() < 0.01);
    assert!((evaluate_curve(&curve, 1.0) - 1.0).abs() < 0.01);

    // Test clamping
    assert!((evaluate_curve(&curve, -0.5) - 0.0).abs() < 0.001);
    assert!((evaluate_curve(&curve, 1.5) - 1.0).abs() < 0.001);
}

#[test]
fn test_hsl_qualifier() {
    use logconvert_core::grade::{Qualifier, hsl_qualifier_mask};

    // Qualifier for reds
    let qualifier = Qualifier {
        hue_center: 0.0,      // Red
        hue_width: 30.0,      // ±30 degrees
        saturation_min: 0.2,
        saturation_max: 1.0,
        luma_min: 0.0,
        luma_max: 1.0,
        softness: 5.0,
    };

    // Pure red
    let mask = hsl_qualifier_mask([1.0, 0.0, 0.0], &qualifier);
    assert!(mask > 0.9);

    // Cyan (opposite of red)
    let mask = hsl_qualifier_mask([0.0, 1.0, 1.0], &qualifier);
    assert!(mask < 0.1);

    // Out of saturation range
    let mask = hsl_qualifier_mask([0.5, 0.5, 0.5], &qualifier); // Gray, sat = 0
    assert!(mask < 0.1);
}

#[test]
fn test_full_grade_application() {
    let grade = GradeParams::default()
        .with_lift([0.05, 0.0, -0.02])
        .with_gamma([1.1, 1.0, 0.95])
        .with_gain([1.05, 1.0, 0.98])
        .with_offset([0.0, 0.02, 0.0])
        .with_contrast(1.1)
        .with_pivot(0.4)
        .with_saturation(1.1)
        .with_temperature(20.0)
        .with_tint(-5.0);

    let input = [0.4, 0.5, 0.6];
    let output = apply_grade(&input, &grade);

    // Output should be different from input
    assert!((output[0] - input[0]).abs() > 0.001);
    assert!((output[1] - input[1]).abs() > 0.001);
    assert!((output[2] - input[2]).abs() > 0.001);

    // Values should be in valid range
    for v in output {
        assert!(v >= 0.0 && v <= 1.0);
    }
}