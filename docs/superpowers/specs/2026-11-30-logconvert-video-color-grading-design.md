# LogConvert: Video Log Conversion & Color Grading Tool

**Date**: 2026-11-30
**Status**: Design Approved - Ready for Implementation Planning

---

## 1. Project Overview

### Problem Statement
Video professionals need a reliable tool to convert camera footage (Rec.709, various log formats) to Apple Log (or other target log formats) for color grading, apply LUTs/grades, and export high-quality deliverables. Current solutions are either expensive (DaVinci Resolve Studio), complex (FFmpeg CLI), or lack professional color science.

### Goals
1. **Desktop MVP**: Native app for professional color grading workflow (MP4, MOV, ProRes input)
2. **Core Engine**: Shared Rust/Python library for log conversion, LUT application, color transforms
3. **Web App (Phase 2)**: Browser-based grading with server-side rendering for collaboration

### Success Criteria
- Mathematically accurate log conversions (validated against reference images)
- Real-time GPU-accelerated preview on desktop
- Support for standard log formats: LogC, S-Log2/3, V-Log, Canon Log, RED Log3G10
- LUT import/export (.cube, .3dl) with blending
- Export to ProRes 422/4444, H.264/HEVC, DNxHR
- Batch processing via CLI

---

## 2. Architecture Overview

```
┌─────────────────────────────────────────────────────────────────┐
│                      logconvert-core (Rust)                      │
│  ┌─────────────┐ ┌─────────────┐ ┌─────────────┐ ┌───────────┐  │
│  │ FFmpeg Bind │ │ Color Math  │ │ LUT Engine  │ │ CLI Tool  │  │
│  │ (ffmpeg-next)│ │ (ACES, OCIO)│ │ (.cube,3dl) │ │ (logconvert)│ │
│  └─────────────┘ └─────────────┘ └─────────────┘ └───────────┘  │
│                              │                                    │
│              ┌───────────────┼───────────────┐                    │
│              ▼               ▼               ▼                    │
│      ┌─────────────┐ ┌─────────────┐ ┌─────────────┐             │
│      │   Tauri     │ │  Python     │ │   WASM      │             │
│      │  Desktop    │ │  Bindings   │ │  (Preview)  │             │
│      │   App       │ │  (PyO3)     │ │             │             │
│      └─────────────┘ └─────────────┘ └─────────────┘             │
│                                                                 │
└─────────────────────────────────────────────────────────────────┘
                              │
              ┌───────────────┴───────────────┐  (Phase 2)
              ▼                               ▼
      ┌─────────────┐                 ┌─────────────┐
      │   Next.js   │                 │  FastAPI    │
      │  Frontend   │◄── WebSocket ──►│  Backend    │
      │  (React 19) │                 │  + Celery   │
      └─────────────┘                 └─────────────┘
                                              │
                                    ┌─────────┴─────────┐
                                    ▼                   ▼
                              ┌─────────┐         ┌─────────┐
                              │  Redis  │         │  S3/MinIO│
                              │  Queue  │         │ Storage  │
                              └─────────┘         └─────────┘
```

---

## 3. Core Conversion Engine (`logconvert-core`)

### 3.1 Responsibilities
- Video decode/encode via FFmpeg (ffmpeg-next crate)
- Color space transforms (Rec.709 ↔ Linear ↔ Log formats)
- ACES 1.3 IDT/ODT support via OCIO configs
- 3D LUT parsing, interpolation, application (.cube, .3dl, .look)
- LUT baking (combine grade + LUTs → single export LUT)
- Metadata preservation (timecode, color tags, camera metadata)

### 3.2 Supported Log Formats
| Format | Camera Systems | Transform Method |
|--------|---------------|------------------|
| LogC (v3/v4) | ARRI Alexa | ARRI LUT + Matrix |
| S-Log2 / S-Log3 | Sony Venice, FX6, A7S | Sony LUT + Curve |
| V-Log / V-Log L | Panasonic Varicam, S1H | Panasonic LUT |
| Canon Log / C-Log 2/3 | Canon C300, C70, R5 | Canon LUT |
| RED Log3G10 | RED Komodo, V-Raptor | RED SDK / LUT |
| Apple Log | iPhone 15 Pro, Final Cut | Apple LUT |

### 3.3 API Surface (Rust)
```rust
pub struct ConversionPipeline {
    pub input: VideoInput,
    pub target_log: LogFormat,
    pub color_config: ColorConfig,  // ACES, OCIO, or custom
    pub luts: Vec<LutLayer>,
    pub grade: GradeParams,
    pub output: OutputConfig,
}

pub fn convert(pipeline: ConversionPipeline) -> Result<VideoOutput>;
pub fn probe(input: &Path) -> VideoMetadata;
pub fn bake_lut(grade: &GradeParams, luts: &[LutLayer], grid: u32) -> Lut3D;
```

### 3.4 Python Bindings (PyO3)
- Expose core API for ML/color science extensions
- NumPy array support for frame-level processing
- Integration with `colour-science` Python package

### 3.5 CLI Tool (`logconvert`)
```bash
logconvert convert input.mov --to-log logc --lut grade.cube --out output.mov
logconvert batch *.mov --to-log slog3 --preset broadcast
logconvert probe input.mov --json
logconvert lut-bake grade.cube --intensity 0.75 --out baked.cube
```

---

## 4. Desktop Application (Tauri v2)

### 4.1 Tech Stack
- **Framework**: Tauri v2 (Rust backend + Web frontend)
- **Frontend**: Leptos (Rust WASM) or React 19 + Vite
- **GPU**: wgpu for cross-platform compute shaders (Metal/Vulkan/DX12)
- **FFmpeg**: Static link or sidecar binary (ffmpeg-next)

### 4.2 Key Features
| Feature | Implementation |
|---------|----------------|
| Real-time Preview | GPU shader pipeline (wgpu) at proxy resolution |
| Full-res Export | Background FFmpeg job with progress |
| Project Files | `.logconvert` (JSON + embedded LUTs) |
| Batch Queue | Parallel job processing with priority |
| Scopes | Waveform, Vectorscope, Parade via compute shaders |
| Color Management | OCIO config selector, ACES 1.3 default |

### 4.3 UI Layout
```
┌────────────────────────────────────────────────────────────┐
│ Toolbar: File | Edit | View | Color | Window | Help        │
├──────────────┬────────────────────────────────┬─────────────┤
│  Media Pool  │                                │  Inspector  │
│  (Clips,     │       Viewer (Canvas)          │  - Primary  │
│   LUTs,      │       + Overlay Scopes         │  - Curves   │
│   Projects)  │                                │  - LUTs     │
├──────────────┴────────────────────────────────┴─────────────┤
│ Timeline (single clip for MVP, multi-track future)          │
└────────────────────────────────────────────────────────────┘
```

---

## 5. Web Application (Phase 2)

### 5.1 Frontend (Next.js 15 + React 19)
- **Upload**: Uppy + Tus for resumable chunked upload
- **Preview**: Canvas 2D / WebGL for real-time proxy grading
- **Scopes**: WebGL shaders for waveform/vectorscope
- **Timeline**: Future multi-clip support

### 5.2 Backend (FastAPI + Celery + Redis)
- **API**: REST + WebSocket for job progress
- **Queue**: Celery workers with FFmpeg processing
- **Storage**: S3-compatible (MinIO local, AWS S3, Cloudflare R2)
- **Proxy Pipeline**: Original → H.264 proxy → Grade → Full-res render

### 5.3 Processing Flow
```
Upload (chunked) 
    → Transcode to Proxy (H.264 1080p, fast)
    → Grade on Proxy (real-time WebGL)
    → Submit Grade Decisions
    → Server Full-res Render (original quality + grade)
    → Download / Cloud Delivery
```

---

## 6. Color Grading Pipeline Details

### 6.1 Input Analysis
- FFprobe for codec, resolution, bit depth, color primaries, transfer function
- Heuristic log format detection (metadata + histogram analysis)
- User override for misdetected formats

### 6.2 Log Conversion Pipeline
```
Input (Camera RGB) 
    → IDT (Input Device Transform) → ACES2065-1 (Linear AP0)
    → RRT (Reference Rendering Transform) 
    → ODT (Output Device Transform) → Target Log (LogC, S-Log, etc.)
```
- Fallback: Matrix + Curve when ACES IDT unavailable
- 32-bit float internal precision

### 6.3 Grading Tools
| Category | Tools |
|----------|-------|
| Primary | Lift/Gamma/Gain, Offset, Contrast, Pivot, Saturation, Temperature/Tint |
| Curves | RGB Master, R/G/B, Hue vs Hue, Hue vs Sat, Luma vs Sat, Sat vs Sat |
| Qualifiers | HSL Keys (Hue, Sat, Luma ranges), Softness, Clean Black/White |
| Creative | LUT Blend (0-100%), Film Halation, Grain, Gate Weave, Vignette |
| Monitoring | Waveform (RGB/Y/Parade), Vectorscope (75%/100%), Histogram, CIE xy |

### 6.4 LUT System
- **Import**: Parse .cube (Irida/Resolve), .3dl (Lustre), .look (Sony), .icc
- **Interpolation**: Tetrahedral (3D) + Linear (1D shaper)
- **Grid Sizes**: 17³, 33³, 65³ (configurable on export)
- **Baking**: Compose multiple LUTs + grade params → single LUT

### 6.5 Export Pipeline
| Codec | Profile | Bit Depth | Use Case |
|-------|---------|-----------|----------|
| ProRes | 422 / 422 HQ / 4444 / 4444 XQ | 10/12-bit | Mastering, Post |
| H.264 | High 4:2:2 / High 4:4:4 | 8/10-bit | Delivery, Web |
| HEVC | Main 10 / Main 4:2:2 10 | 10-bit | HDR, Efficient Delivery |
| DNxHR | HQX / 444 | 10/12-bit | Avid Workflows |

---

## 7. Data Models

### 7.1 Project File (`.logconvert`)
```json
{
  "version": 1,
  "clips": [
    {
      "id": "uuid",
      "source": "path/to/original.mov",
      "metadata": { ... },
      "pipeline": {
        "input_log": "slog3",
        "target_log": "logc",
        "color_config": "aces-1.3",
        "grade": { "lift": [0,0,0], "gamma": [1,1,1], "gain": [1,1,1], ... },
        "luts": [{"path": "lut.cube", "intensity": 0.8, "enabled": true}]
      }
    }
  ],
  "export_preset": "prores-4444",
  "color_management": "aces"
}
```

### 7.2 Job Queue (Web Backend)
```json
{
  "job_id": "uuid",
  "status": "pending|processing|completed|failed",
  "input_url": "s3://bucket/input.mov",
  "pipeline_json": { ... },
  "progress": 0.0,
  "output_url": "s3://bucket/output.mov",
  "created_at": "ISO8601",
  "started_at": "ISO8601",
  "completed_at": "ISO8601"
}
```

---

## 8. Technical Decisions & Trade-offs

| Decision | Choice | Rationale |
|----------|--------|-----------|
| Core Language | Rust | Memory safety, performance, FFmpeg bindings, WASM target |
| Desktop Framework | Tauri v2 | Native performance, small bundle, Rust ecosystem |
| Web Backend | FastAPI + Celery | Python color science ecosystem, async, proven queue |
| Color Science | OCIO + ACES 1.3 | Industry standard, camera vendor support |
| GPU API | wgpu | Cross-platform (Metal/Vulkan/DX12/WebGPU) |
| LUT Format | .cube primary | Widest support (Resolve, FFmpeg, OCIO) |
| Proxy Codec | H.264 1080p | Fast decode, broad hardware support |

---

## 9. Development Phases

### Phase 1: Core Engine + CLI (Weeks 1-4)
- [ ] `logconvert-core` Rust crate with FFmpeg bindings
- [ ] Log conversion pipeline (Rec.709 → Linear → Log formats)
- [ ] LUT parser (.cube, .3dl) + tetrahedral interpolation
- [ ] CLI tool with convert/batch/probe/lut-bake commands
- [ ] Unit tests with reference images (ARRI, Sony, Panasonic test footage)

### Phase 2: Desktop App MVP (Weeks 5-8)
- [ ] Tauri project setup with Leptos/React frontend
- [ ] Media pool, viewer with GPU preview (wgpu)
- [ ] Grading panel: Primary, Curves, LUT blending
- [ ] Scopes: Waveform, Vectorscope, Parade
- [ ] Project save/load (.logconvert)
- [ ] Export queue with ProRes/H.264/HEVC presets

### Phase 3: Polish & Validation (Weeks 9-10)
- [ ] Color accuracy validation against Resolve reference
- [ ] Performance optimization (GPU shader tuning)
- [ ] Documentation, README, release binaries
- [ ] Homebrew/Scoop/Chocolatey packaging

### Phase 4: Web App (Future - Separate Initiative)
- [ ] Next.js frontend with chunked upload
- [ ] FastAPI + Celery backend
- [ ] Proxy grading workflow
- [ ] Team/sharing features

---

## 10. Testing Strategy

### 10.1 Unit Tests (Rust)
- Color math: matrix transforms, curve functions, LUT interpolation
- FFmpeg pipeline: probe, decode, encode with various codecs
- File I/O: .cube/.3dl parsing, project serialization

### 10.2 Integration Tests
- Golden master: reference frames from Resolve for known inputs
- Round-trip: Log → Linear → Log identity (within tolerance)
- LUT bake: grade + LUT → baked LUT → apply = same result

### 10.3 Visual Regression
- Screenshot comparison for viewer/scopes
- Test footage: ARRI LogC, Sony S-Log3, Panasonic V-Log, Canon Log

---

## 11. Risks & Mitigations

| Risk | Impact | Mitigation |
|------|--------|------------|
| FFmpeg binding complexity | High | Start with ffmpeg-next, fallback to CLI wrapper |
| Color science accuracy | Critical | Validate against ACES reference, Resolve round-trip |
| GPU shader compatibility | Medium | wgpu abstraction, CPU fallback for scopes |
| Large file handling (web) | High | Chunked upload, proxy workflow, streaming |
| Licensing (ProRes encode) | Legal | FFmpeg ProRes encode is LGPL; document requirements |

---

## 12. Appendix: Reference Resources

- ACES 1.3 Specification: https://github.com/ampas/aces-dev
- OpenColorIO: https://opencolorio.org/
- ARRI LogC Curve: https://www.arri.com/
- Sony S-Log Whitepaper
- Panasonic V-Log Specification
- FFmpeg Filter Graph: `lut3d`, `colorcorrect`, `curves`
- wgpu Examples: https://github.com/gfx-rs/wgpu
- Tauri v2: https://tauri.app/