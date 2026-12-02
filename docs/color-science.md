# Color Science Documentation

Comprehensive guide to LogConvert's color science implementation.

## Overview

LogConvert implements professional color science for video log conversion and color grading, based on industry standards:

- **ACES 1.3** (Academy Color Encoding System)
- **OCIO 2.x** (OpenColorIO)
- **ITU-R BT.2100** (HDR)
- **ITU-R BT.709** (Rec.709)
- **ITU-R BT.2020** (Rec.2020)
- **SMPTE ST 2084** (PQ)
- **ARIB STD-B67** (HLG)

## Supported Log Formats

### ARRI
| Format | Description | Transfer Function |
|--------|-------------|-------------------|
| LogC3 | ARRI ALEXA Classic/XT/Plus | LogC3 (EI800) |
| LogC4 | ARRI ALEXA 35 / ALEXA Mini LF | LogC4 (EI800) |

### Sony
| Format | Description | Transfer Function |
|--------|-------------|-------------------|
| S-Log2 | Sony F65, F55, F5, FS7 | S-Log2 / S-Gamut |
| S-Log3 | Sony VENICE, FX9, FX6, A7S III | S-Log3 / S-Gamut3.Cine |

### Panasonic
| Format | Description | Transfer Function |
|--------|-------------|-------------------|
| V-Log | VariCam, EVA1, S1H, GH5 | V-Log / V-Gamut |
| V-Log L | Legacy VariCam | V-Log L / V-Gamut |

### Canon
| Format | Camera | Transfer Function |
|---------|--------|-------------------|
| Canon Log | C300, C500, C100 | Canon Log |
| C-Log2 | C300 Mark III, C70 | C-Log2 |
| C-Log3 | C70, R5 C, R3 | C-Log3 |

### RED
| Format | Camera | Transfer Function |
|--------|--------|-------------------|
| RED Log3G10 | RED EPIC/WEAPON | RED Log3G10 |
| RED Log3G12 | RED KOMODO, V-RAPTOR | RED Log3G12 |

### Apple
| Format | Device | Transfer Function |
|--------|--------|-------------------|
| Apple ProRes Log | iPhone 13 Pro+, iPad Pro | Apple Log |

### Other
| Format | Vendor | Transfer Function |
|--------|--------|-------------------|
| Blackmagic Film | Blackmagic Design | BMD Film Gen 1-5 |
| Nikon N-Log | Nikon Z9, Z8, Z6 III | N-Log |
| Fuji F-Log | Fujifilm GFX, X-H2S | F-Log / F-Log2 |

## Color Spaces

### Working Spaces
| Space | Primaries | White Point | Use Case |
|-------|-----------|-------------|----------|
| **ACEScg** | AP1 | D60 | VFX/CG Compositing |
| **ACES2065-1** | AP0 | D60 | Archival/Interchange |
| **ACEScct** | AP1 | D60 | Grading (Log-like) |
| **Rec.709/sRGB** | BT.709 | D65 | SDR Display |
| **Rec.2020** | BT.2020 | D65 | UHD/WCG |
| **P3-D65** | DCI-P3 | D65 | Digital Cinema |
| **P3-DCI** | DCI-P3 | DCI White | D-Cinema |
| **sRGB** | BT.709 | D65 | Web/sRGB |

### Camera Native Spaces
| Camera | Native Space | Primaries | Transfer |
|--------|--------------|-----------|----------|
| ARRI Alexa | LogC3/4 | AP0/AP1 | LogC |
| Sony VENICE | S-Log3 | S-Gamut3.Cine | S-Log3 |
| Sony FX3 | S-Log3 | S-Gamut3 | S-Log3 |
| Panasonic V-Log | V-Log | V-Gamut | V-Log |
| Canon C-Log3 | C-Log3 | Cinema Gamut | C-Log3 |
| RED Log3G10 | RED Log3G10 | REDWideGamutRGB | Log3G10 |

## Log Curve Mathematics

### Transfer Functions

#### Rec.709 (BT.709)
```
E = 4.5 * L                    ; L ≤ 0.018
E = 1.099 * L^0.45 - 0.099    ; L > 0.018

L = E / 4.5                           ; E ≤ 0.081
L = ((E + 0.099) / 1.099)^(1/0.45)   ; E > 0.081
```

#### ARRI LogC3
```
CUT = 0.010591
A = 5.555556, B = 0.052272, C = 0.247190
D = 0.385537, E = 5.367655, F = 0.092809

logC3_to_linear(v) = (v - B) / A                    ; v < CUT
                   exp((v - C) / D) * E + F         ; v ≥ CUT

linear_to_logC3(v):
  if v < CUT:  A * v + B
  else: C + D * ln((v - F) / E)
```

#### Sony S-Log3
```
A = 10^0.45 - 1 ≈ 1.826
B = 10^(10*0.45 - 10) - 1 ≈ 0.0087
CUT = 0.01125

S-Log3_to_linear(v):
  if v < CUT: (v - B) / A
  else: ((v + 1) / A)^(1/0.45) - 1

linear_to_SLog3(v):
  if v < CUT/A: A * v + B
  else: A * v^0.45 - 1
```

#### Panasonic V-Log
```
CUT1 = 0.01, CUT2 = 0.181
vLog_to_linear(v):
  if v ≤ 0.01: (v - 0.125) / 5.6
  elif v < 0.181: (v - 0.125) / 5.6
  else: ((v - 0.56) / 0.28)^2.5
```

#### Canon Log / C-Log2 / C-Log3
```
Canon Log family uses similar formulation to LogC3
with different constants per variant.
```

#### RED Log3G10
```
Similar to LogC3 with different constants.
Designed for RED's sensor characteristics.
```

## Color Space Conversions

### RGB ↔ XYZ (sRGB/D65)
```
[X]   [0.4124  0.3576  0.1805] [R]
[Y] = [0.2126  0.7152  0.0722] [G]
[Z]   [0.0193  0.1192  0.9505] [B]
```

### XYZ → Lab (D65)
```
f(t) = t^(1/3)           if t > δ^3
       t / (3δ^2) + 4/29  otherwise
where δ = 6/29

L* = 116 * f(Y/Yn) - 16
a* = 500 * (f(X/Xn) - f(Y/Yn))
b* = 200 * (f(Y/Yn) - f(Z/Zn))

White point D65: Xn=0.95047, Yn=1.0, Zn=1.08883
```

### sRGB ↔ Linear
```
sRGB → Linear:
  C = C_linear / 12.92                    ; C ≤ 0.04045
  C = ((C + 0.055) / 1.055)^2.4         ; else

Linear → sRGB:
  C ≤ 0.0031308: C * 12.92
  else: 1.055 * C^(1/2.4) - 0.055
```

## ACES Workflow

### ACES 1.3 Pipeline
```
Input (Camera) → IDT → ACEScg (Working) → ODT → Output
```

### IDT (Input Device Transform)
| Camera | IDT |
|--------|-----|
| ARRI Alexa | ARRI LogC3 / LogC4 |
| Sony VENICE | S-Log3 / S-Gamut3.Cine |
| Sony FX3 | S-Log3 / S-Gamut3 |
| Panasonic V-Log | V-Log / V-Gamut |
| Canon C-Log3 | Canon Log 3 / Cinema Gamut |
| RED | RED Log3G10 / REDWideGamutRGB |

### ODT (Output Device Transform)
| Target | ODT |
|--------|-----|
| Rec.709 | sRGB / Rec.709 |
| P3-D65 | P3-D65 |
| Rec.2020 | Rec.2020 |
| LogC3 | LogC3 |
| sRGB | sRGB |

### ACES Clip Levels
- **ACEScg**: [0, ∞) - scene-referred
- **ACEScct**: [0, ~1.3] - log-like encoding
- **ACEScct** recommended for grading

## Log Conversion Pipeline

```
Input (Log) → IDT → Linear (ACEScg) → Grade → ODT → Output (Target Log)
```

### Log → Linear → Log Pipeline
```
Input Log → Inverse Curve → Linear → Matrix → Target Curve → Output Log
```

### Matrix Conversion
```
[RGB_out] = M * [RGB_in]

M = M_target^-1 * M_input
```

### Color Matrix Examples
```
BT.709 → AP0 (ACEScg):
[ 0.629  0.318  0.053 ]
[ 0.188  0.645  0.167 ]
[ 0.045  0.072  0.883 ]

BT.2020 → AP0:
[ 0.6274  0.3293  0.0443 ]
[ 0.0691  0.9195  0.0114 ]
[ 0.0164  0.0464  0.9382 ]
```

## 3D LUT Tetrahedral Interpolation

### Algorithm
Cube divided into 6 tetrahedra based on component ordering:
1. R ≥ G ≥ B
2. R ≥ B ≥ G
3. G ≥ R ≥ B
4. G ≥ B ≥ R
5. B ≥ R ≥ G
7. B ≥ G ≥ R

Interpolation weights sum to 1.0, preserving color accuracy.

### LUT Sizes
| Size | Points | Memory (RGB, 16-bit) | Quality |
|------|--------|---------------------|---------|
| 17³  | 4,913  | ~96 KB              | Preview |
| 33³  | 35,937 | ~700 KB             | Standard |
| 65³  | 274,625| ~5.3 MB             | High Quality |

## Color Grading Math

### Primary Grade (LGG Order)
```
1. Lift:  C_out = C + lift * (1 - C)
2. Gamma: C_out = C^gamma
3. Gain:   C_out = C * gain
4. Offset: C_out = C + offset
3. Contrast: C = (C - pivot) * contrast + pivot
3. Saturation: C = luma + sat * (C - luma)
4. Temp/Tint: RGB matrix rotation
```

### Contrast/Pivot Formula
```
C_out = (C - pivot) * contrast + pivot
```

### Saturation
```
luma = 0.2126*R + 0.7152*G + 0.0722*B
C_out = luma + sat * (C - luma)
```

### Temperature/Tint
```
Temp: + = warmer (more R, less B)
Tint:  + = magenta (more R+B, less G)

Matrix approximation:
R *= 1 + temp*0.15
G *= 1 + temp*0.05
B *= 1 - temp*0.15

Tint: R *= 1+tint*0.1, G *= 1-tint*0.2, B *= 1+tint*0.1
```

## Tetrahedral Interpolation (3D LUT)

### 6-Tetrahedron Decomposition
Cube divided into 6 tetrahedra based on component ordering:
1. R ≥ G ≥ B: (0,0,0)→(1,0,0)→(1,1,0)→(1,1,1)
2. R ≥ B ≥ G: (0,0,0)→(1,0,0)→(1,0,1)→(1,1,1)
3. G ≥ R ≥ B: (0,0,0)→(0,1,0)→(1,1,0)→(1,1,1)
4. G ≥ B ≥ R: (0,0,0)→(0,1,0)→(0,1,1)→(1,1,1)
5. B ≥ R ≥ G: (0,0,0)→(0,0,1)→(1,0,1)→(1,1,1)
7. B ≥ G ≥ R: (0,0,0)→(0,0,1)→(0,1,1)→(1,1,1)

### Interpolation Weights
```
Given normalized coordinates (xd, yd, zd) in [0,1):
Order determines tetrahedron and weights
Weights sum to 1.0
```

## OCIO Configuration

### Minimal ACES Config
```yaml
ocio_profile_version: 2
search_path: [luts, aces]

roles:
  color_picking: ACES - ACEScg
  compositing_log: ACES - ACEScg
  scene_linear: ACES - ACEScg
  compositing_log: ACES - ACEScg
  data: ACES - ACEScg
  texture_paint: ACES - ACEScg
  matte_paint: ACES - ACEScg
  color_timing: ACES - ACEScg
  color_grading: ACES - ACEScg
  cg_rendering: ACES - ACEScg
  compositing: ACES - ACEScg
  texture_paint: ACES - ACEScg
  default: ACES - ACEScg
```

## GPU Implementation Notes

### wgpu Compute Shader
- Workgroup size: 16x16x1
- Shared memory for LUT domain
- Precomputed constants in uniform buffer
- Tetrahedral interpolation in compute shader

### Performance Targets
- 1920x1080 @ 60fps proxy
- 3840x2160 @ 30fps proxy
- < 16ms/frame for 60fps
- < 33ms/frame for 30fps

### Memory
- Input: 1920x1080 RGBA32F = 32 MB/frame
- LUT 33³: 35,937 × 3 × 4 = 432 KB
- LUT 65³: 274,625 × 3 × 4 = 3.3 MB

## References

1. ARRI LogC3/LogC4 White Papers
2. Sony S-Log3 Technical Summary
3. Panasonic V-Log Specification
4. Canon Log 2/3 White Papers
5. RED Log3G10 Specification
7. SMPTE ST 2084 (PQ)
8. ARIB STD-B67 (HLG)
9. ITU-R BT.2100, BT.2100
10. Academy ACES 1.3 Specification
11. OpenColorIO 2.x Documentation
12. SMPTE ST 2065-1 (ACES)