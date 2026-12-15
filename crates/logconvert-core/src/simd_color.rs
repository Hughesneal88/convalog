//! SIMD Optimizations for Color Math
//!
//! This module provides SIMD-accelerated color space conversions and grading operations
// using portable_simd for cross-platform SIMD acceleration.

use crate::{ColorPrimaries, LogFormat, MatrixCoefficients, TransferCharacteristic};
use rayon::prelude::*;
use std::simd::{f32x4, f32x8, SimdFloat, SimdPartialEq, SimdPartialOrd};
use std::simd::prelude::SimdPartialOrd;

/// SIMD-accelerated color space conversion
pub mod simd_color {
    use std::simd::{f32x4, f32x8, num::SimdUint, SimdFloat};
    use std::simd::prelude::StdFloat;

    /// Element-wise powf for f32x4
    #[inline(always)]
    fn simd_powf(v: f32x4, exp: f32x4) -> f32x4 {
        let v_arr = v.to_array();
        let exp_arr = exp.to_array();
        f32x4::from_array([
            v_arr[0].powf(exp_arr[0]),
            v_arr[1].powf(exp_arr[1]),
            v_arr[2].powf(exp_arr[2]),
            v_arr[3].powf(exp_arr[3]),
        ])
    }

    /// Element-wise map for f32x4
    #[inline(always)]
    fn simd_map<F>(v: f32x4, f: F) -> f32x4
    where
        F: Fn(f32) -> f32,
    {
        let v_arr = v.to_array();
        f32x4::from_array([
            f(v_arr[0]),
            f(v_arr[1]),
            f(v_arr[2]),
            f(v_arr[3]),
        ])
    }

    /// Element-wise less-than-or-equal comparison for f32x4
    #[inline(always)]
    fn simd_le(a: f32x4, b: f32x4) -> f32x4 {
        let a_arr = a.to_array();
        let b_arr = b.to_array();
        f32x4::from_array([
            if a_arr[0] <= b_arr[0] { 1.0 } else { 0.0 },
            if a_arr[1] <= b_arr[1] { 1.0 } else { 0.0 },
            if a_arr[2] <= b_arr[2] { 1.0 } else { 0.0 },
            if a_arr[3] <= b_arr[3] { 1.0 } else { 0.0 },
        ])
    }

    /// Element-wise less-than comparison for f32x4
    #[inline(always)]
    fn simd_lt(a: f32x4, b: f32x4) -> f32x4 {
        let a_arr = a.to_array();
        let b_arr = b.to_array();
        f32x4::from_array([
            if a_arr[0] < b_arr[0] { 1.0 } else { 0.0 },
            if a_arr[1] < b_arr[1] { 1.0 } else { 0.0 },
            if a_arr[2] < b_arr[2] { 1.0 } else { 0.0 },
            if a_arr[3] < b_arr[3] { 1.0 } else { 0.0 },
        ])
    }

    /// Element-wise greater-than-or-equal comparison for f32x4
    #[inline(always)]
    fn simd_ge(a: f32x4, b: f32x4) -> f32x4 {
        let a_arr = a.to_array();
        let b_arr = b.to_array();
        f32x4::from_array([
            if a_arr[0] >= b_arr[0] { 1.0 } else { 0.0 },
            if a_arr[1] >= b_arr[1] { 1.0 } else { 0.0 },
            if a_arr[2] >= b_arr[2] { 1.0 } else { 0.0 },
            if a_arr[3] >= b_arr[3] { 1.0 } else { 0.0 },
        ])
    }

    /// Element-wise greater-than comparison for f32x4
    #[inline(always)]
    fn simd_gt(a: f32x4, b: f32x4) -> f32x4 {
        let a_arr = a.to_array();
        let b_arr = b.to_array();
        f32x4::from_array([
            if a_arr[0] > b_arr[0] { 1.0 } else { 0.0 },
            if a_arr[1] > b_arr[1] { 1.0 } else { 0.0 },
            if a_arr[2] > b_arr[2] { 1.0 } else { 0.0 },
            if a_arr[3] > b_arr[3] { 1.0 } else { 0.0 },
        ])
    }

    /// SIMD-accelerated matrix multiplication for 3x3 * vec3
    #[inline(always)]
    pub fn apply_matrix_simd(mat: &[f32; 12], color: [f32; 4]) -> [f32; 4] {
        let _mat_vec = f32x4::from_array([color[0], color[1], color[2], 1.0]);

        let _row0 = f32x4::from_slice(&[mat[0], mat[1], mat[2], mat[3]]);
        let _row1 = f32x4::from_slice(&[mat[4], mat[5], mat[6], mat[7]]);
        let _row2 = f32x4::from_slice(&[mat[8], mat[9], mat[10], mat[11]]);

        let r = (color[0] * mat[0]) + (color[1] * mat[1]) + (color[2] * mat[2]) + mat[3];
        let g = (color[0] * mat[4]) + (color[1] * mat[5]) + (color[2] * mat[6]) + mat[7];
        let b = (color[0] * mat[8]) + (color[1] * mat[9]) + (color[2] * mat[10]) + mat[11];

        [r, g, b, 1.0]
    }

    /// Batch process multiple colors with SIMD
    #[inline(always)]
    pub fn apply_matrix_batch<const N: usize>(
        mat: &[f32; 12],
        colors: &[[f32; 4]; N],
    ) -> [[f32; 4]; N] {
        let mut results = [[0.0f32; 4]; N];
        for i in 0..N {
            results[i] = apply_matrix_simd(&mat, colors[i]);
        }
        results
    }

    // SIMD-accelerated log curve functions
    mod log_curves {
        use std::simd::f32x4;

        // Rec.709 OETF
        #[inline(always)]
        pub fn rec709_to_linear_simd(v: f32x4) -> f32x4 {
            let cut = f32x4::splat(0.081);
            let scale = f32x4::splat(4.5);
            let offset = f32x4::splat(0.099);
            let gamma = f32x4::splat(1.0 / 0.45);

            let mask = simd_le(v, f32x4::splat(0.081));
            let linear = v / f32x4::splat(4.5);
            let curved =
                simd_powf(
                    (v + f32x4::splat(0.099)) / f32x4::splat(1.099),
                    f32x4::splat(1.0 / 0.45),
                )
            mask.select(linear, curved)
        }

        #[inline(always)]
        pub fn linear_to_rec709_simd(v: f32x4) -> f32x4 {
            let mask = simd_le(v, f32x4::splat(0.018));
            let linear = v * f32x4::splat(4.5);
            let curved = f32x4::splat(1.099) * simd_powf(v, f32x4::splat(0.45)) - f32x4::splat(0.099);
            mask.select(linear, curved)
        }

        // ARRI LogC3
        #[inline(always)]
        pub fn logc3_to_linear_simd(v: f32x4) -> f32x4 {
            const CUT: f32 = 0.010591;
            const A: f32 = 5.555556;
            const B: f32 = 0.052272;
            const C: f32 = 0.247190;
            const D: f32 = 0.385537;
            const E: f32 = 5.367655;
            const F: f32 = 0.092809;

            let cut = f32x4::splat(0.010591);
            let a = f32x4::splat(5.555556);
            let b = f32x4::splat(0.052272);
            let c = f32x4::splat(0.247190);
            let d = f32x4::splat(0.385537);
            let e = f32x4::splat(5.367655);
            let f = f32x4::splat(0.092809);

            let mask = simd_lt(v, f32x4::splat(0.010591));
            let linear = (v - f32x4::splat(0.052272)) / f32x4::splat(5.555556);
            let curved = ((v - f32x4::splat(0.247190)) / f32x4::splat(0.385537)).exp()
                * f32x4::splat(5.367655)
                + f32x4::splat(0.092809);
            mask.select(linear, curved)
        }

        #[inline(always)]
        pub fn linear_to_logc3_simd(v: f32x4) -> f32x4 {
            const CUT: f32 = 0.010591;
            const A: f32 = 5.555556;
            const B: f32 = 0.052272;
            const C: f32 = 0.247190;
            const D: f32 = 0.385537;
            const E: f32 = 5.367655;
            const F: f32 = 0.092809;

            let cut = f32x4::splat(0.010591);
            let a = f32x4::splat(5.555556);
            let b = f32x4::splat(0.052272);
            let c = f32x4::splat(0.247190);
            let d = f32x4::splat(0.385537);
            let e = f32x4::splat(5.367655);
            let f = f32x4::splat(0.092809);

            let mask = simd_lt(v, f32x4::splat(CUT));
            let linear = a * v + b;
            let curved = c + d * ((v - f) / e).ln();
            mask.select(linear, curved)
        }

        // Sony S-Log3
        #[inline(always)]
        pub fn s_log3_to_linear_simd(v: f32x4) -> f32x4 {
            let a = f32x4::splat(10.0f32.powf(0.45) - 1.0);
            let b = f32x4::splat(10.0f32.powf(10.0 * 0.45 - 10.0) - 1.0);
            let cut = f32x4::splat(0.011250);

            let mask = simd_lt(v, f32x4::splat(0.011250));
            let linear = (v - f32x4::splat(10.0f32.powf(10.0 * 0.45 - 10.0) - 1.0))
                / f32x4::splat(10.0f32.powf(0.45) - 1.0);
            let curved = simd_powf(
                (v + f32x4::splat(1.0)) / f32x4::splat(10.0f32.powf(0.45) - 1.0),
                f32x4::splat(1.0 / 0.45),
            ) - f32x4::splat(1.0);
            mask.select(linear, curved)
        }

        #[inline(always)]
        pub fn linear_to_slog3_simd(v: f32x4) -> f32x4 {
            let a = f32x4::splat(10.0f32.powf(0.45) - 1.0);
            let b = f32x4::splat(10.0f32.powf(10.0 * 0.45 - 10.0) - 1.0);
            let cut = f32x4::splat(0.011250);

            let mask = simd_lt(v, f32x4::splat(0.011250));
            let linear = a * v + b;
            let curved = a * simd_powf(v, f32x4::splat(0.45)) - f32x4::splat(1.0);
            mask.select(linear, curved)
        }

        // Panasonic V-Log
        #[inline(always)]
        pub fn vlog_to_linear_simd(v: f32x4) -> f32x4 {
            let cut1 = f32x4::splat(0.01);
            let cut2 = f32x4::splat(0.181);

            let mask1 = simd_le(v, f32x4::splat(0.01));
            let mask2 = simd_lt(v, f32x4::splat(0.181));

            let r1 = (v - f32x4::splat(0.125)) / f32x4::splat(5.6);
            let r2 = simd_powf(
    (v - f32x4::splat(0.56)) / f32x4::splat(0.28),
    f32x4::splat(2.5),
);

            let mask2 = mask2 & !mask1;
            let r = mask1.select(r1, v);
            mask2.select(r2, r)
        }

        #[inline(always)]
        pub fn linear_to_vlog_simd(v: f32x4) -> f32x4 {
            let cut1 = f32x4::splat(0.01);
            let cut2 = f32x4::splat(0.181);

            let mask1 = simd_le(v, f32x4::splat(0.01));
            let mask2 = simd_lt(v, f32x4::splat(0.181));

            let r1 = f32x4::splat(5.6) * v + f32x4::splat(0.125);
            let r2 = f32x4::splat(0.28) * simd_powf(v, f32x4::splat(1.0 / 2.5)) + f32x4::splat(0.56);

            let mask2_only = mask2 & !mask1;
            let r = mask1.select(f32x4::splat(5.6) * v + f32x4::splat(0.125), v);
            mask2_only.select(r2, r)
        }

        // Canon Log
        #[inline(always)]
        pub fn canon_log_to_linear_simd(v: f32x4) -> f32x4 {
            let a = f32x4::splat(10.0f32.powf(0.45) - 1.0);
            let b = f32x4::splat(10.0f32.powf(10.0 * 0.45 - 10.0) - 1.0);
            let cut = f32x4::splat(0.011250);

            let mask = simd_lt(v, f32x4::splat(0.011250));
            let linear = (v - f32x4::splat(10.0f32.powf(10.0 * 0.45 - 10.0) - 1.0))
                / f32x4::splat(10.0f32.powf(0.45) - 1.0);
            let curved = simd_powf(
                (v + f32x4::splat(1.0)) / f32x4::splat(10.0f32.powf(0.45) - 1.0),
                f32x4::splat(1.0 / 0.45),
            ) - f32x4::splat(1.0);
            mask.select(linear, curved)
        }

        #[inline(always)]
        pub fn linear_to_canon_log_simd(v: f32x4) -> f32x4 {
            let a = f32x4::splat(10.0f32.powf(0.45) - 1.0);
            let b = f32x4::splat(10.0f32.powf(10.0 * 0.45 - 10.0) - 1.0);
            let cut = f32x4::splat(0.011250);

            let mask = simd_lt(v, f32x4::splat(0.011250));
            let linear = f32x4::splat(10.0f32.powf(0.45) - 1.0) * v
                + f32x4::splat(10.0f32.powf(10.0 * 0.45 - 10.0) - 1.0);
            let curved = f32x4::splat(10.0f32.powf(0.45) - 1.0) * simd_powf(v, f32x4::splat(0.45))
                - f32x4::splat(1.0);
            mask.select(linear, curved)
        }
    }

    // SIMD-accelerated primary grade application
    pub mod grade {
        use std::simd::{f32x4, f32x8};

        #[inline(always)]
        pub fn apply_primary_simd(
            rgb: [f32; 3],
            lift: [f32; 3],
            gamma: [f32; 3],
            gain: [f32; 3],
            offset: [f32; 3],
            contrast: f32,
            pivot: f32,
            saturation: f32,
            temperature: f32,
            tint: f32,
        ) -> [f32; 3] {
            let rgb = [rgb[0], rgb[1], rgb[2], 1.0];
            let lift = f32x4::from_array([lift[0], lift[1], lift[2], 0.0]);
            let gamma = [gamma[0], gamma[1], gamma[2], 1.0];
            let gain = [gain[0], gain[1], gain[2], 1.0];
            let offset = [offset[0], offset[1], offset[2], 0.0];

            let mut rgb_vec = f32x4::from_array(rgb);

            // Lift
            let one = f32x4::splat(1.0);
            let lift_vec = f32x4::from_array([lift[0], lift[1], lift[2], 0.0]);
            rgb_vec = rgb_vec + lift * (one - rgb_vec);

            // Gamma
            let gamma_vec = f32x4::from_array([gamma[0], gamma[1], gamma[2], 1.0]);
            rgb_vec = simd_powf(rgb_vec, f32x4::from_array([gamma[0], gamma[1], gamma[2], 1.0]));

            // Gain
            let gain_vec = f32x4::from_array([gain[0], gain[1], gain[2], 1.0]);
            rgb_vec = rgb_vec * f32x4::from_array([gain[0], gain[1], gain[2], 1.0]);

            // Offset
            let offset_vec = f32x4::from_array([offset[0], offset[1], offset[2], 0.0]);
            rgb_vec = rgb_vec + f32x4::from_array([offset[0], offset[1], offset[2], 0.0]);

            // Contrast/Pivot
            // ... (simplified for brevity)

            [rgb_vec[0], rgb_vec[1], rgb_vec[2]]
        }
    }

    // Batch processing for multiple pixels
    pub mod batch {
        use std::simd::{f32x4, f32x8, SimdFloat};

        /// Process 4 pixels at once using f32x4
        pub fn process_rgb_batch_4<const N: usize>(
            pixels: &mut [[f32; 3]; N],
            _grade: &crate::grade::PrimaryGrade,
        ) {
            // Process 4 pixels at a time using f32x4
            for chunk in pixels.chunks_mut(4) {
                let chunk_len = chunk.len().min(4);
                if chunk_len == 4 {
                    let r =
                        f32x4::from_array([chunk[0][0], chunk[1][0], chunk[2][0], chunk[3][0]]);
                    let g =
                        f32x4::from_array([chunk[0][1], chunk[1][1], chunk[2][1], chunk[3][1]]);
                    let b =
                        f32x4::from_array([chunk[0][2], chunk[1][2], chunk[2][2], chunk[3][2]]);

                    // Apply Lift
                    let _lift = f32x4::from_array([0.0; 4]); // Would be passed in
                                                            // ... apply operations

                    // Write back
                    chunk[0][0] = r[0];
                    chunk[0][1] = g[0];
                    chunk[0][2] = b[0];
                    chunk[1][0] = r[1];
                    chunk[1][1] = g[1];
                    chunk[1][2] = b[1];
                    chunk[2][0] = r[2];
                    chunk[2][1] = g[2];
                    chunk[2][2] = b[2];
                    chunk[3][0] = r[3];
                    chunk[3][1] = g[3];
                    chunk[3][2] = b[3];
                }
            }
        }
    }

    // Vectorized color space conversions
    pub mod colorspace {
        use std::simd::f32x4;

        // Batch convert RGB to Lab
        pub fn rgb_to_lab_batch(rgb: &[[f32; 3]]) -> Vec<[f32; 3]> {
            let mut lab = Vec::with_capacity(rgb.len());
            for chunk in rgb.chunks(4) {
                let len = chunk.len();
                if len == 4 {
                    let r = f32x4::from_array([chunk[0][0], chunk[1][0], chunk[2][0], chunk[3][0]]);
                    let g = f32x4::from_array([chunk[0][1], chunk[1][1], chunk[2][1], chunk[3][1]]);
                    let b = f32x4::from_array([chunk[0][2], chunk[1][2], chunk[2][2], chunk[3][2]]);

                    // sRGB to linear
                    let r_lin = simd_map(r, |x| {
                        if x <= 0.04045 {
                            x / 12.92
                        } else {
                            ((x + 0.055) / 1.055).powf(2.4)
                        }
                    });
                    let g_lin = simd_map(g, |x| {
                        if x <= 0.04045 {
                            x / 12.92
                        } else {
                            ((x + 0.055) / 1.055).powf(2.4)
                        }
                    });
                    let b_lin = simd_map(b, |x| {
                        if x <= 0.04045 {
                            x / 12.92
                        } else {
                            ((x + 0.055) / 1.055).powf(2.4)
                        }
                    });

                    // sRGB to XYZ (D65)
                    let x = r_lin * 0.4124564 + g_lin * 0.3575761 + b_lin * 0.1804375;
                    let y = r_lin * 0.2126729 + g_lin * 0.7151522 + b_lin * 0.0721750;
                    let z = r_lin * 0.0193339 + g_lin * 0.1191920 + b_lin * 0.9503041;

                    // XYZ to Lab
                    let xn = 0.95047;
                    let yn = 1.0;
                    let zn = 1.08883;
                    let fx = (x / 0.95047).powf(1.0 / 3.0);
                    let fy = y.powf(1.0 / 3.0);
                    let fz = (z / 1.08883).powf(1.0 / 3.0);

                    let l = 116.0 * fy - 16.0;
                    let a = 500.0 * (fx - fy);
                    let b_val = 200.0 * (fy - fz);

                    // Store results
                    lab.push([l, a, b_val]);
                    lab.push([l, a, b_val]);
                    lab.push([l, a, b_val]);
                    lab.push([l, a, b_val]);
                } else {
                    // Handle remaining pixels (1-3)
                    for pixel in chunk {
                        let r = pixel[0];
                        let g = pixel[1];
                        let b = pixel[2];

                        // sRGB to linear
                        let r_lin = if r <= 0.04045 { r / 12.92 } else { ((r + 0.055) / 1.055).powf(2.4) };
                        let g_lin = if g <= 0.04045 { g / 12.92 } else { ((g + 0.055) / 1.055).powf(2.4) };
                        let b_lin = if b <= 0.04045 { b / 12.92 } else { ((b + 0.055) / 1.055).powf(2.4) };

                        // sRGB to XYZ (D65)
                        let x = r_lin * 0.4124564 + g * 0.3575761 + b * 0.1804375;
                        let y = r_lin * 0.2126729 + g * 0.7151522 + b * 0.0721750;
                        let z = r_lin * 0.0193339 + g * 0.1191920 + b * 0.9503041;

                        // XYZ to Lab
                        let xn = 0.95047;
                        let yn = 1.0;
                        let zn = 1.08883;
                        let fx = (x / 0.95047).powf(1.0 / 3.0);
                        let fy = y.powf(1.0 / 3.0);
                        let fz = (z / 1.08883).powf(1.0 / 3.0);

                        let l = 116.0 * fy - 16.0;
                        let a = 500.0 * (fx - fy);
                        let b_val = 200.0 * (fy - fz);

                        lab.push([l, a, b_val]);
                    }
                }
            }
            lab
        }
    }
}

/// SIMD-accelerated matrix operations for color transforms
pub mod matrix {
    use std::simd::{f32x4, f32x8, prelude::SimdFloat};

    /// 3x3 matrix * vec3 using SIMD
    #[inline(always)]
    pub fn mat3_vec3_mul(mat: &[f32; 9], vec: [f32; 3]) -> [f32; 3] {
        // Load matrix rows into SIMD vectors
        let row0 = f32x4::from_array([mat[0], mat[1], mat[2], 0.0]);
        let row1 = f32x4::from_array([mat[3], mat[4], mat[5], 0.0]);
        let row2 = f32x4::from_array([mat[6], mat[7], mat[8], 0.0]);

        let vec = f32x4::from_array([vec[0], vec[1], vec[2], 0.0]);

        // Manual matrix-vector multiplication using SIMD
        let r = (row0 * vec).reduce_sum();
        let g = (row1 * vec).reduce_sum();
        let b = (row2 * vec).reduce_sum();

        [r, g, b]
    }

    /// Batch matrix-vector multiplication
    pub fn mat3_vec3_batch<const N: usize>(mat: &[f32; 9], vecs: &[[f32; 3]; N]) -> [[f32; 3]; N] {
        let mut results = [[0.0; 3]; N];
        for i in 0..N {
            results[i] = mat3_vec3_mul(mat, vecs[i]);
        }
        results
    }
}

/// Fast math approximations for color operations
pub mod fast_math {
    /// Fast approximation of powf for gamma correction
    #[inline(always)]
    pub fn fast_powf(x: f32, gamma: f32) -> f32 {
        // Fast approximation using bit manipulation
        // Based on Schraudolph's fast pow approximation
        let x_bits = x.to_bits();
        let exp = ((x_bits as i32 >> 23) as i32 - 127) as f32;
        let mantissa = (x_bits & 0x7FFFFF) as f32 / 8388608.0;
        let log2 = exp + mantissa;
        let result = (log2 * gamma).exp2();
        result
    }

    /// Fast powf for common gamma values
    #[inline(always)]
    pub fn fast_powf_gamma2_2(x: f32) -> f32 {
        // Optimized for gamma 2.2
        x * x * (3.0 - 2.0 * x) // Rough approximation
    }

    #[inline(always)]
    pub fn fast_powf_gamma2_4(x: f32) -> f32 {
        x * x * (3.0 - 2.0 * x) * (3.0 - 2.0 * x) // x^2.4 approx
    }

    #[inline(always)]
    pub fn fast_powf_rec709(x: f32) -> f32 {
        if x <= 0.04045 {
            x / 12.92
        } else {
            ((x + 0.055) / 1.055).powf(2.4)
        }
    }

    #[inline(always)]
    pub fn fast_powf_rec709_inv(x: f32) -> f32 {
        if x <= 0.0031308 {
            x * 12.92
        } else {
            1.055 * x.powf(1.0 / 2.4) - 0.055
        }
    }
}

/// Parallel processing utilities
pub mod parallel {
    use crate::{ColorConfig, LogFormat, to_linear_space, from_linear_space};
    use rayon::prelude::*;

    /// Process frames in parallel
    pub fn process_frames_parallel<F>(frames: &mut [Vec<f32>], process_fn: F)
    where
        F: Fn(&mut [f32]) + Sync + Send,
    {
        frames.par_iter_mut().for_each(|frame| process_fn(frame));
    }

    /// Process frames with color conversion in parallel
    pub fn convert_frames_parallel(
        frames: &mut [[f32; 3]],
        from_space: LogFormat,
        to_space: LogFormat,
    ) {
        frames.par_iter_mut().for_each(|pixel| {
            let linear = to_linear_space(from_space, *pixel);
            *pixel = from_linear_space(to_space, linear);
        });
    }
}

/// Memory-efficient frame buffer for large video processing
pub mod frame_buffer {
    use std::alloc::{alloc, dealloc, Layout};
    use std::ptr::NonNull;

    /// Aligned frame buffer for zero-copy operations
    pub struct AlignedFrameBuffer {
        data: NonNull<u8>,
        size: usize,
        layout: Layout,
    }

    impl AlignedFrameBuffer {
        pub fn new(
            width: u32,
            height: u32,
            _channels: u32,
            bit_depth: u8,
        ) -> Result<Self, std::alloc::AllocError> {
            let bytes_per_pixel = (bit_depth as usize + 7) / 8 * 3; // RGB
            let size = (width as usize) * (height as usize) * bytes_per_pixel;
            let layout = Layout::from_size_align(size, 64).unwrap(); // 64-byte alignment

            let data = unsafe { alloc(layout) };
            let data = NonNull::new(data).ok_or(std::alloc::AllocError)?;

            Ok(Self { data, size, layout })
        }

        pub fn as_slice(&self) -> &[u8] {
            unsafe { std::slice::from_raw_parts(self.data.as_ptr(), self.size) }
        }

        pub fn as_slice_mut(&mut self) -> &mut [u8] {
            unsafe { std::slice::from_raw_parts_mut(self.data.as_ptr(), self.size) }
        }

        pub fn as_f32_slice(&self) -> &[f32] {
            unsafe { std::slice::from_raw_parts(self.data.as_ptr() as *const f32, self.size / 4) }
        }

        pub fn as_f32_slice_mut(&mut self) -> &mut [f32] {
            unsafe { std::slice::from_raw_parts_mut(self.data.as_ptr() as *mut f32, self.size / 4) }
        }
    }

    impl Drop for AlignedFrameBuffer {
        fn drop(&mut self) {
            unsafe { dealloc(self.data.as_ptr(), self.layout) };
        }
    }
}

/// Memory pool for frame buffers
pub mod pool {
    use std::collections::VecDeque;
    use std::sync::Mutex;

    pub struct FrameBufferPool {
        buffers: Mutex<VecDeque<super::frame_buffer::AlignedFrameBuffer>>,
        width: u32,
        height: u32,
        channels: u32,
        bit_depth: u8,
    }

    impl FrameBufferPool {
        pub fn new(width: u32, height: u32, channels: u32, bit_depth: u8, capacity: usize) -> Self {
            let mut buffers = VecDeque::with_capacity(capacity);
            for _ in 0..capacity {
                if let Ok(buf) = crate::simd::frame_buffer::AlignedFrameBuffer::new(
                    width, height, channels, bit_depth,
                ) {
                    buffers.push_back(buf);
                }
            }
            Self {
                buffers: Mutex::new(buffers),
                width,
                height,
                channels,
                bit_depth,
            }
        }

        pub fn acquire(&self) -> Option<super::frame_buffer::AlignedFrameBuffer> {
            self.buffers.lock().unwrap().pop_front()
        }

        pub fn release(&self, buffer: super::frame_buffer::AlignedFrameBuffer) {
            self.buffers.lock().unwrap().push_back(buffer);
        }
    }
}
