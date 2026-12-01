// WGSL Shader for LogConvert GPU Preview Pipeline
// Implements: Log conversion (matrix + curve), Primary grade (LGG, contrast, pivot, sat, temp/tint),
// 3D LUT tetrahedral interpolation, Output to sRGB for display

// Uniforms
@group(0) @binding(0) var<uniform> Params: Params;
@group(0) @binding(1) var<uniform> GradeParams: GradeParams;
@group(0) @binding(2) var<uniform> LutParams: LutParams;

// Input texture
@group(1) @binding(0) var inputTexture: texture_2d<f32>;
@group(1) @binding(1) var inputSampler: sampler;

// LUT 3D texture
@group(2) @binding(0) var lutTexture: texture_3d<f32>;
@group(2) @binding(1) var lutSampler: sampler;

// Output texture
@group(3) @binding(0) var outputTexture: texture_storage_2d<rgba32float, write>;

// Parameters
struct Params {
  // Input color space matrix (3x3 = 9 floats, padded to 12 for alignment)
  inputMatrix: array<f32, 12>,
  // Target log format matrix (3x3 = 9 floats, padded to 12)
  targetMatrix: array<f32, 12>,
  // Input color space: 0=Linear, 1=Rec709, 2=LogC3, 3=LogC4, 4=SLog2, 5=SLog3, 6=VLog, 7=VLogL,
  //                     8=CanonLog, 9=CLog2, 10=CLog3, 11=RedLog3G10, 11=AppleLog, 12=Linear
  inputColorSpace: u32,
  targetColorSpace: u32,
  // LUT settings
  lutEnabled: u32,
  lutIntensity: f32,
  lutSize: u32,
  lutDomainMin: vec3<f32>,
  lutDomainMax: vec3<f32>,
  // Output color space
  outputColorSpace: u32,
  // Proxy scale
  proxyScale: f32,
  // Frame dimensions
  width: u32,
  height: u32,
  // Padding
  _pad: array<f32, 3>,
};

// Grade parameters
struct GradeParams {
  // Primary grade
  lift: vec3<f32>,
  gamma: vec3<f32>,
  gain: vec3<f32>,
  offset: vec3<f32>,
  contrast: f32,
  pivot: f32,
  saturation: f32,
  temperature: f32,
  tint: f32,
  // Curves (packed as 4 curves * 16 points * 2 values = 128 floats, but we use uniform buffer limits)
  // For simplicity, we use a simplified curve representation
  curveMaster: array<f32, 32>,  // 16 points * 2
  curveRed: array<f32, 32>,
  curveGreen: array<f32, 32>,
  curveBlue: array<f32, 32>,
  // Qualifiers (simplified)
  qualifierHueCenter: f32,
  qualifierHueWidth: f32,
  qualifierSatMin: f32,
  qualifierSatMax: f32,
  qualifierLumaMin: f32,
  qualifierLumaMax: f32,
  qualifierSoftness: f32,
  // Creative
  lutBlend: f32,
  halation: f32,
  grain: f32,
  gateWeave: f32,
  vignette: f32,
  // Padding
  _pad: array<f32, 4>,
};

// LUT parameters
struct LutParams {
  lutEnabled: u32,
  lutIntensity: f32,
  lutSize: u32,
  domainMin: vec3<f32>,
  domainMax: vec3<f32>,
  _pad: array<f32, 3>,
};

// Tetrahedral interpolation for 3D LUT
fn tetrahedralInterpolate(lut: texture_3d<f32>, sampler: sampler, uvw: vec3<f32>, size: u32, domainMin: vec3<f32>, domainMax: vec3<f32>) -> vec3<f32> {
  // Normalize to LUT domain
  let normUvw = (uvw - domainMin) / (domainMax - domainMin);
  let maxIndex = f32(size - 1);

  // Convert to grid coordinates
  let xyz = normUvw * maxIndex;
  let x0 = u32(floor(xyz.x));
  let y0 = u32(floor(xyz.y));
  let z0 = u32(floor(xyz.z));
  let x1 = min(x0 + 1, size - 1);
  let y1 = min(y0 + 1, size - 1);
  let z1 = min(z0 + 1, size - 1);

  let xd = xyz.x - f32(x0);
  let yd = xyz.y - f32(y0);
  let zd = xyz.z - f32(z0);

  // Determine tetrahedron based on ordering of xd, yd, zd
  // There are 6 tetrahedra in a cube
  if (xd >= yd && yd >= zd) {
    // Tetrahedron 1: (0,0,0) -> (1,0,0) -> (1,1,0) -> (1,1,1)
    let c000 = textureSample(lut, sampler, vec3<f32>(f32(x0), f32(y0), f32(z0)) / f32(size - 1));
    let c100 = textureSample(lut, sampler, vec3<f32>(f32(x1), f32(y0), f32(z0)) / f32(size - 1));
    let c110 = textureSample(lut, sampler, vec3<f32>(f32(x1), f32(y1), f32(z0)) / f32(size - 1));
    let c111 = textureSample(lut, sampler, vec3<f32>(f32(x1), f32(y1), f32(z1)) / f32(size - 1));

    let t0 = c000;
    let t1 = mix(c000, c100, xd);
    let t2 = mix(c100, c110, yd);
    let t3 = mix(c110, c111, zd);
    return mix(mix(t0, t1, xd), mix(t2, t3, yd), zd);
  } else if (xd >= zd && zd >= yd) {
    // Tetrahedron 2: (0,0,0) -> (1,0,0) -> (1,0,1) -> (1,1,1)
    let c000 = textureSample(lut, sampler, vec3<f32>(f32(x0), f32(y0), f32(z0)) / f32(size - 1));
    let c100 = textureSample(lut, sampler, vec3<f32>(f32(x1), f32(y0), f32(z0)) / f32(size - 1));
    let c101 = textureSample(lut, sampler, vec3<f32>(f32(x1), f32(y0), f32(z1)) / f32(size - 1));
    let c111 = textureSample(lut, sampler, vec3<f32>(f32(x1), f32(y1), f32(z1)) / f32(size - 1));

    let t0 = c000;
    let t1 = mix(c000, c100, xd);
    let t2 = mix(c100, c101, zd);
    let t3 = mix(c101, c111, yd);
    return mix(mix(t0, t1, xd), mix(t2, t3, yd), zd);
  } else if (yd >= xd && xd >= zd) {
    // Tetrahedron 3: (0,0,0) -> (0,1,0) -> (1,1,0) -> (1,1,1)
    let c000 = textureSample(lut, sampler, vec3<f32>(f32(x0), f32(y0), f32(z0)) / f32(size - 1));
    let c010 = textureSample(lut, sampler, vec3<f32>(f32(x0), f32(y1), f32(z0)) / f32(size - 1));
    let c110 = textureSample(lut, sampler, vec3<f32>(f32(x1), f32(y1), f32(z0)) / f32(size - 1));
    let c111 = textureSample(lut, sampler, vec3<f32>(f32(x1), f32(y1), f32(z1)) / f32(size - 1));

    let t0 = c000;
    let t1 = mix(c000, c010, yd);
    let t2 = mix(c010, c110, xd);
    let t3 = mix(c110, c111, zd);
    return mix(mix(t0, t1, yd), mix(t2, t3, xd), zd);
  } else if (yd >= zd && zd >= xd) {
    // Tetrahedron 4: (0,0,0) -> (0,1,0) -> (0,1,1) -> (1,1,1)
    let c000 = textureSample(lut, sampler, vec3<f32>(f32(x0), f32(y0), f32(z0)) / f32(size - 1));
    let c010 = textureSample(lut, sampler, vec3<f32>(f32(x0), f32(y1), f32(z0)) / f32(size - 1));
    let c011 = textureSample(lut, sampler, vec3<f32>(f32(x0), f32(y1), f32(z1)) / f32(size - 1));
    let c111 = textureSample(lut, sampler, vec3<f32>(f32(x1), f32(y1), f32(z1)) / f32(size - 1));

    let t0 = c000;
    let t1 = mix(c000, c010, yd);
    let t2 = mix(c010, c011, zd);
    let t3 = mix(c011, c111, xd);
    return mix(mix(t0, t1, yd), mix(t2, t3, xd), zd);
  } else if (zd >= xd && xd >= yd) {
    // Tetrahedron 5: (0,0,0) -> (0,0,1) -> (1,0,1) -> (1,1,1)
    let c000 = textureSample(lut, sampler, vec3<f32>(f32(x0), f32(y0), f32(z0)) / f32(size - 1));
    let c001 = textureSample(lut, sampler, vec3<f32>(f32(x0), f32(y0), f32(z1)) / f32(size - 1));
    let c101 = textureSample(lut, sampler, vec3<f32>(f32(x1), f32(y0), f32(z1)) / f32(size - 1));
    let c111 = textureSample(lut, sampler, vec3<f32>(f32(x1), f32(y1), f32(z1)) / f32(size - 1));

    let t0 = c000;
    let t1 = mix(c000, c001, zd);
    let t2 = mix(c001, c101, xd);
    let t3 = mix(c101, c111, yd);
    return mix(mix(t0, t1, zd), mix(t2, t3, xd), yd);
  } else {
    // Tetrahedron 6: (0,0,0) -> (0,0,1) -> (0,1,1) -> (1,1,1)
    let c000 = textureSample(lut, sampler, vec3<f32>(f32(x0), f32(y0), f32(z0)) / f32(size - 1));
    let c001 = textureSample(lut, sampler, vec3<f32>(f32(x0), f32(y0), f32(z1)) / f32(size - 1));
    let c011 = textureSample(lut, sampler, vec3<f32>(f32(x0), f32(y1), f32(z1)) / f32(size - 1));
    let c111 = textureSample(lut, sampler, vec3<f32>(f32(x1), f32(y1), f32(z1)) / f32(size - 1));

    let t0 = c000;
    let t1 = mix(c000, c001, zd);
    let t2 = mix(c001, c011, yd);
    let t3 = mix(c011, c111, xd);
    return mix(mix(t0, t1, zd), mix(t2, t3, yd), xd);
  }
}

// Log curve functions
fn rec709ToLinear(v: f32) -> f32 {
  if (v <= 0.081) {
    return v / 4.5;
  } else {
    return pow((v + 0.099) / 1.099, 1.0 / 0.45);
  }
}

fn linearToRec709(v: f32) -> f32 {
  if (v <= 0.018) {
    return 4.5 * v;
  } else {
    return 1.099 * pow(v, 0.45) - 0.099;
  }
}

// ARRI LogC3
fn logC3ToLinear(v: f32) -> f32 {
  const CUT = 0.010591;
  const A = 5.555556;
  const B = 0.052272;
  const C = 0.247190;
  const D = 0.385537;
  const E = 5.367655;
  const F = 0.092809;

  if (v < CUT) {
    return (v - B) / A;
  } else {
    return exp((v - C) / D) * E + F;
  }
}

fn linearToLogC3(v: f32) -> f32 {
  const CUT = 0.010591;
  const A = 5.555556;
  const B = 0.052272;
  const C = 0.247190;
  const D = 0.385537;
  const E = 5.367655;
  const F = 0.092809;

  if (v < CUT) {
    return A * v + B;
  } else {
    return C + D * log((v - F) / E);
  }
}

// Sony S-Log3
fn sLog3ToLinear(v: f32) -> f32 {
  const A = 10.0 ** 0.45 - 1.0;
  const B = 10.0 ** (10.0 * 0.45 - 10.0) - 1.0;
  const CUT = 0.011250;

  if (v < CUT) {
    return (v - B) / A;
  } else {
    return pow((v + 1.0) / A, 1.0 / 0.45) - 1.0;
  }
}

fn linearToSLog3(v: f32) -> f32 {
  const A = 10.0 ** 0.45 - 1.0;
  const B = 10.0 ** (10.0 * 0.45 - 10.0) - 1.0;
  const CUT = 0.011250;

  if (v < CUT / A) {
    return A * v + B;
  } else {
    return A * pow(v, 0.45) - 1.0;
  }
}

// Panasonic V-Log
fn vLogToLinear(v: f32) -> f32 {
  const CUT1 = 0.01;
  const CUT2 = 0.181;

  if (v <= CUT1) {
    return (v - 0.125) / 5.6;
  } else if (v < CUT2) {
    return (v - 0.125) / 5.6;
  } else {
    return pow((v - 0.56) / 0.28, 2.5);
  }
}

fn linearToVLog(v: f32) -> f32 {
  const CUT1 = 0.01;
  const CUT2 = 0.181;

  if (v <= CUT1) {
    return 5.6 * v + 0.125;
  } else if (v < CUT2) {
    return 5.6 * v + 0.125;
  } else {
    return 0.28 * pow(v, 1.0 / 2.5) + 0.56;
  }
}

// Canon Log
fn canonLogToLinear(v: f32) -> f32 {
  const A = 10.0 ** 0.45 - 1.0;
  const B = 10.0 ** (10.0 * 0.45 - 10.0) - 1.0;
  const CUT = 0.011250;

  if (v < CUT) {
    return (v - B) / A;
  } else {
    return pow((v + 1.0) / A, 1.0 / 0.45) - 1.0;
  }
}

fn linearToCanonLog(v: f32) -> f32 {
  const A = 10.0 ** 0.45 - 1.0;
  const B = 10.0 ** (10.0 * 0.45 - 10.0) - 1.0;
  const CUT = 0.011250;

  if (v < CUT / A) {
    return A * v + B;
  } else {
    return A * pow(v, 0.45) - 1.0;
  }
}

// RED Log3G10
fn redLog3G10ToLinear(v: f32) -> f32 {
  const CUT = 0.0078125;
  const A = 5.555556;
  const B = 0.038553;
  const C = 0.247190;
  const D = 0.385537;
  const E = 5.367655;
  const F = 0.092809;

  if (v < CUT) {
    return (v - B) / A;
  } else {
    return exp((v - C) / D) * E + F;
  }
}

fn linearToRedLog3G10(v: f32) -> f32 {
  const CUT = 0.0078125;
  const A = 5.555556;
  const B = 0.038553;
  const C = 0.247190;
  const D = 0.385537;
  const E = 5.367655;
  const F = 0.092809;

  if (v < CUT) {
    return A * v + B;
  } else {
    return C + D * log((v - F) / E);
  }
}

// Apple Log
fn appleLogToLinear(v: f32) -> f32 {
  const CUT = 0.0078125;
  const A = 5.555556;
  const B = 0.038553;
  const C = 0.247190;
  const D = 0.385537;
  const E = 5.367655;
  const F = 0.092809;

  if (v < CUT) {
    return (v - B) / A;
  } else {
    return exp((v - C) / D) * E + F;
  }
}

fn linearToAppleLog(v: f32) -> f32 {
  const CUT = 0.0078125;
  const A = 5.555556;
  const B = 0.038553;
  const C = 0.247190;
  const D = 0.385537;
  const E = 5.367655;
  const F = 0.092809;

  if (v < CUT) {
    return A * v + B;
  } else {
    return C + D * log((v - F) / E);
  }
}

// Matrix multiplication for 3x3 * vec3
fn applyMatrix(mat: array<f32, 12>, vec: vec3<f32>) -> vec3<f32> {
  return vec3<f32>(
    mat[0] * vec.x + mat[1] * vec.y + mat[2] * vec.z,
    mat[4] * vec.x + mat[5] * vec.y + mat[6] * vec.z,
    mat[8] * vec.x + mat[9] * vec.y + mat[10] * vec.z
  );
}

// Convert from input color space to linear
fn toLinear(color: vec3<f32>, colorSpace: u32) -> vec3<f32> {
  switch (colorSpace) {
    case 0u: return color; // Linear
    case 1u: return vec3<f32>(rec709ToLinear(color.x), rec709ToLinear(color.y), rec709ToLinear(color.z)); // Rec709
    case 2u: return vec3<f32>(logC3ToLinear(color.x), logC3ToLinear(color.y), logC3ToLinear(color.z)); // LogC3
    case 3u: return vec3<f32>(logC3ToLinear(color.x), logC3ToLinear(color.y), logC3ToLinear(color.z)); // LogC4 (same as LogC3)
    case 4u: return vec3<f32>(sLog2ToLinear(color.x), sLog2ToLinear(color.y), sLog2ToLinear(color.z)); // SLog2
    case 5u: return vec3<f32>(sLog3ToLinear(color.x), sLog3ToLinear(color.y), sLog3ToLinear(color.z)); // SLog3
    case 6u: return vec3<f32>(vLogToLinear(color.x), vLogToLinear(color.y), vLogToLinear(color.z)); // VLog
    case 7u: return vec3<f32>(vLogToLinear(color.x), vLogToLinear(color.y), vLogToLinear(color.z)); // VLogL (same as VLog)
    case 8u: return vec3<f32>(canonLogToLinear(color.x), canonLogToLinear(color.y), canonLogToLinear(color.z)); // CanonLog
    case 9u: return vec3<f32>(canonLogToLinear(color.x), canonLogToLinear(color.y), canonLogToLinear(color.z)); // CLog2
    case 10u: return vec3<f32>(canonLogToLinear(color.x), canonLogToLinear(color.y), canonLogToLinear(color.z)); // CLog3
    case 11u: return vec3<f32>(redLog3G10ToLinear(color.x), redLog3G10ToLinear(color.y), redLog3G10ToLinear(color.z)); // RedLog3G10
    case 12u: return vec3<f32>(appleLogToLinear(color.x), appleLogToLinear(color.y), appleLogToLinear(color.z)); // AppleLog
    case 13u: return color; // Linear
    default: return color;
  }
}

// Convert from linear to target log format
fn fromLinear(color: vec3<f32>, colorSpace: u32) -> vec3<f32> {
  switch (colorSpace) {
    case 0u: return color; // Linear
    case 1u: return vec3<f32>(linearToRec709(color.x), linearToRec709(color.y), linearToRec709(color.z)); // Rec709
    case 2u: return vec3<f32>(linearToLogC3(color.x), linearToLogC3(color.y), linearToLogC3(color.z)); // LogC3
    case 3u: return vec3<f32>(linearToLogC3(color.x), linearToLogC3(color.y), linearToLogC3(color.z)); // LogC4
    case 4u: return vec3<f32>(linearToSLog2(color.x), linearToSLog2(color.y), linearToSLog2(color.z)); // SLog2
    case 5u: return vec3<f32>(linearToSLog3(color.x), linearToSLog3(color.y), linearToSLog3(color.z)); // SLog3
    case 6u: return vec3<f32>(linearToVLog(color.x), linearToVLog(color.y), linearToVLog(color.z)); // VLog
    case 7u: return vec3<f32>(linearToVLog(color.x), linearToVLog(color.y), linearToVLog(color.z)); // VLogL
    case 8u: return vec3<f32>(linearToCanonLog(color.x), linearToCanonLog(color.y), linearToCanonLog(color.z)); // CanonLog
    case 9u: return vec3<f32>(linearToCanonLog(color.x), linearToCanonLog(color.y), linearToCanonLog(color.z)); // CLog2
    case 10u: return vec3<f32>(linearToCanonLog(color.x), linearToCanonLog(color.y), linearToCanonLog(color.z)); // CLog3
    case 11u: return vec3<f32>(linearToRedLog3G10(color.x), linearToRedLog3G10(color.y), linearToRedLog3G10(color.z)); // RedLog3G10
    case 12u: return vec3<f32>(linearToAppleLog(color.x), linearToAppleLog(color.y), linearToAppleLog(color.z)); // AppleLog
    case 13u: return color; // Linear
    default: return color;
  }
}

// Apply matrix transformation
fn applyColorMatrix(color: vec3<f32>, matrix: array<f32, 12>) -> vec3<f32> {
  return vec3<f32>(
    matrix[0] * color.x + matrix[1] * color.y + matrix[2] * color.z,
    matrix[4] * color.x + matrix[5] * color.y + matrix[6] * color.z,
    matrix[8] * color.x + matrix[9] * color.y + matrix[10] * color.z
  );
}

// Evaluate Catmull-Rom spline curve
fn evaluateCurve(curve: array<f32, 32>, x: f32) -> f32 {
  // curve is array of 16 points [x0, y0, x1, y1, ...]
  if (x <= 0.0) { return curve[1]; }
  if (x >= 1.0) { return curve[30]; } // Last point (15*2+1)

  // Find segment
  var i = 0u;
  for (var i = 0u; i < 14u; i++) {
    if (x < f32(curve[i * 2 + 2])) {
      break;
    }
  }

  let p0 = (i == 0u) ? vec2<f32>(curve[0], curve[1]) : vec2<f32>(curve[(i-1)*2], curve[(i-1)*2+1]);
  let p1 = vec2<f32>(curve[i*2], curve[i*2+1]);
  let p2 = vec2<f32>(curve[(i+1)*2], curve[(i+1)*2+1]);
  let p3 = (i+2 >= 16u) ? vec2<f32>(curve[30], curve[31]) : vec2<f32>(curve[(i+2)*2], curve[(i+2)*2+1]);

  let t = (x - p1.x) / (p2.x - p1.x);
  let t2 = t * t;
  let t3 = t2 * t;

  return 0.5 * (
    (2.0 * p1.y) +
    (-p0.y + p2.y) * t +
    (2.0 * p0.y - 5.0 * p1.y + 4.0 * p2.y - p3.y) * t * t +
    (-p0.y + 3.0 * p1.y - 3.0 * p2.y + p3.y) * t * t * t
  );
}

// Apply primary grade (LGG + offset + contrast/pivot + saturation + temp/tint)
fn applyPrimaryGrade(color: vec3<f32>, grade: GradeParams) -> vec3<f32> {
  var r = color.x;
  var g = color.y;
  var b = color.z;

  // Lift
  r = r + grade.lift.x * (1.0 - r);
  g = g + grade.lift.y * (1.0 - g);
  b = b + grade.lift.z * (1.0 - b);

  // Gamma
  r = pow(r, grade.gamma.x);
  g = pow(g, grade.gamma.y);
  b = pow(b, grade.gamma.z);

  // Gain
  r = r * grade.gain.x;
  g = g * grade.gain.y;
  b = b * grade.gain.z;

  // Offset
  r = r + grade.offset.x;
  g = g + grade.offset.y;
  b = b + grade.offset.z;

  // Contrast/Pivot
  let contrast = GradeParams.contrast;
  let pivot = GradeParams.pivot;
  r = (r - pivot) * contrast + pivot;
  g = (g - pivot) * contrast + pivot;
  b = (b - pivot) * contrast + pivot;

  // Saturation
  let saturation = GradeParams.saturation;
  if (saturation != 1.0) {
    let luma = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    r = luma + saturation * (r - luma);
    g = luma + saturation * (g - luma);
    b = luma + saturation * (b - luma);
  }

  // Temperature/Tint
  let temp = GradeParams.temperature / 100.0;
  let tint = GradeParams.tint / 100.0;

  let r_temp = 1.0 + temp * 0.15;
  let g_temp = 1.0 + temp * 0.05;
  let b_temp = 1.0 - temp * 0.15;

  let r_tint = 1.0 + tint * 0.1;
  let g_tint = 1.0 - tint * 0.2;
  let b_tint = 1.0 + tint * 0.1;

  return vec3<f32>(
    r * r_temp * r_tint,
    g * g_temp * g_tint,
    b * b_temp * b_tint
  );
}

// Main compute shader entry point
@compute @workgroup_size(16, 16, 1)
fn main(@builtin(global_invocation_id) global_id: vec3<u32>) {
  let width = Params.width;
  let height = Params.height;

  let x = global_id.x;
  let y = global_id.y;

  if (x >= width || y >= height) {
    return;
  }

  // Sample input texture
  let uv = vec2<f32>(f32(x) / f32(width), f32(y) / f32(height));
  let color = textureSample(inputTexture, inputSampler, uv).rgb;

  // 1. Apply input matrix
  let color = applyColorMatrix(color, Params.inputMatrix);

  // 2. Convert from input color space to linear
  var linearColor = toLinear(color, Params.inputColorSpace);

  // 3. Apply LUTs if enabled
  if (Params.lutEnabled == 1u) {
    let lutColor = tetrahedralInterpolate(
      lutTexture,
      lutSampler,
      vec3<f32>(linearColor.x, linearColor.y, linearColor.z),
      Params.lutSize,
      Params.lutDomainMin,
      Params.lutDomainMax
    );
    linearColor = mix(linearColor, lutColor, Params.lutIntensity);
  }

  // 3. Apply grade
  linearColor = applyPrimaryGrade(linearColor, GradeParams);

  // 4. Apply curves
  // Simplified: apply master curve
  let masterCurve = GradeParams.curveMaster;
  let r = evaluateCurve(GradeParams.curveMaster, color.x);
  let g = evaluateCurve(GradeParams.curveMaster, color.y);
  let b = evaluateCurve(GradeParams.curveMaster, color.z);

  // 4. Apply target log format matrix
  var outColor = applyColorMatrix(color, Params.targetMatrix);

  // 5. Convert to target log format
  outColor = fromLinear(outColor, Params.targetColorSpace);

  // 5. Apply LUT intensity blend
  if (Params.lutEnabled == 1u) {
    // LUT already applied above with intensity blend
  }

  // 6. Output to sRGB for display
  // Convert to sRGB for display
  let displayColor = fromLinear(outColor, 1u); // 1 = Rec709/sRGB

  // Write output
  textureStore(outputTexture, vec2<u32>(global_id.x, global_id.y), vec4<f32>(displayColor, 1.0));
}