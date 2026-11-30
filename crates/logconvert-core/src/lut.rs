//! 3D and 1D LUT (Look-Up Table) structures and interpolation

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
        assert_eq!(data.len(), (size * size * size) as usize, "Data size must match size^3");
        Self { size, data, domain_min, domain_max }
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
        self.data[self.index(x.clamp(0, self.size - 1), y.clamp(0, self.size - 1), z.clamp(0, self.size - 1))]
    }

    /// Normalize input RGB to [0, 1] range based on domain
    fn normalize(&self, rgb: [f32; 3]) -> [f32; 3] [
        [
            (rgb[0] - self.domain_min[0]) / (self.domain_max[0] - self.domain_min[0]),
            (rgb[1] - self.domain_min[1]) / (self.domain_max[1] - self.domain_min[1]),
            (rgb[2] - self.domain_min[2]) / (self.domain_max[2] - self.domain_min[2]),
        ]
    ]

    /// Denormalize output RGB from [0, 1] range based on domain
    fn denormalize(&self, rgb: [f32; 3]) -> [f32; 3] [
        [
            rgb[0] * (self.domain_max[0] - self.domain_min[0]) + self.domain_min[0],
            rgb[1] * (self.domain_max[1] - self.domain_min[1]) + self.domain_min[1],
            rgb[2] * (self.domain_max[2] - self.domain_min[2]) + self.domain_min[2],
        ]
    ]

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

        // Tetrahedral interpolation
        // Determine which tetrahedron we're in based on the largest component
        let result = if xd >= yd && xd >= zd {
            // X is largest - tetrahedron: 000, 100, 110, 111
            let c0 = c000;
            let c1 = lerp3(c000, c100, xd);
            let c2 = lerp3(c100, c110, yd);
            let c3 = lerp3(c110, c111, zd);
            lerp3(lerp3(c0, c1, xd), lerp3(c2, c3, (yd + zd) / 2.0), (yd + zd) / 2.0)
        } else if yd >= xd && yd >= zd {
            // Y is largest - tetrahedron: 000, 010, 110, 111
            let c0 = c000;
            let c1 = lerp3(c000, c010, yd);
            let c2 = lerp3(c010, c110, xd);
            let c3 = lerp3(c110, c111, zd);
            lerp3(lerp3(c0, c1, yd), lerp3(c2, c3, (xd + zd) / 2.0), (xd + zd) / 2.0)
        } else {
            // Z is largest - tetrahedron: 000, 001, 011, 111
            let c0 = c000;
            let c1 = lerp3(c000, c001, zd);
            let c2 = lerp3(c001, c011, yd);
            let c3 = lerp3(c011, c111, xd);
            lerp3(lerp3(c0, c1, zd), lerp3(c2, c3, (xd + yd) / 2.0), (xd + yd) / 2.0)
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
        Self { size, data, domain_min, domain_max }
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

/// Color grading parameters for LUT baking
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GradeParams {
    /// Primary grading (lift, gamma, gain, etc.)
    pub primary: PrimaryGrade,
    /// Curve adjustments
    pub curves: CurveSet,
    /// Qualifiers (HSL keys)
    pub qualifiers: Vec<Qualifier>,
    /// Creative effects
    pub creative: CreativeGrade,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrimaryGrade {
    pub lift: [f32; 3],
    pub gamma: [f32; 3],
    pub gain: [f32; 3],
    pub offset: [f32; 3],
    pub contrast: f32,
    pub pivot: f32,
    pub saturation: f32,
    pub temperature: f32,
    pub tint: f32,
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CurveSet {
    pub master: Vec<[f32; 2]>,
    pub red: Vec<[f32; 2]>,
    pub green: Vec<[f32; 2]>,
    pub blue: Vec<[f32; 2]>,
    pub hue_vs_hue: Vec<[f32; 2]>,
    pub hue_vs_sat: Vec<[f32; 2]>,
    pub luma_vs_sat: Vec<[f32; 2]>,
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Qualifier {
    pub hue_center: f32,
    pub hue_width: f32,
    pub saturation_min: f32,
    pub saturation_max: f32,
    pub luma_min: f32,
    pub luma_max: f32,
    pub softness: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreativeGrade {
    pub lut_blend: f32,
    pub halation: f32,
    pub grain: f32,
    pub gate_weave: f32,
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

/// Bake multiple LUTs and grade parameters into a single LUT
pub fn bake_luts(base: &Lut3D, grade: &GradeParams, overlays: &[LutLayer]) -> Lut3D {
    // For now, just return base - full implementation in Task 5
    base.clone()
}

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