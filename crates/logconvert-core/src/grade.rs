//! Grading parameters and color math operations

use crate::error::{LogConvertError, Result};
use serde::{Deserialize, Serialize};

/// Primary grading parameters (Lift, Gamma, Gain, Offset, Contrast, Pivot, Saturation, Temperature, Tint)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrimaryGrade {
    /// Lift - affects shadows (blacks)
    pub lift: [f32; 3],
    /// Gamma - affects midtones
    pub gamma: [f32; 3],
    /// Gain - affects highlights (whites)
    pub gain: [f32; 3],
    /// Offset - adds constant value
    pub offset: [f32; 3],
    /// Contrast - expands around pivot
    pub contrast: f32,
    /// Pivot point for contrast (0.0-1.0)
    pub pivot: f32,
    /// Saturation - color intensity (1.0 = normal)
    pub saturation: f32,
    /// Temperature - white balance warmth (positive = warmer)
    pub temperature: f32,
    /// Tint - green/magenta balance (positive = magenta)
    pub tint: f32,
}

impl PrimaryGrade {
    /// Create a new PrimaryGrade with default values
    pub fn new() -> Self {
        Self::default()
    }

    /// Set lift values
    pub fn with_lift(mut self, lift: [f32; 3]) -> Self {
        self.lift = lift;
        self
    }

    /// Set gamma values
    pub fn with_gamma(mut self, gamma: [f32; 3]) -> Self {
        self.gamma = gamma;
        self
    }

    /// Set gain values
    pub fn with_gain(mut self, gain: [f32; 3]) -> Self {
        self.gain = gain;
        self
    }

    /// Set offset values
    pub fn with_offset(mut self, offset: [f32; 3]) -> Self {
        self.offset = offset;
        self
    }

    /// Set contrast value
    pub fn with_contrast(mut self, contrast: f32) -> Self {
        self.contrast = contrast;
        self
    }

    /// Set pivot value
    pub fn with_pivot(mut self, pivot: f32) -> Self {
        self.pivot = pivot.clamp(0.0, 1.0);
        self
    }

    /// Set saturation value
    pub fn with_saturation(mut self, saturation: f32) -> Self {
        self.saturation = saturation.max(0.0);
        self
    }

    /// Set temperature value
    pub fn with_temperature(mut self, temperature: f32) -> Self {
        self.temperature = temperature;
        self
    }

    /// Set tint value
    pub fn with_tint(mut self, tint: f32) -> Self {
        self.tint = tint;
        self
    }
}

impl Default for PrimaryGrade {
    fn default() -> Self {
        Self {
            lift: [0.0, 0.0, 0.0],
            gamma: [1.0, 1.0, 1.0],
            gain: [1.0, 1.0, 1.0],
            offset: [0.0, 0.0, 0.0],
            contrast: 1.0,
            pivot: 0.5,
            saturation: 1.0,
            temperature: 0.0,
            tint: 0.0,
        }
    }
}

/// Curve control points for various grading curves
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CurveSet {
    /// Master curve (affects all channels equally)
    pub master: Vec<[f32; 2]>,
    /// Red channel curve
    pub red: Vec<[f32; 2]>,
    /// Green channel curve
    pub green: Vec<[f32; 2]>,
    /// Blue channel curve
    pub blue: Vec<[f32; 2]>,
    /// Hue vs Hue curve
    pub hue_vs_hue: Vec<[f32; 2]>,
    /// Hue vs Saturation curve
    pub hue_vs_sat: Vec<[f32; 2]>,
    /// Luma vs Saturation curve
    pub luma_vs_sat: Vec<[f32; 2]>,
    /// Saturation vs Saturation curve
    pub sat_vs_sat: Vec<[f32; 2]>,
}

impl Default for CurveSet {
    fn default() -> Self {
        Self {
            master: vec![[0.0, 0.0], [1.0, 1.0]],
            red: vec![[0.0, 0.0], [1.0, 1.0]],
            green: vec![[0.0, 0.0], [1.0, 1.0]],
            blue: vec![[0.0, 0.0], [1.0, 1.0]],
            hue_vs_hue: vec![[0.0, 0.0], [1.0, 1.0]],
            hue_vs_sat: vec![[0.0, 0.0], [1.0, 1.0]],
            luma_vs_sat: vec![[0.0, 0.0], [1.0, 1.0]],
            sat_vs_sat: vec![[0.0, 0.0], [1.0, 1.0]],
        }
    }
}

/// HSL Qualifier for selective color grading
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Qualifier {
    /// Center hue in degrees (0-360)
    pub hue_center: f32,
    /// Width of hue range in degrees
    pub hue_width: f32,
    /// Minimum saturation (0.0-1.0)
    pub saturation_min: f32,
    /// Maximum saturation (0.0-1.0)
    pub saturation_max: f32,
    /// Minimum luma (0.0-1.0)
    pub luma_min: f32,
    /// Maximum luma (0.0-1.0)
    pub luma_max: f32,
    /// Softness/falloff for edges
    pub softness: f32,
}

impl Default for Qualifier {
    fn default() -> Self {
        Self {
            hue_center: 0.0,
            hue_width: 30.0,
            saturation_min: 0.0,
            saturation_max: 1.0,
            luma_min: 0.0,
            luma_max: 1.0,
            softness: 5.0,
        }
    }
}

/// Creative grading effects
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreativeGrade {
    /// LUT blend amount (0.0-1.0)
    pub lut_blend: f32,
    /// Halation/bloom amount
    pub halation: f32,
    /// Film grain amount
    pub grain: f32,
    /// Gate weave amount
    pub gate_weave: f32,
    /// Vignette amount
    pub vignette: f32,
}

impl Default for CreativeGrade {
    fn default() -> Self {
        Self {
            lut_blend: 1.0,
            halation: 0.0,
            grain: 0.0,
            gate_weave: 0.0,
            vignette: 0.0,
        }
    }
}

/// Complete grading parameters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GradeParams {
    /// Primary grading (LGG, offset, contrast, pivot, saturation, temp, tint)
    pub primary: PrimaryGrade,
    /// Curve adjustments
    pub curves: CurveSet,
    /// HSL qualifiers for selective grading
    pub qualifiers: Vec<Qualifier>,
    /// Creative effects
    pub creative: CreativeGrade,
}

impl GradeParams {
    /// Create new GradeParams with defaults
    pub fn new() -> Self {
        Self::default()
    }

    /// Set primary lift
    pub fn with_lift(mut self, lift: [f32; 3]) -> Self {
        self.primary = self.primary.with_lift(lift);
        self
    }

    /// Set primary gamma
    pub fn with_gamma(mut self, gamma: [f32; 3]) -> Self {
        self.primary = self.primary.with_gamma(gamma);
        self
    }

    /// Set primary gain
    pub fn with_gain(mut self, gain: [f32; 3]) -> Self {
        self.primary = self.primary.with_gain(gain);
        self
    }

    /// Set primary offset
    pub fn with_offset(mut self, offset: [f32; 3]) -> Self {
        self.primary = self.primary.with_offset(offset);
        self
    }

    /// Set primary contrast
    pub fn with_contrast(mut self, contrast: f32) -> Self {
        self.primary = self.primary.with_contrast(contrast);
        self
    }

    /// Set primary pivot
    pub fn with_pivot(mut self, pivot: f32) -> Self {
        self.primary = self.primary.with_pivot(pivot);
        self
    }

    /// Set primary saturation
    pub fn with_saturation(mut self, saturation: f32) -> Self {
        self.primary = self.primary.with_saturation(saturation);
        self
    }

    /// Set primary temperature
    pub fn with_temperature(mut self, temperature: f32) -> Self {
        self.primary = self.primary.with_temperature(temperature);
        self
    }

    /// Set primary tint
    pub fn with_tint(mut self, tint: f32) -> Self {
        self.primary = self.primary.with_tint(tint);
        self
    }
}

impl Default for GradeParams {
    fn default() -> Self {
        Self {
            primary: PrimaryGrade::default(),
            curves: CurveSet::default(),
            qualifiers: Vec::new(),
            creative: CreativeGrade::default(),
        }
    }
}

/// Apply primary grading to an RGB value
/// Order: Lift → Gamma → Gain → Offset → Contrast/Pivot → Saturation → Temperature/Tint
pub fn apply_primary(rgb: &[f32; 3], primary: &PrimaryGrade) -> [f32; 3] {
    let mut r = rgb[0];
    let mut g = rgb[1];
    let mut b = rgb[2];

    // 1. Lift - affects shadows
    // Lift formula: value + lift * (1 - value) - adds lift to shadows, no change to highlights
    r = r + primary.lift[0] * (1.0 - r);
    g = g + primary.lift[1] * (1.0 - g);
    b = b + primary.lift[2] * (1.0 - b);

    // 2. Gamma - affects midtones
    r = r.powf(primary.gamma[0]);
    g = g.powf(primary.gamma[1]);
    b = b.powf(primary.gamma[2]);

    // 3. Gain - affects highlights
    r = r * primary.gain[0];
    g = g * primary.gain[1];
    b = b * primary.gain[2];

    // 4. Offset - constant addition
    r = r + primary.offset[0];
    g = g + primary.offset[1];
    b = b + primary.offset[2];

    // 5. Contrast/Pivot - expand/contract around pivot point (luma-based)
    if primary.contrast != 1.0 {
        let luma = 0.2126 * r + 0.7152 * g + 0.0722 * b;
        let contrast = primary.contrast;
        let pivot = primary.pivot;

        r = luma + contrast * (r - luma) + (1.0 - contrast) * (pivot - luma);
        g = luma + contrast * (g - luma) + (1.0 - contrast) * (pivot - luma);
        b = luma + contrast * (b - luma) + (1.0 - contrast) * (pivot - luma);

        // Alternative: per-channel contrast (uncomment if desired)
        // r = apply_contrast(r, primary.contrast, primary.pivot);
        // g = apply_contrast(g, primary.contrast, primary.pivot);
        // b = apply_contrast(b, primary.contrast, primary.pivot);
    }

    // 6. Saturation - reduce to luma and blend
    if primary.saturation != 1.0 {
        let luma = 0.2126 * r + 0.7152 * g + 0.0722 * b;
        r = luma + primary.saturation * (r - luma);
        g = luma + primary.saturation * (g - luma);
        b = luma + primary.saturation * (b - luma);
    }

    // 7. Temperature/Tint - white balance adjustment
    if primary.temperature != 0.0 || primary.tint != 0.0 {
        let (r_new, g_new, b_new) = apply_temperature_tint(r, g, b, primary.temperature, primary.tint);
        r = r_new;
        g = g_new;
        b = b_new;
    }

    // Final clamp - only at the end to preserve dynamic range through operation chain
    r = r.clamp(0.0, 1.0);
    g = g.clamp(0.0, 1.0);
    b = b.clamp(0.0, 1.0);

    [r, g, b]
}

/// Apply contrast around a pivot point
fn apply_contrast(value: f32, contrast: f32, pivot: f32) -> f32 {
    // Contrast formula: (value - pivot) * contrast + pivot
    (value - pivot) * contrast + pivot
}

/// Apply temperature and tint adjustments using standard color science model
/// Temperature: positive = warmer (shift toward orange/red), negative = cooler (shift toward blue)
/// Tint: positive = magenta (less green), negative = green (more green)
/// Based on standard color temperature/tint model used in DaVinci Resolve and similar tools
fn apply_temperature_tint(r: f32, g: f32, b: f32, temperature: f32, tint: f32) -> (f32, f32, f32) {
    // Convert RGB to linear space for proper temperature/tint adjustment
    // Temperature: shift along Planckian locus (blue-yellow axis)
    // Tint: shift along green-magenta axis (perpendicular to temperature)

    // Normalize temperature/tint to reasonable ranges
    // Temperature: typical range -100 to +100 (cool to warm)
    // Tint: typical range -100 to +100 (green to magenta)
    let temp_norm = (temperature / 100.0).clamp(-1.0, 1.0);
    let tint_norm = (tint / 100.0).clamp(-1.0, 1.0);

    // Temperature adjustment (along blue-yellow axis)
    // Positive temp = warmer = more red, less blue
    // Negative temp = cooler = more blue, less red
    let r_temp = 1.0 + temp_norm * 0.15;
    let g_temp = 1.0 + temp_norm * 0.05;  // Green slightly affected
    let b_temp = 1.0 - temp_norm * 0.15;

    // Tint adjustment (along green-magenta axis)
    // Positive tint = magenta = more red + blue, less green
    // Negative tint = green = more green, less red + blue
    let r_tint = 1.0 + tint_norm * 0.1;
    let g_tint = 1.0 - tint_norm * 0.2;
    let b_tint = 1.0 + tint_norm * 0.1;

    // Apply combined adjustments
    (
        r * r_temp * r_tint,
        g * g_temp * g_tint,
        b * b_temp * b_tint,
    )
}

/// Evaluate a Catmull-Rom spline curve at position x
/// Curve points are [x, y] pairs, must be sorted by x
/// Uses "centripetal" parameterization for better behavior at boundaries
pub fn evaluate_curve(curve: &[[f32; 2]], x: f32) -> f32 {
    if curve.is_empty() {
        return x;
    }

    // Clamp x to valid range
    let x = x.clamp(curve[0][0], curve.last().unwrap()[0]);

    // Find the segment
    if curve.len() == 1 {
        return curve[0][1];
    }

    if x <= curve[0][0] {
        return curve[0][1];
    }
    if x >= curve.last().unwrap()[0] {
        return curve.last().unwrap()[1];
    }

    // Find segment index
    let mut segment = 0;
    for i in 0..curve.len() - 1 {
        if x >= curve[i][0] && x <= curve[i + 1][0] {
            segment = i;
            break;
        }
    }

    let p0 = if segment == 0 { curve[0] } else { curve[segment - 1] };
    let p1 = curve[segment];
    let p2 = curve[segment + 1];
    let p3 = if segment + 2 < curve.len() { curve[segment + 2] } else { curve[segment + 1] };

    // For boundary segments, use a modified Catmull-Rom that avoids
    // the "flat" endpoint behavior by using a symmetric tangent estimate
    let t = (x - p1[0]) / (p2[0] - p1[0]);
    let t2 = t * t;
    let t3 = t2 * t;

    // Catmull-Rom basis matrix
    // For boundaries, use a modified version that doesn't duplicate points
    let y = if segment == 0 {
        // First segment: use p0 = p1 for tangent, but adjust formula
        // This gives a more natural start without the "flat" artifact
        let p0_adj = [p1[0] - (p2[0] - p1[0]), p1[1]];  // Mirror p2 across p1
        0.5 * (
            (2.0 * p1[1]) +
            (-p0_adj[1] + p2[1]) * t +
            (2.0 * p0_adj[1] - 5.0 * p1[1] + 4.0 * p2[1] - p3[1]) * t * t +
            (-p0_adj[1] + 3.0 * p1[1] - 3.0 * p2[1] + p3[1]) * t * t * t
        )
    } else if segment + 2 >= curve.len() {
        // Last segment: use p3 = p2 for tangent, but adjust
        let p3_adj = [p2[0] + (p2[0] - p1[0]), p2[1]];  // Mirror p1 across p2
        0.5 * (
            (2.0 * p1[1]) +
            (-p0[1] + p2[1]) * t +
            (2.0 * p0[1] - 5.0 * p1[1] + 4.0 * p2[1] - p3_adj[1]) * t * t +
            (-p0[1] + 3.0 * p1[1] - 3.0 * p2[1] + p3_adj[1]) * t * t * t
        )
    } else {
        // Interior segment: standard Catmull-Rom
        0.5 * (
            (2.0 * p1[1]) +
            (-p0[1] + p2[1]) * t +
            (2.0 * p0[1] - 5.0 * p1[1] + 4.0 * p2[1] - p3[1]) * t * t +
            (-p0[1] + 3.0 * p1[1] - 3.0 * p2[1] + p3[1]) * t * t * t
        )
    };
}

/// Convert RGB to HSL
fn rgb_to_hsl(rgb: [f32; 3]) -> [f32; 3] {
    let r = rgb[0];
    let g = rgb[1];
    let b = rgb[2];

    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;

    // Lightness
    let l = (max + min) / 2.0;

    if delta < 1e-6 {
        return [0.0, 0.0, l];
    }

    // Saturation
    let s = if l <= 0.5 {
        delta / (max + min)
    } else {
        delta / (2.0 - max - min)
    };

    // Hue
    let h = if (max - r).abs() < 1e-6 {
        (g - b) / delta
    } else if (max - g).abs() < 1e-6 {
        2.0 + (b - r) / delta
    } else {
        4.0 + (r - g) / delta
    } * 60.0;

    let h = if h < 0.0 { h + 360.0 } else { h };

    [h, s, l]
}

/// Convert HSL to RGB
fn hsl_to_rgb(hsl: [f32; 3]) -> [f32; 3] {
    let h = hsl[0];
    let s = hsl[1];
    let l = hsl[2];

    if s < 1e-6 {
        return [l, l, l];
    }

    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = l - c / 2.0;

    let (r, g, b) = if h < 60.0 {
        (c, x, 0.0)
    } else if h < 120.0 {
        (x, c, 0.0)
    } else if h < 180.0 {
        (0.0, c, x)
    } else if h < 240.0 {
        (0.0, x, c)
    } else if h < 300.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };

    [r + m, g + m, b + m]
}

/// Calculate HSL qualifier mask for an RGB value
/// Returns 0.0-1.0 mask indicating how much the qualifier applies
pub fn hsl_qualifier_mask(rgb: [f32; 3], qualifier: &Qualifier) -> f32 {
    let hsl = rgb_to_hsl(rgb);
    let h = hsl[0];
    let s = hsl[1];
    let l = hsl[2];

    // Check saturation range
    if s < qualifier.saturation_min || s > qualifier.saturation_max {
        return 0.0;
    }

    // Check luma range
    if l < qualifier.luma_min || l > qualifier.luma_max {
        return 0.0;
    }

    // Check hue range with circular wrapping
    // Properly handle 0/360 boundary by computing shortest angular distance
    let hue_center = qualifier.hue_center % 360.0;
    let hue_width = qualifier.hue_width / 2.0;

    // Compute circular hue difference
    let mut hue_diff = (h - hue_center).abs();
    if hue_diff > 180.0 {
        hue_diff = 360.0 - hue_diff;
    }

    if hue_diff > hue_width {
        return 0.0;
    }

    // Soft falloff at edges
    if qualifier.softness > 0.0 {
        let edge = hue_diff / hue_width;
        let soft = 1.0 - edge;
        return soft.powf(qualifier.softness).clamp(0.0, 1.0);
    }

    1.0
}

/// Apply full grade (primary + curves + qualifiers + creative) to an RGB value
pub fn apply_grade(rgb: &[f32; 3], grade: &GradeParams) -> [f32; 3] {
    let mut result = *rgb;

    // Apply primary grading
    result = apply_primary(&result, &grade.primary);

    // Apply curves (master curve applied to all channels)
    if grade.curves.master.len() >= 2 {
        result[0] = evaluate_curve(&grade.curves.master, result[0]);
        result[1] = evaluate_curve(&grade.curves.master, result[1]);
        result[2] = evaluate_curve(&grade.curves.master, result[2]);
    }

    // Apply per-channel curves
    if grade.curves.red.len() >= 2 {
        result[0] = evaluate_curve(&grade.curves.red, result[0]);
    }
    if grade.curves.green.len() >= 2 {
        result[1] = evaluate_curve(&grade.curves.green, result[1]);
    }
    if grade.curves.blue.len() >= 2 {
        result[2] = evaluate_curve(&grade.curves.blue, result[2]);
    }

    // Apply qualifiers (selective grading)
    // For each qualifier, compute mask and apply primary adjustments blended by mask
    for qualifier in &grade.qualifiers {
        let mask = hsl_qualifier_mask(result, qualifier);
        if mask > 0.0 {
            // Apply qualifier adjustments: blend between current and primary-adjusted
            // This allows selective grading on specific color ranges
            let adjusted = apply_primary(&result, &grade.primary);
            result[0] = result[0] * (1.0 - mask) + adjusted[0] * mask;
            result[1] = result[1] * (1.0 - mask) + adjusted[1] * mask;
            result[2] = result[2] * (1.0 - mask) + adjusted[2] * mask;
        }
    }

    // Apply creative effects (placeholder for future implementation)
    // CreativeGrade fields: lut_blend, halation, grain, gate_weave, vignette

    // Clamp final result
    result[0] = result[0].clamp(0.0, 1.0);
    result[1] = result[1].clamp(0.0, 1.0);
    result[2] = result[2].clamp(0.0, 1.0);

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_primary_grade_lgg() {
        let primary = PrimaryGrade::default().with_lift([0.1, 0.0, -0.05]);
        let input = [0.5, 0.5, 0.5];
        let output = apply_primary(&input, &primary);
        // Lift affects shadows: 0.5 * (1 - 0.5) + 0.1 ≈ 0.35
        assert!((output[0] - 0.35).abs() < 0.02);
    }

    #[test]
    fn test_contrast_pivot() {
        let primary = PrimaryGrade::default()
            .with_contrast(1.5)
            .with_pivot(0.5);
        let input = [0.5, 0.5, 0.5];
        let output = apply_primary(&input, &primary);
        // At pivot point, contrast has no effect
        assert!((output[0] - 0.5).abs() < 0.01);

        let input_below = [0.25, 0.25, 0.25];
        let output_below = apply_primary(&input_below, &primary);
        assert!(output_below[0] < 0.25);

        let input_above = [0.75, 0.75, 0.75];
        let output_above = apply_primary(&input_above, &primary);
        assert!(output_above[0] > 0.75);
    }

    #[test]
    fn test_catmull_rom() {
        // Identity curve
        let curve = vec![[0.0, 0.0], [1.0, 1.0]];
        assert!((evaluate_curve(&curve, 0.0) - 0.0).abs() < 0.001);
        assert!((evaluate_curve(&curve, 0.5) - 0.5).abs() < 0.001);
        assert!((evaluate_curve(&curve, 1.0) - 1.0).abs() < 0.001);

        // Quadratic-like curve
        let curve = vec![[0.0, 0.0], [0.5, 0.25], [1.0, 1.0]];
        assert!((evaluate_curve(&curve, 0.0) - 0.0).abs() < 0.01);
        assert!((evaluate_curve(&curve, 1.0) - 1.0).abs() < 0.01);
    }

    #[test]
    fn test_hsl_qualifier() {
        let qualifier = Qualifier {
            hue_center: 0.0,
            hue_width: 30.0,
            saturation_min: 0.2,
            saturation_max: 1.0,
            luma_min: 0.0,
            luma_max: 1.0,
            softness: 5.0,
        };

        // Pure red
        let mask = hsl_qualifier_mask([1.0, 0.0, 0.0], &qualifier);
        assert!(mask > 0.9);

        // Cyan
        let mask = hsl_qualifier_mask([0.0, 1.0, 1.0], &qualifier);
        assert!(mask < 0.1);

        // Gray
        let mask = hsl_qualifier_mask([0.5, 0.5, 0.5], &qualifier);
        assert!(mask < 0.1);
    }
}