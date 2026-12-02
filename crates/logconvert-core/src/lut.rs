//! 3D and 1D LUT (Look-Up Table) structures and interpolation

use crate::error::{LogConvertError, Result};
use serde::{Deserialize, Serialize};
use std::ops::Index;

/// 3D LUT with tetrahedral interpolation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Lut3D {
    /// LUT grid size (e.g., 17, 33, 65)
    pub size: u32,
    /// Flattened 3D data: size^3 entries of [R, G, B]
    /// Indexed as: data[z * size * size + y * size + x]
    pub data: Vec<[f32; 3]>,
    /// Domain minimum (input range)
    pub domain_min: [f32; 3],
    /// Domain maximum (input range)
    pub domain_max: [f32; 3],
}

impl Lut3D {
    /// Create a new 3D LUT
    pub fn new(size: u32, data: Vec<[f32; 3]>, domain_min: [f32; 3], domain_max: [f32; 3]) -> Self {
        assert_eq!(
            data.len(),
            (size * size * size) as usize,
            "Data size must match size^3"
        );
        // Validate domain: min < max for each component
        for i in 0..3 {
            assert!(
                domain_min[i] < domain_max[i],
                "domain_min[{}] must be < domain_max[{}]",
                i,
                i
            );
        }
        Self {
            size,
            data,
            domain_min,
            domain_max,
        }
    }

    /// Create an identity 3D LUT
    pub fn identity(size: u32) -> Self {
        let mut data = Vec::with_capacity((size * size * size) as usize);
        for z in 0..size {
            for y in 0..size {
                for x in 0..size {
                    let r = x as f32 / (size - 1) as f32;
                    let g = y as f32 / (size - 1) as f32;
                    let b = z as f32 / (size - 1) as f32;
                    data.push([r, g, b]);
                }
            }
        }
        Self::new(size, data, [0.0, 0.0, 0.0], [1.0, 1.0, 1.0])
    }

    /// Get the linear index for a 3D coordinate
    fn index(&self, x: u32, y: u32, z: u32) -> usize {
        (z * self.size * self.size + y * self.size + x) as usize
    }

    /// Get value at integer coordinates (no interpolation)
    pub fn get(&self, x: u32, y: u32, z: u32) -> [f32; 3] {
        self.data[self.index(
            x.clamp(0, self.size - 1),
            y.clamp(0, self.size - 1),
            z.clamp(0, self.size - 1),
        )]
    }

    /// Normalize input RGB to [0, 1] range based on domain
    fn normalize(&self, rgb: [f32; 3]) -> [f32; 3] {
        [
            (rgb[0] - self.domain_min[0]) / (self.domain_max[0] - self.domain_min[0]),
            (rgb[1] - self.domain_min[1]) / (self.domain_max[1] - self.domain_min[1]),
            (rgb[2] - self.domain_min[2]) / (self.domain_max[2] - self.domain_min[2]),
        ]
    }

    /// Denormalize output RGB from [0, 1] range based on domain
    fn denormalize(&self, rgb: [f32; 3]) -> [f32; 3] {
        [
            rgb[0] * (self.domain_max[0] - self.domain_min[0]) + self.domain_min[0],
            rgb[1] * (self.domain_max[1] - self.domain_min[1]) + self.domain_min[1],
            rgb[2] * (self.domain_max[2] - self.domain_min[2]) + self.domain_min[2],
        ]
    }

    /// Trilinear interpolation (fallback)
    pub fn interpolate_trilinear(&self, rgb: [f32; 3]) -> [f32; 3] {
        let norm = self.normalize(rgb);

        // Clamp to valid range
        let r = norm[0].clamp(0.0, 1.0);
        let g = norm[1].clamp(0.0, 1.0);
        let b = norm[2].clamp(0.0, 1.0);

        // Convert to grid coordinates
        let max_idx = (self.size - 1) as f32;
        let x = r * max_idx;
        let y = g * max_idx;
        let z = b * max_idx;

        let x0 = x.floor() as u32;
        let y0 = y.floor() as u32;
        let z0 = z.floor() as u32;
        let x1 = (x0 + 1).min(self.size - 1);
        let y1 = (y0 + 1).min(self.size - 1);
        let z1 = (z0 + 1).min(self.size - 1);

        let xd = x - x0 as f32;
        let yd = y - y0 as f32;
        let zd = z - z0 as f32;

        // Get 8 corner values
        let c000 = self.get(x0, y0, z0);
        let c100 = self.get(x1, y0, z0);
        let c010 = self.get(x0, y1, z0);
        let c110 = self.get(x1, y1, z0);
        let c001 = self.get(x0, y0, z1);
        let c101 = self.get(x1, y0, z1);
        let c011 = self.get(x0, y1, z1);
        let c111 = self.get(x1, y1, z1);

        // Interpolate along X
        let c00 = lerp3(c000, c100, xd);
        let c10 = lerp3(c010, c110, xd);
        let c01 = lerp3(c001, c101, xd);
        let c11 = lerp3(c011, c111, xd);

        // Interpolate along Y
        let c0 = lerp3(c00, c10, yd);
        let c1 = lerp3(c01, c11, yd);

        // Interpolate along Z
        let result = lerp3(c0, c1, zd);

        self.denormalize(result)
    }

    /// Tetrahedral interpolation (higher quality, no banding)
    /// Uses standard 6-tetrahedron decomposition of the cube based on ordering of xd, yd, zd
    pub fn interpolate_tetrahedral(&self, rgb: [f32; 3]) -> [f32; 3] {
        let norm = self.normalize(rgb);

        // Clamp to valid range
        let r = norm[0].clamp(0.0, 1.0);
        let g = norm[1].clamp(0.0, 1.0);
        let b = norm[2].clamp(0.0, 1.0);

        // Convert to grid coordinates
        let max_idx = (self.size - 1) as f32;
        let x = r * max_idx;
        let y = g * max_idx;
        let z = b * max_idx;

        let x0 = x.floor() as u32;
        let y0 = y.floor() as u32;
        let z0 = z.floor() as u32;
        let x1 = (x0 + 1).min(self.size - 1);
        let y1 = (y0 + 1).min(self.size - 1);
        let z1 = (z0 + 1).min(self.size - 1);

        let xd = x - x0 as f32;
        let yd = y - y0 as f32;
        let zd = z - z0 as f32;

        // Get 8 corner values
        let c000 = self.get(x0, y0, z0);
        let c100 = self.get(x1, y0, z0);
        let c010 = self.get(x0, y1, z0);
        let c110 = self.get(x1, y1, z0);
        let c001 = self.get(x0, y0, z1);
        let c101 = self.get(x1, y0, z1);
        let c011 = self.get(x0, y1, z1);
        let c111 = self.get(x1, y1, z1);

        // Standard 6-tetrahedron interpolation
        // The cube is divided into 6 tetrahedra based on the ordering of xd, yd, zd
        // There are 6 possible orderings (3! = 6)
        let result = if xd >= yd && yd >= zd {
            // Order: xd >= yd >= zd
            // Tetrahedron: 000, 100, 110, 111
            let t0 = c000;
            let t1 = lerp3(c000, c100, xd);
            let t2 = lerp3(c100, c110, yd);
            let t3 = lerp3(c110, c111, zd);
            lerp3(lerp3(t0, t1, xd), lerp3(t2, t3, yd), zd)
        } else if xd >= zd && zd >= yd {
            // Order: xd >= zd >= yd
            // Tetrahedron: 000, 100, 101, 111
            let t0 = c000;
            let t1 = lerp3(c000, c100, xd);
            let t2 = lerp3(c100, c101, zd);
            let t3 = lerp3(c101, c111, yd);
            lerp3(lerp3(t0, t1, xd), lerp3(t2, t3, zd), yd)
        } else if yd >= xd && xd >= zd {
            // Order: yd >= xd >= zd
            // Tetrahedron: 000, 010, 110, 111
            let t0 = c000;
            let t1 = lerp3(c000, c010, yd);
            let t2 = lerp3(c010, c110, xd);
            let t3 = lerp3(c110, c111, zd);
            lerp3(lerp3(t0, t1, yd), lerp3(t2, t3, xd), zd)
        } else if yd >= zd && zd >= xd {
            // Order: yd >= zd >= xd
            // Tetrahedron: 000, 010, 011, 111
            let t0 = c000;
            let t1 = lerp3(c000, c010, yd);
            let t2 = lerp3(c010, c011, zd);
            let t3 = lerp3(c011, c111, xd);
            lerp3(lerp3(t0, t1, yd), lerp3(t2, t3, zd), xd)
        } else if zd >= xd && xd >= yd {
            // Order: zd >= xd >= yd
            // Tetrahedron: 000, 001, 101, 111
            let t0 = c000;
            let t1 = lerp3(c000, c001, zd);
            let t2 = lerp3(c001, c101, xd);
            let t3 = lerp3(c101, c111, yd);
            lerp3(lerp3(t0, t1, zd), lerp3(t2, t3, xd), yd)
        } else {
            // Order: zd >= yd >= xd
            // Tetrahedron: 000, 001, 011, 111
            let t0 = c000;
            let t1 = lerp3(c000, c001, zd);
            let t2 = lerp3(c001, c011, yd);
            let t3 = lerp3(c011, c111, xd);
            lerp3(lerp3(t0, t1, zd), lerp3(t2, t3, yd), xd)
        };

        self.denormalize(result)
    }

    /// Main interpolation method - uses tetrahedral by default
    pub fn interpolate(&self, rgb: [f32; 3]) -> [f32; 3] {
        self.interpolate_tetrahedral(rgb)
    }
}

/// 1D LUT for simple curve operations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Lut1D {
    /// LUT size
    pub size: u32,
    /// Data values
    pub data: Vec<f32>,
    /// Domain minimum
    pub domain_min: [f32; 1],
    /// Domain maximum
    pub domain_max: [f32; 1],
}

impl Lut1D {
    /// Create a new 1D LUT
    pub fn new(size: u32, data: Vec<f32>, domain_min: [f32; 1], domain_max: [f32; 1]) -> Self {
        assert_eq!(data.len(), size as usize, "Data size must match size");
        Self {
            size,
            data,
            domain_min,
            domain_max,
        }
    }

    /// Create identity 1D LUT
    pub fn identity(size: u32) -> Self {
        let data: Vec<f32> = (0..size).map(|i| i as f32 / (size - 1) as f32).collect();
        Self::new(size, data, [0.0], [1.0])
    }

    /// Interpolate 1D value
    pub fn interpolate(&self, x: f32) -> f32 {
        let norm = (x - self.domain_min[0]) / (self.domain_max[0] - self.domain_min[0]);
        let norm = norm.clamp(0.0, 1.0);

        let max_idx = (self.size - 1) as f32;
        let idx = norm * max_idx;
        let i0 = idx.floor() as u32;
        let i1 = (i0 + 1).min(self.size - 1);
        let t = idx - i0 as f32;

        lerp(self.data[i0 as usize], self.data[i1 as usize], t)
    }
}

/// LUT layer for composition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LutLayer {
    /// LUT to apply
    pub lut: Lut3D,
    /// Blend intensity (0.0 - 1.0)
    pub intensity: f32,
    /// Blend mode
    pub mode: BlendMode,
}

/// Blend modes for LUT composition
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BlendMode {
    /// Normal alpha blend
    Normal,
    /// Multiply
    Multiply,
    /// Screen
    Screen,
    /// Overlay
    Overlay,
}

// Re-export grading types from grade module for LUT baking
pub use crate::grade::{CreativeGrade, CurveSet, GradeParams, PrimaryGrade, Qualifier};

// Helper functions
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn lerp3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [
        lerp(a[0], b[0], t),
        lerp(a[1], b[1], t),
        lerp(a[2], b[2], t),
    ]
}

/// Apply a 3D LUT to an RGB pixel
pub fn apply_lut(rgb: [f32; 3], lut: &Lut3D) -> [f32; 3] {
    lut.interpolate(rgb)
}

/// Bake a series of LUTs into a single 3D LUT
pub fn bake_luts(luts: &[Lut3D], size: u32) -> Result<Lut3D, LogConvertError> {
    if luts.is_empty() {
        return Ok(Lut3D::identity(size));
    }

    // Start with identity LUT
    let mut result = Lut3D::identity(size);

    // Apply each LUT in sequence by composing them
    for lut in luts {
        // For each point in the result LUT, apply the current LUT
        let mut new_data = Vec::with_capacity((size * size * size) as usize);
        for z in 0..size {
            for y in 0..size {
                for x in 0..size {
                    let idx = z * size * size + y * size + x;
                    let rgb = result.data[idx as usize];
                    let transformed = lut.interpolate(rgb);
                    new_data.push(transformed);
                }
            }
        }
        result.data = new_data;
    }

    Ok(result)
}
