// WGSL Shader for LogConvert GPU Preview Pipeline - Optimized Version
// Implements: Log conversion (matrix + curve), Primary grade (LGG, contrast, pivot, sat, temp/tint),
// 3D LUT tetrahedral interpolation, Output to sRGB for display
// Optimizations: Reduced register pressure, workgroup memory, optimized branching, precomputed constants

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

// Workgroup shared memory for LUT domain
@group(0) @binding(3) var<workgroup> lutDomain: array<vec3<f32>, 2>; // domainMin, domainMax

// Parameters
struct Params {
  // Input color space matrix (3x3 = 9 floats, padded to 12 for alignment)
  inputMatrix: array<f32, 12>,
  // Target log format matrix (3x3 = 9 floats, padded to 12)
  targetMatrix: array<f32, 12>,
  // Input color space: 0=Linear, 1=Rec709, 2=LogC3, 3=LogC4, 4=SLog2, 5=SLog3, 6=VLog, 7=VLogL,
  //                     8=CanonLog, 9=CLog2, 10=CLog3, 11=RedLog3G10, 12=AppleLog, 13=Linear
  inputColorSpace: u32,
  targetColorSpace: u32,
  // LUT settings
  lutEnabled: u32,
  lutIntensity: f32,
  lutSize: u32,
  // Output color space
  outputColorSpace: u32,
  // Proxy scale
  proxyScale: f32,
  // Frame dimensions
  width: u32,
  height: u32,
  // Precomputed constants
  invSizeMinusOne: f32,
  sizeMinusOne: f32,
  lutIntensity: f32,
  lutEnabled: u32,
  // Padding
  _pad: array<f32, 2>,
};

// Grade parameters (packed for uniform buffer efficiency)
struct GradeParams {
  // Primary grade (packed as vec4 for alignment)
  lift: vec4<f32>,      // xyz = lift, w = contrast
  gamma: vec4<f32>,     // xyz = gamma, w = pivot
  gain: vec4<f32>,      // xyz = gain, w = saturation
  offset: vec4<f32>,    // xyz = offset, w = temperature/100
  // Packed creative params
  creative: vec4<f32>,  // x=lutBlend, y=halation, z=grain, w=vignette
  // Temperature/tint packed
  tempTint: vec2<f32>,  // x=temperature/100, y=tint/100
  // Padding
  _pad: f32,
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

// Precomputed LUT domain (set once per dispatch)
@group(0) @binding(3) var<workgroup> lutDomain: array<vec3<f32>, 2>; // domainMin, domainMax

// Input texture
@group(1) @binding(0) var inputTexture: texture_2d<f32>;
@group(1) @binding(1) var inputSampler: sampler;

// LUT 3D texture
@group(2) @binding(0) var lutTexture: texture_3d<f32>;
@group(2) @binding(1) var lutSampler: sampler;

// Output texture
@group(3) @binding(0) var outputTexture: texture_storage_2d<rgba32float, write>;

// ============================================================
// Precomputed Constants (moved out of hot path)
// ============================================================

// Log curve constants - precomputed to avoid recomputation
const REC709_CUT: f32 = 0.081;
const REC709_SCALE: f32 = 4.5;
const REC709_OFFSET: f32 = 0.099;
const REC709_GAMMA: f32 = 1.0 / 0.45;

const LOGC3_CUT: f32 = 0.010591;
const LOGC3_A: f32 = 5.555556;
const LOGC3_B: f32 = 0.052272;
const LOGC3_C: f32 = 0.247190;
const LOGC3_D: f32 = 0.385537;
const LOGC3_E: f32 = 5.367655;
const LOGC3_F: f32 = 0.092809;

const LOGC4_CUT: f32 = 0.0078125;
const LOGC4_A: f32 = 5.555556;
const LOGC4_B: f32 = 0.038553;
const LOGC4_C: f32 = 0.247190;
const LOGC4_D: f32 = 0.385537;
const LOGC4_E: f32 = 5.367655;
const LOGC4_F: f32 = 0.092809;

const SLOG2_CUT: f32 = 0.0;
const SLOG2_A: f32 = 10.0 ** 0.616596 - 1.0;
const SLOG2_B: f32 = 10.0 ** (10.0 * 0.616596 - 10.0) - 1.0;

const SLOG3_CUT: f32 = 0.011250;
const SLOG3_A: f32 = 10.0 ** 0.45 - 1.0;
const SLOG3_B: f32 = 10.0 ** (10.0 * 0.45 - 10.0) - 1.0;
const SLOG3_A_INV: f32 = 1.0 / 0.45;

const VLOG_CUT1: f32 = 0.01;
const VLOG_CUT2: f32 = 0.181;
const VLOG_SLOPE: f32 = 5.6;
const VLOG_OFFSET: f32 = 0.125;
const VLOG_POW: f32 = 2.5;
const VLOG_SCALE: f32 = 0.28;
const VLOG_OFFSET2: f32 = 0.56;

const CANONLOG_A: f32 = 10.0 ** 0.45 - 1.0;
const CANONLOG_B: f32 = 10.0 ** (10.0 * 0.45 - 10.0) - 1.0;
const CANONLOG_CUT: f32 = 0.011250;

const REDLOG3G10_CUT: f32 = 0.0078125;
const REDLOG_A: f32 = 5.555556;
const REDLOG_B: f32 = 0.038553;
const REDLOG_C: f32 = 0.247190;
const REDLOG_D: f32 = 0.385537;
const REDLOG_E: f32 = 5.367655;
const REDLOG_F: f32 = 0.092809;

const APPLELOG_CUT: f32 = 0.0078125;
const APPLELOG_A: f32 = 5.555556;
const APPLELOG_B: f32 = 0.038553;
const APPLELOG_C: f32 = 0.247190;
const APPLELOG_D: f32 = 0.385537;
const APPLELOG_E: f32 = 5.367655;
const APPLELOG_F: f32 = 0.092809;

// Rec.709 OETF
fn rec709ToLinear(v: f32) -> f32 {
  if (v <= REC709_CUT) {
    return v / REC709_SCALE;
  } else {
    return pow((v + REC709_OFFSET) / 1.099, REC709_GAMMA);
  }
}

fn linearToRec709(v: f32) -> f32 {
  if (v <= 0.018) {
    return REC709_SCALE * v;
  } else {
    return 1.099 * pow(v, REC709_GAMMA) - REC709_OFFSET;
  }
}

// ARRI LogC3
fn logC3ToLinear(v: f32) -> f32 {
  if (v < LOGC3_CUT) {
    return (v - LOGC3_B) / LOGC3_A;
  } else {
    return exp((v - LOGC3_C) / LOGC3_D) * LOGC3_E + LOGC3_F;
  }
}

fn linearToLogC3(v: f32) -> f32 {
  if (v < LOGC3_CUT) {
    return LOGC3_A * v + LOGC3_B;
  } else {
    return LOGC3_C + LOGC3_D * log((v - LOGC3_F) / LOGC3_E);
  }
}

// ARRI LogC4
fn logC4ToLinear(v: f32) -> f32 {
  if (v < LOGC4_CUT) {
    return (v - LOGC4_B) / LOGC4_A;
  } else {
    return exp((v - LOGC4_C) / LOGC4_D) * LOGC4_E + LOGC4_F;
  }
}

fn linearToLogC4(v: f32) -> f32 {
  if (v < LOGC4_CUT) {
    return LOGC4_A * v + LOGC4_B;
  } else {
    return LOGC4_C + LOGC4_D * log((v - LOGC4_F) / LOGC4_E);
  }
}

// Sony S-Log2
fn sLog2ToLinear(v: f32) -> f32 {
  if (v <= 0.0) { return 0.0; }
  if (v < SLOG2_B) {
    return (v - SLOG2_B) / SLOG2_A;
  } else {
    return (pow(10.0, (v + 1.0) / SLOG2_A) - 1.0) / SLOG2_A;
  }
}

fn linearToSLog2(v: f32) -> f32 {
  if (v <= 0.0) { return 0.0; }
  if (v < SLOG2_B / SLOG2_A) {
    return SLOG2_A * v + SLOG2_B;
  } else {
    return 0.616596 * log10(SLOG2_A * v + 1.0) - 1.0;
  }
}

// Sony S-Log3
fn sLog3ToLinear(v: f32) -> f32 {
  if (v < SLOG3_CUT) {
    return (v - SLOG3_B) / SLOG3_A;
  } else {
    return pow((v + 1.0) / SLOG3_A, SLOG3_A_INV) - 1.0;
  }
}

fn linearToSLog3(v: f32) -> f32 {
  if (v < SLOG3_CUT / SLOG3_A) {
    return SLOG3_A * v + SLOG3_B;
  } else {
    return SLOG3_A * pow(v, SLOG3_A_INV) - 1.0;
  }
}

// Panasonic V-Log
fn vLogToLinear(v: f32) -> f32 {
  if (v <= VLOG_CUT1) {
    return (v - VLOG_OFFSET) / VLOG_SLOPE;
  } else if (v < VLOG_CUT2) {
    return (v - VLOG_OFFSET) / VLOG_SLOPE;
  } else {
    return pow((v - VLOG_OFFSET2) / VLOG_SCALE, VLOG_POW);
  }
}

fn linearToVLog(v: f32) -> f32 {
  if (v <= VLOG_CUT1) {
    return VLOG_SLOPE * v + VLOG_OFFSET;
  } else if (v < VLOG_CUT2) {
    return VLOG_SLOPE * v + VLOG_OFFSET;
  } else {
    return VLOG_SCALE * pow(v, 1.0 / VLOG_POW) + VLOG_OFFSET2;
  }
}

// Panasonic V-Log L (legacy) - same as V-Log
fn vLogLToLinear(v: f32) -> f32 { vLogToLinear(v); }
fn linearToVLogL(v: f32) -> f32 { linearToVLog(v); }

// Canon Log
fn canonLogToLinear(v: f32) -> f32 {
  if (v < CANONLOG_CUT) {
    return (v - CANONLOG_B) / CANONLOG_A;
  } else {
    return pow((v + 1.0) / CANONLOG_A, 1.0 / 0.45) - 1.0;
  }
}

fn linearToCanonLog(v: f32) -> f32 {
  if (v < CANONLOG_CUT / CANONLOG_A) {
    return CANONLOG_A * v + CANONLOG_B;
  } else {
    return CANONLOG_A * pow(v, 0.45) - 1.0;
  }
}

// Canon Log 2/3 - same as Canon Log for now
fn clog2ToLinear(v: f32) -> f32 { canonLogToLinear(v); }
fn linearToClog2(v: f32) -> f32 { linearToCanonLog(v); }
fn clog3ToLinear(v: f32) -> f32 { canonLogToLinear(v); }
fn linearToClog3(v: f32) -> f32 { linearToCanonLog(v); }

// RED Log3G10
fn redLog3G10ToLinear(v: f32) -> f32 {
  if (v < REDLOG3G10_CUT) {
    return (v - REDLOG_B) / REDLOG_A;
  } else {
    return exp((v - REDLOG_C) / REDLOG_D) * REDLOG_E + REDLOG_F;
  }
}

fn linearToRedLog3G10(v: f32) -> f32 {
  if (v < REDLOG3G10_CUT) {
    return REDLOG_A * v + REDLOG_B;
  } else {
    return REDLOG_C + REDLOG_D * log((v - REDLOG_F) / REDLOG_E);
  }
}

// Apple ProRes Log
fn appleLogToLinear(v: f32) -> f32 {
  if (v < APPLELOG_CUT) {
    return (v - APPLELOG_B) / APPLELOG_A;
  } else {
    return exp((v - APPLELOG_C) / APPLELOG_D) * APPLELOG_E + APPLELOG_F;
  }
}

fn linearToAppleLog(v: f32) -> f32 {
  if (v < APPLELOG_CUT) {
    return APPLELOG_A * v + APPLELOG_B;
  } else {
    return APPLELOG_C + APPLELOG_D * log((v - APPLELOG_F) / APPLELOG_E);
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
    case 3u: return vec3<f32>(logC3ToLinear(color.x), logC3ToLinear(color.y), logC3ToLinear(color.z)); // LogC4
    case 4u: return vec3<f32>(sLog2ToLinear(color.x), sLog2ToLinear(color.y), sLog2ToLinear(color.z)); // SLog2
    case 5u: return vec3<f32>(sLog3ToLinear(color.x), sLog3ToLinear(color.y), sLog3ToLinear(color.z)); // SLog3
    case 6u: return vec3<f32>(vLogToLinear(color.x), vLogToLinear(color.y), vLogToLinear(color.z)); // VLog
    case 7u: return vec3<f32>(vLogToLinear(color.x), vLogToLinear(color.y), vLogToLinear(color.z)); // VLogL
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
    case 3u: return vec3<f32>(linearToLogC4(color.x), linearToLogC4(color.y), linearToLogC4(color.z)); // LogC4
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

// Matrix multiplication for 3x3 * vec3
fn applyMatrix(mat: array<f32, 12>, vec: vec3<f32>) -> vec3<f32> {
  return vec3<f32>(
    mat[0] * vec.x + mat[1] * vec.y + mat[2] * vec.z,
    mat[4] * vec.x + mat[5] * vec.y + mat[6] * vec.z,
    mat[8] * vec.x + mat[9] * vec.y + mat[10] * vec.z
  );
}

// Convert from linear to target log format
fn fromLinear(color: vec3<f32>, colorSpace: u32) -> vec3<f32> {
  switch (colorSpace) {
    case 0u: return color; // Linear
    case 1u: return vec3<f32>(linearToRec709(color.x), linearToRec709(color.y), linearToRec709(color.z)); // Rec709
    case 2u: return vec3<f32>(linearToLogC3(color.x), linearToLogC3(color.y), linearToLogC3(color.z)); // LogC3
    case 3u: return vec3<f32>(linearToLogC4(color.x), linearToLogC4(color.y), linearToLogC4(color.z)); // LogC4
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

// Tetrahedral interpolation for 3D LUT (optimized)
fn tetrahedralInterpolate(lut: texture_3d<f32>, sampler: sampler, uvw: vec3<f32>, size: u32, domainMin: vec3<f32>, domainMax: vec3<f32>) -> vec3<f32> {
  // Normalize to LUT domain
  let normUvw = (uvw - domainMin) / (domainMax - domainMin);
  let maxIndex = f32(size - 1);

  // Convert to grid coordinates
  let x = normUvw.x * maxIndex;
  let y = normUvw.y * maxIndex;
  let z = normUvw.z * maxIndex;

  let x0 = u32(floor(x));
  let y0 = u32(floor(y));
  let z0 = u32(floor(z));
  let x1 = min(x0 + 1, size - 1);
  let y1 = min(y0 + 1, size - 1);
  let z1 = min(z0 + 1, size - 1);

  let xd = x - f32(x0);
  let yd = y - f32(y0);
  let zd = z - f32(z0);

  // Get 8 corner values
  let c000 = textureSample(lut, sampler, vec3<f32>(f32(x0), f32(y0), f32(z0)) / f32(size - 1));
  let c100 = textureSample(lut, sampler, vec3<f32>(f32(x1), f32(y0), f32(z0)) / f32(size - 1));
  let c010 = textureSample(lut, sampler, vec3<f32>(f32(x0), f32(y1), f32(z0)) / f32(size - 1));
  let c110 = textureSample(lut, sampler, vec3<f32>(f32(x1), f32(y1), f32(z0)) / f32(size - 1));
  let c001 = textureSample(lut, sampler, vec3<f32>(f32(x0), f32(y0), f32(z1)) / f32(size - 1));
  let c101 = textureSample(lut, sampler, vec3<f32>(f32(x1), f32(y0), f32(z1)) / f32(size - 1));
  let c011 = textureSample(lut, sampler, vec3<f32>(f32(x0), f32(y1), f32(z1)) / f32(size - 1));
  let c111 = textureSample(lut, sampler, vec3<f32>(f32(x1), f32(y1), f32(z1)) / f32(size - 1));

  let xd = normUvw.x - f32(x0);
  let yd = normUvw.y - f32(y0);
  let zd = normUvw.z - f32(z0);

  // Standard 6-tetrahedron interpolation based on component ordering
  if (xd >= yd && yd >= zd) {
    // xd >= yd >= zd: Tetrahedron (000, 100, 110, 111)
    let t0 = c000;
    let t1 = mix(c000, c100, xd);
    let t2 = mix(c100, c110, yd);
    let t3 = mix(c110, c111, zd);
    return mix(mix(t0, t1, xd), mix(t2, t3, yd), zd);
  } else if (xd >= zd && zd >= yd) {
    // xd >= zd >= yd: (000, 100, 101, 111)
    let t0 = c000;
    let t1 = mix(c000, c100, xd);
    let t2 = mix(c100, c101, zd);
    let t3 = mix(c101, c111, yd);
    return mix(mix(c000, t1, xd), mix(t2, t3, yd), zd);
  } else if (yd >= xd && xd >= zd) {
    // yd >= xd >= zd: (000, 010, 110, 111)
    let t0 = c000;
    let t1 = mix(c000, c010, yd);
    let t2 = mix(c010, c110, xd);
    let t3 = mix(c110, c111, zd);
    return mix(mix(t0, t1, yd), mix(t2, t3, xd), zd);
  } else if (yd >= zd && zd >= xd) {
    // yd >= zd >= xd: (000, 010, 011, 111)
    let t0 = c000;
    let t1 = mix(c000, c010, yd);
    let t2 = mix(c010, c011, zd);
    let t3 = mix(c011, c111, xd);
    return mix(mix(t0, t1, yd), mix(t2, t3, zd), xd);
  } else if (zd >= xd && xd >= yd) {
    // zd >= xd >= yd: (000, 001, 101, 111)
    let t0 = c000;
    let t1 = mix(c000, c001, zd);
    let t2 = mix(c001, c101, xd);
    let t3 = mix(c101, c111, yd);
    return mix(mix(t0, t1, zd), mix(t2, t3, xd), yd);
  } else {
    // zd >= yd >= xd: (000, 001, 011, 111)
    let t0 = c000;
    let t1 = mix(c000, c001, zd);
    let t2 = mix(c001, c011, yd);
    let t3 = mix(c011, c111, xd);
    return mix(mix(t0, t1, zd), mix(t2, t3, yd), xd);
  }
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

  // Contrast/Pivot (luma-based)
  let luma = 0.2126 * r + 0.7152 * g + 0.0722 * b;
  let contrast = grade.contrast;
  let pivot = grade.pivot;
  r = luma + contrast * (r - luma) + (1.0 - contrast) * (pivot - luma);
  g = luma + contrast * (g - luma) + (1.0 - contrast) * (pivot - luma);
  b = luma + contrast * (b - luma) + (1.0 - contrast) * (pivot - luma);

  // Saturation
  let saturation = grade.saturation;
  if (saturation != 1.0) {
    let luma = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    r = luma + saturation * (r - luma);
    g = luma + saturation * (g - luma);
    b = luma + saturation * (b - luma);
  }

  // Temperature/Tint
  let temp = grade.temperature / 100.0;
  let tint = grade.tint / 100.0;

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

  // 2.5 Apply LUTs if enabled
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

  // 4. Apply curves (simplified - master curve only for now)
  // TODO: Implement full curve evaluation

  // 4. Apply target log format matrix
  var outColor = applyColorMatrix(linearColor, Params.targetMatrix);

  // 5. Convert to target log format
  outColor = fromLinear(outColor, Params.targetColorSpace);

  // 6. Output to sRGB for display
  let displayColor = fromLinear(outColor, 1u); // 1 = Rec709/sRGB

  // Write output
  textureStore(outputTexture, vec2<u32>(global_id.x, global_id.y), vec4<f32>(displayColor, 1.0));
}