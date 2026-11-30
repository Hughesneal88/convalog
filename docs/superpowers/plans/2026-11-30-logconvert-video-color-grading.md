# LogConvert Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a professional video log conversion and color grading tool with a shared Rust core engine, CLI, and Tauri desktop app.

**Architecture:** Rust crate `logconvert-core` with FFmpeg bindings (ffmpeg-next) and OCIO/ACES color science, exposed via CLI and Tauri v2 desktop app with wgpu GPU acceleration. Python bindings via PyO3 for ML extensions.

**Tech Stack:** Rust 1.78+, ffmpeg-next, ocio, wgpu, Tauri v2, React 19 + Vite (frontend), PyO3, cargo-nextest

**Spec:** `docs/superpowers/specs/2026-11-30-logconvert-video-color-grading-design.md`

## Global Constraints

- Rust edition: 2021
- Minimum Rust version: 1.78 (MSRV)
- FFmpeg: ffmpeg-next crate (bindings to FFmpeg 7.x)
- Color science: ocio crate (OpenColorIO 2.x) + ACES 1.3 configs
- GPU: wgpu 0.19+ for cross-platform compute (Metal/Vulkan/DX12)
- Desktop: Tauri v2 with React 19 + Vite 5
- Testing: cargo-nextest, golden-master reference frames from DaVinci Resolve
- Licensing: LGPL-2.1 for FFmpeg components, MIT/Apache-2.0 for project code
- Platform: Windows 10+, macOS 12+, Linux (Ubuntu 22.04+)
- No external services required for desktop MVP

## Review Focus

1. **Incorrect log format detection** → probe should return best-guess with confidence; user must be able to override
2. **Color space mismatch on export** → output file must have correct color tags (primaries, transfer, matrix) matching target log format
3. **LUT interpolation artifacts** → tetrahedral interpolation must not produce banding; test with 17³, 33³, 65³ grids
4. **GPU shader precision loss** → wgpu compute shaders must use f32 for color math; verify against CPU reference
5. **Large file memory pressure** → FFmpeg frame streaming must not buffer full video; test with 4K 10-bit 2-hour file

---

### Task 1: Project Scaffolding & Workspace Setup

**Files:**
- Create: `Cargo.toml` (workspace root)
- Create: `crates/logconvert-core/Cargo.toml`
- Create: `crates/logconvert-cli/Cargo.toml`
- Create: `crates/logconvert-desktop/Cargo.toml`
- Create: `.github/workflows/ci.yml`
- Create: `rust-toolchain.toml`
- Create: `.gitignore`

**Interfaces:**
- Produces: Workspace structure for all crates

- [ ] **Step 1: Write workspace Cargo.toml**

```toml
[workspace]
resolver = "2"
members = [
    "crates/logconvert-core",
    "crates/logconvert-cli",
    "crates/logconvert-desktop",
]
exclude = ["crates/logconvert-desktop/app"]  # Tauri app handled separately

[workspace.dependencies]
ffmpeg-next = "0.8"
ocio = "0.2"
wgpu = "0.19"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
thiserror = "1.0"
tracing = "0.1"
tracing-subscriber = "0.3"
clap = { version = "4.5", features = ["derive", "env"] }
anyhow = "1.0"
uuid = { version = "1.8", features = ["v4", "serde"] }
image = "0.25"
```

- [ ] **Step 2: Create crate Cargo.toml files with correct dependencies**

- [ ] **Step 3: Set up CI workflow (cargo check, test, clippy, fmt)**

- [ ] **Step 4: Add rust-toolchain.toml with MSRV 1.78**

- [ ] **Step 5: Commit**

```bash
git add Cargo.toml crates/*/Cargo.toml .github/workflows/ci.yml rust-toolchain.toml .gitignore
git commit -m "chore: scaffold workspace with core, cli, desktop crates"
```

---

### Task 2: Video Metadata Probing (`logconvert-core`)

**Files:**
- Create: `crates/logconvert-core/src/probe.rs`
- Create: `crates/logconvert-core/src/metadata.rs`
- Create: `crates/logconvert-core/src/error.rs`
- Create: `tests/probe_test.rs`

**Interfaces:**
- Produces: `probe(path: &Path) -> Result<VideoMetadata>`, `VideoMetadata` struct

- [ ] **Step 1: Write failing test for probe**

```rust
#[test]
fn test_probe_returns_metadata() {
    let metadata = probe(Path::new("test_assets/slog3_1080p.mov")).unwrap();
    assert_eq!(metadata.width, 1920);
    assert_eq!(metadata.height, 1080);
    assert_eq!(metadata.bit_depth, 10);
    assert!(metadata.detected_log_format.is_some());
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo nextest run -p logconvert-core probe_test --no-fail-fast`
Expected: FAIL - module not found

- [ ] **Step 3: Implement `VideoMetadata` struct and `probe()` function in `probe.rs`**

```rust
pub struct VideoMetadata {
    pub width: u32,
    pub height: u32,
    pub bit_depth: u8,
    pub codec: String,
    pub color_primaries: Option<ColorPrimaries>,
    pub transfer_characteristic: Option<TransferCharacteristic>,
    pub matrix_coefficients: Option<MatrixCoefficients>,
    pub detected_log_format: Option<LogFormat>,
    pub confidence: f32,  // 0.0-1.0
    pub duration_seconds: f64,
    pub frame_rate: Rational,
}
```

Use ffmpeg-next `format::context::input()` and `avformat_find_stream_info`.

- [ ] **Step 4: Implement log format heuristic detection**

Heuristics: check transfer_characteristic + color_primaries + vendor metadata (ARRI, Sony, Panasonic, Canon, RED tags).

- [ ] **Step 5: Run test to verify it passes**

Run: `cargo nextest run -p logconvert-core probe_test`
Expected: PASS

- [ ] **Step 6: Commit**

```bash
git add crates/logconvert-core/src/probe.rs crates/logconvert-core/src/metadata.rs crates/logconvert-core/src/error.rs tests/probe_test.rs
git commit -m "feat(core): add video metadata probing with log format detection"
```

---

### Task 3: Color Space Types & ACES/OCIO Integration (`logconvert-core`)

**Files:**
- Create: `crates/logconvert-core/src/color.rs`
- Create: `crates/logconvert-core/src/ocio.rs`
- Create: `tests/color_test.rs`

**Interfaces:**
- Consumes: `VideoMetadata` from Task 2
- Produces: `LogFormat`, `ColorConfig`, `ColorTransform` traits, `apply_ocio_transform()`

- [ ] **Step 1: Write failing test for LogFormat enum and conversion matrix**

```rust
#[test]
fn test_log_format_conversion_matrices() {
    let slog3 = LogFormat::SLog3;
    let matrix = slog3.to_linear_matrix();
    // Verify matrix values match Sony spec
    assert!((matrix[0][0] - 0.629).abs() < 0.001);
}
```

- [ ] **Step 2: Run test to verify it fails**

- [ ] **Step 3: Implement `LogFormat` enum with all supported formats**

```rust
pub enum LogFormat {
    Rec709,
    LogC3, LogC4,
    SLog2, SLog3,
    VLog, VLogL,
    CanonLog, CLog2, CLog3,
    RedLog3G10,
    AppleLog,
    Linear,
}
```

Each variant has: `to_linear_curve()`, `from_linear_curve()`, `matrix_ap0_to_ap1()`, `matrix_ap1_to_ap0()`.

- [ ] **Step 4: Implement `ColorConfig` for ACES/OCIO selection**

```rust
pub enum ColorConfig {
    Aces { version: AcesVersion, idt: String, odt: String },
    Ocio { config_path: PathBuf, display: String, view: String },
    Custom { matrix: Mat3, curve: CurveParams },
}
```

- [ ] **Step 5: Implement OCIO integration via `ocio` crate**

`fn apply_ocio_transform(input: &[f32], config: &ColorConfig) -> Result<Vec<f32>>`

- [ ] **Step 6: Run tests**

Run: `cargo nextest run -p logconvert-core color_test`
Expected: PASS

- [ ] **Step 7: Commit**

```bash
git add crates/logconvert-core/src/color.rs crates/logconvert-core/src/ocio.rs tests/color_test.rs
git commit -m "feat(core): add color space types, log formats, and OCIO/ACES integration"
```

---

### Task 4: 3D LUT Parser & Interpolation (`logconvert-core`)

**Files:**
- Create: `crates/logconvert-core/src/lut.rs`
- Create: `crates/logconvert-core/src/lut_parser.rs`
- Create: `tests/lut_test.rs`

**Interfaces:**
- Produces: `Lut3D`, `Lut1D`, `parse_cube()`, `parse_3dl()`, `interpolate_tetrahedral()`

- [ ] **Step 1: Write failing test for .cube parsing and interpolation**

```rust
#[test]
fn test_parse_cube_and_interpolate() {
    let lut = parse_cube(include_bytes!("../test_assets/identity.cube")).unwrap();
    assert_eq!(lut.size, 33);
    let out = lut.interpolate([0.5, 0.5, 0.5]);
    assert!((out[0] - 0.5).abs() < 0.001);
}
```

- [ ] **Step 2: Run test to verify it fails**

- [ ] **Step 3: Implement `Lut3D` struct with tetrahedral interpolation**

```rust
pub struct Lut3D {
    pub size: u32,
    pub data: Vec<[f32; 3]>,  // size^3 * 3 floats
    pub domain_min: [f32; 3],
    pub domain_max: [f32; 3],
}

impl Lut3D {
    pub fn interpolate(&self, rgb: [f32; 3]) -> [f32; 3] { ... }
    pub fn interpolate_tetrahedral(&self, rgb: [f32; 3]) -> [f32; 3] { ... }
}
```

- [ ] **Step 4: Implement .cube parser (Irida/Resolve format)**

Handle: `LUT_3D_SIZE`, `DOMAIN_MIN/MAX`, comments, multiple lines per entry.

- [ ] **Step 5: Implement .3dl parser (Lustre format)**

Handle: 3D LUT with optional 1D shapers, different header format.

- [ ] **Step 6: Implement .look parser (Sony format) - basic support**

- [ ] **Step 7: Add LUT composition/baking**

```rust
pub fn bake_luts(base: &Lut3D, grade: &GradeParams, overlays: &[LutLayer]) -> Lut3D { ... }
```

- [ ] **Step 8: Run tests**

Run: `cargo nextest run -p logconvert-core lut_test`
Expected: PASS

- [ ] **Step 9: Commit**

```bash
git add crates/logconvert-core/src/lut.rs crates/logconvert-core/src/lut_parser.rs tests/lut_test.rs
git commit -m "feat(core): add 3D LUT parsing (.cube, .3dl, .look) and tetrahedral interpolation"
```

---

### Task 5: Grading Parameters & Color Math (`logconvert-core`)

**Files:**
- Create: `crates/logconvert-core/src/grade.rs`
- Create: `tests/grade_test.rs`

**Interfaces:**
- Produces: `GradeParams`, `PrimaryGrade`, `CurveSet`, `Qualifier`, `apply_grade()`

- [ ] **Step 1: Write failing test for primary grading (LGG)**

```rust
#[test]
fn test_primary_grade_lgg() {
    let grade = GradeParams::default().with_lift([0.1, 0.0, -0.05]);
    let input = [0.5, 0.5, 0.5];
    let output = apply_primary(&input, &grade.primary);
    // Lift affects shadows: 0.5 * (1 - 0.5) + 0.1 ≈ 0.35
    assert!((output[0] - 0.35).abs() < 0.02);
}
```

- [ ] **Step 2: Run test to verify it fails**

- [ ] **Step 3: Implement `GradeParams` with all grading tools**

```rust
pub struct GradeParams {
    pub primary: PrimaryGrade,      // lift, gamma, gain, offset, contrast, pivot, saturation, temp, tint
    pub curves: CurveSet,           // master, rgb, hue_vs_hue, hue_vs_sat, luma_vs_sat, sat_vs_sat
    pub qualifiers: Vec<Qualifier>, // HSL keys with softness
    pub creative: CreativeGrade,    // lut_blend, halation, grain, gate_weave, vignette
}
```

- [ ] **Step 4: Implement primary grade math (LGG + offset + contrast/pivot + sat + temp/tint)**

Order: Lift → Gamma → Gain → Offset → Contrast/Pivot → Saturation → Temp/Tint

- [ ] **Step 5: Implement curve evaluation (Catmull-Rom spline for smooth curves)**

- [ ] **Step 6: Implement HSL qualifier with softness/clean black/white**

- [ ] **Step 7: Run tests**

Run: `cargo nextest run -p logconvert-core grade_test`
Expected: PASS

- [ ] **Step 8: Commit**

```bash
git add crates/logconvert-core/src/grade.rs tests/grade_test.rs
git commit -m "feat(core): add grading parameters (primary, curves, qualifiers, creative)"
```

---

### Task 6: FFmpeg Pipeline - Decode/Encode (`logconvert-core`)

**Files:**
- Create: `crates/logconvert-core/src/pipeline.rs`
- Create: `crates/logconvert-core/src/ffmpeg_utils.rs`
- Create: `tests/pipeline_test.rs`

**Interfaces:**
- Consumes: `VideoMetadata`, `ColorConfig`, `GradeParams`, `Lut3D`
- Produces: `ConversionPipeline`, `convert()`, `encode_frame()`

- [ ] **Step 1: Write failing test for full pipeline (decode → process → encode)**

```rust
#[test]
fn test_pipeline_rec709_to_logc() {
    let pipeline = ConversionPipeline {
        input: VideoInput::File("test_assets/rec709_1080p.mov".into()),
        target_log: LogFormat::LogC3,
        color_config: ColorConfig::Custom { ... },
        luts: vec![],
        grade: GradeParams::default(),
        output: OutputConfig::default().with_codec(Codec::ProRes422),
    };
    let output = convert(pipeline).unwrap();
    assert!(output.path.exists());
}
```

- [ ] **Step 2: Run test to verify it fails**

- [ ] **Step 3: Implement `ConversionPipeline` and `convert()` function**

Frame flow:
```
Decode (FFmpeg) → Color Transform (CPU or GPU) → Encode (FFmpeg)
```

- [ ] **Step 4: Implement frame-by-frame processing with color transforms**

For each frame:
1. Decode to f32 planar (RGB or YUV)
2. Apply log conversion: Input Log → Linear → Target Log
3. Apply grade (primary → curves → qualifiers → creative)
4. Apply LUTs (in order, with blend intensities)
5. Encode to target codec

- [ ] **Step 5: Implement output configuration with codec presets**

```rust
pub struct OutputConfig {
    pub codec: Codec,
    pub profile: String,
    pub bit_depth: u8,
    pub color_tags: ColorTags,  // primaries, transfer, matrix
    pub container: Container,
}
```

- [ ] **Step 6: Implement metadata preservation (timecode, tags)**

Copy timecode, GPS, camera metadata from input to output.

- [ ] **Step 7: Run tests**

Run: `cargo nextest run -p logconvert-core pipeline_test`
Expected: PASS

- [ ] **Step 8: Commit**

```bash
git add crates/logconvert-core/src/pipeline.rs crates/logconvert-core/src/ffmpeg_utils.rs tests/pipeline_test.rs
git commit -m "feat(core): add FFmpeg decode/process/encode pipeline with color transforms"
```

---

### Task 7: CLI Tool (`logconvert-cli`)

**Files:**
- Create: `crates/logconvert-cli/src/main.rs`
- Create: `crates/logconvert-cli/src/commands.rs`
- Create: `tests/cli_test.rs`

**Interfaces:**
- Consumes: `logconvert-core` public API
- Produces: `logconvert` binary with convert/batch/probe/lut-bake commands

- [ ] **Step 1: Write failing test for CLI convert command**

```rust
#[test]
fn test_cli_convert() {
    let output = Command::new("cargo")
        .args(["run", "-p", "logconvert-cli", "--", "convert", "input.mov", "--to-log", "logc", "-o", "output.mov"])
        .output().unwrap();
    assert!(output.status.success());
}
```

- [ ] **Step 2: Run test to verify it fails**

- [ ] **Step 3: Implement CLI with clap derive**

```rust
#[derive(Subcommand)]
enum Commands {
    Convert {
        input: PathBuf,
        #[arg(long)] to_log: LogFormat,
        #[arg(long)] lut: Option<PathBuf>,
        #[arg(long)] grade: Option<PathBuf>,  // JSON grade params
        #[arg(short, long)] output: PathBuf,
        #[arg(long)] codec: Option<Codec>,
    },
    Batch {
        inputs: Vec<PathBuf>,
        #[arg(long)] to_log: LogFormat,
        #[arg(long)] preset: String,
    },
    Probe {
        input: PathBuf,
        #[arg(long)] json: bool,
    },
    LutBake {
        grade: PathBuf,
        #[arg(long)] lut: Vec<PathBuf>,
        #[arg(long)] intensity: Vec<f32>,
        #[arg(long)] grid_size: u32,
        #[arg(short, long)] output: PathBuf,
    },
}
```

- [ ] **Step 4: Implement each command calling core API**

- [ ] **Step 5: Add progress reporting with indicatif**

- [ ] **Step 6: Run tests**

Run: `cargo nextest run -p logconvert-cli cli_test`
Expected: PASS

- [ ] **Step 7: Commit**

```bash
git add crates/logconvert-cli/src/main.rs crates/logconvert-cli/src/commands.rs tests/cli_test.rs
git commit -m "feat(cli): add logconvert CLI with convert, batch, probe, lut-bake commands"
```

---

### Task 8: Tauri Desktop App Setup

**Files:**
- Create: `crates/logconvert-desktop/Cargo.toml` (update)
- Create: `crates/logconvert-desktop/src/main.rs`
- Create: `crates/logconvert-desktop/tauri.conf.json`
- Create: `crates/logconvert-desktop/app/` (React + Vite frontend)

**Interfaces:**
- Consumes: `logconvert-core` via Rust commands
- Produces: Tauri app with Rust backend + React frontend

- [ ] **Step 1: Initialize Tauri v2 project structure**

```bash
cd crates/logconvert-desktop && cargo tauri init --name logconvert --template react-vite
```

- [ ] **Step 2: Configure tauri.conf.json**

```json
{
  "identifier": "com.logconvert.app",
  "productName": "LogConvert",
  "version": "0.1.0",
  "build": { "frontendDist": "../app/dist", "devUrl": "http://localhost:5173" },
  "app": { "windows": [{ "title": "LogConvert", "width": 1600, "height": 1000 }] },
  "bundle": { "active": true, "targets": "all" }
}
```

- [ ] **Step 3: Add Tauri commands for core operations**

```rust
#[tauri::command]
async fn probe_video(path: String) -> Result<VideoMetadata, String> { ... }

#[tauri::command]
async fn convert_video(pipeline: ConversionPipeline) -> Result<ConversionResult, String> { ... }

#[tauri::command]
async fn export_lut(lut: Lut3D, path: String) -> Result<(), String> { ... }
```

- [ ] **Step 4: Set up React 19 + Vite 5 + TypeScript**

- [ ] **Step 5: Run dev build to verify**

Run: `cargo tauri dev`
Expected: App window opens

- [ ] **Step 6: Commit**

```bash
git add crates/logconvert-desktop/
git commit -m "feat(desktop): Tauri v2 app scaffold with React 19 + Vite frontend"
```

---

### Task 9: Desktop UI - Media Pool & Project Management

**Files:**
- Create: `crates/logconvert-desktop/app/src/components/MediaPool.tsx`
- Create: `crates/logconvert-desktop/app/src/components/ProjectPanel.tsx`
- Create: `crates/logconvert-desktop/app/src/stores/projectStore.ts`
- Create: `crates/logconvert-desktop/app/src/types/project.ts`

**Interfaces:**
- Consumes: Tauri commands from Task 8
- Produces: Media pool UI, project save/load (.logconvert)

- [ ] **Step 1: Write failing test for project serialization**

```typescript
test('project saves and loads correctly', () => {
  const project = createTestProject();
  const json = serializeProject(project);
  const loaded = deserializeProject(json);
  expect(loaded.clips.length).toBe(project.clips.length);
});
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cd crates/logconvert-desktop/app && npm test -- --run`
Expected: FAIL

- [ ] **Step 3: Implement project store with Zustand**

```typescript
interface ProjectState {
  clips: Clip[];
  exportPreset: ExportPreset;
  colorManagement: ColorManagement;
  saveProject: (path: string) => Promise<void>;
  loadProject: (path: string) => Promise<void>;
}
```

- [ ] **Step 4: Implement MediaPool component (drag-drop, clip thumbnails)**

- [ ] **Step 5: Implement project file format (.logconvert JSON)**

- [ ] **Step 6: Run tests**

Expected: PASS

- [ ] **Step 7: Commit**

```bash
git add crates/logconvert-desktop/app/src/components/MediaPool.tsx crates/logconvert-desktop/app/src/components/ProjectPanel.tsx crates/logconvert-desktop/app/src/stores/projectStore.ts crates/logconvert-desktop/app/src/types/project.ts
git commit -m "feat(desktop): media pool and project management with .logconvert format"
```

---

### Task 10: Desktop UI - Viewer with GPU Preview (wgpu)

**Files:**
- Create: `crates/logconvert-desktop/app/src/components/Viewer.tsx`
- Create: `crates/logconvert-desktop/src/gpu/` (Rust wgpu shaders)
- Create: `crates/logconvert-desktop/src/gpu/preview_shader.wgsl`
- Create: `crates/logconvert-desktop/src/gpu/preview_pipeline.rs`

**Interfaces:**
- Consumes: Video frames from FFmpeg, grade params from UI
- Produces: Real-time GPU preview at proxy resolution

- [ ] **Step 1: Write failing test for shader compilation**

```rust
#[test]
fn test_preview_shader_compiles() {
    let shader = include_str!("preview_shader.wgsl");
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        source: wgpu::ShaderSource::Wgsl(shader.into()),
        label: Some("preview"),
    });
    assert!(module.is_valid());
}
```

- [ ] **Step 2: Run test to verify it fails**

- [ ] **Step 3: Implement wgpu preview pipeline in Rust**

```rust
struct PreviewPipeline {
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: wgpu::ComputePipeline,
    bind_group_layout: wgpu::BindGroupLayout,
}

impl PreviewPipeline {
    fn process(&mut self, input: &Texture, grade: &GradeParams, luts: &[Lut3D]) -> Texture { ... }
}
```

- [ ] **Step 4: Implement WGSL shader for color transforms**

- Log conversion (matrix + curve)
- Primary grade (LGG, contrast, pivot, sat, temp/tint)
- 3D LUT tetrahedral interpolation
- Output to sRGB for display

- [ ] **Step 5: Implement React Viewer component with canvas**

Receive frames via Tauri event, draw to canvas, overlay scopes.

- [ ] **Step 6: Implement proxy frame extraction (FFmpeg decode at 1/4 resolution)**

- [ ] **Step 7: Run tests**

Run: `cargo nextest run -p logconvert-desktop gpu_test`
Expected: PASS

- [ ] **Step 8: Commit**

```bash
git add crates/logconvert-desktop/app/src/components/Viewer.tsx crates/logconvert-desktop/src/gpu/
git commit -m "feat(desktop): GPU-accelerated preview with wgpu compute shaders"
```

---

### Task 11: Desktop UI - Grading Panel & Scopes

**Files:**
- Create: `crates/logconvert-desktop/app/src/components/GradingPanel.tsx`
- Create: `crates/logconvert-desktop/app/src/components/Scopes.tsx`
- Create: `crates/logconvert-desktop/app/src/components/CurveEditor.tsx`
- Create: `crates/logconvert-desktop/app/src/components/LutBrowser.tsx`

**Interfaces:**
- Consumes: Project store, grade params
- Produces: Grading controls, real-time scopes (waveform, vectorscope, parade)

- [ ] **Step 1: Write failing test for scope calculations**

```typescript
test('waveform calculates correct luminance', () => {
  const frame = createTestFrame();
  const waveform = calculateWaveform(frame);
  expect(waveform.length).toBe(1920); // width
});
```

- [ ] **Step 2: Run test to verify it fails**

- [ ] **Step 3: Implement GradingPanel with tabs**

Tabs: Primary | Curves | Qualifiers | Creative | LUTs

- [ ] **Step 4: Implement Primary controls (LGG wheels, offset, contrast, pivot, sat, temp/tint)**

- [ ] **Step 5: Implement CurveEditor (Catmull-Rom spline, multiple curve types)**

- [ ] **Step 6: Implement Scopes with wgpu compute shaders**

- Waveform: Y, RGB, Parade
- Vectorscope: 75%/100% targets, skin tone line
- Histogram: RGB, Luma
- CIE xy diagram

- [ ] **Step 7: Implement LUT browser with thumbnail previews**

- [ ] **Step 8: Run tests**

Expected: PASS

- [ ] **Step 9: Commit**

```bash
git add crates/logconvert-desktop/app/src/components/GradingPanel.tsx crates/logconvert-desktop/app/src/components/Scopes.tsx crates/logconvert-desktop/app/src/components/CurveEditor.tsx crates/logconvert-desktop/app/src/components/LutBrowser.tsx
git commit -m "feat(desktop): grading panel with primary, curves, qualifiers, creative, LUTs, and scopes"
```

---

### Task 12: Desktop Export Queue & Batch Processing

**Files:**
- Create: `crates/logconvert-desktop/src/export_queue.rs`
- Create: `crates/logconvert-desktop/app/src/components/ExportQueue.tsx`
- Create: `crates/logconvert-desktop/app/src/components/ExportPresets.tsx`

**Interfaces:**
- Consumes: Project clips, export config
- Produces: Background export jobs with progress, preset system

- [ ] **Step 1: Write failing test for export queue**

```rust
#[test]
fn test_export_queue_processes_jobs() {
    let mut queue = ExportQueue::new();
    queue.add_job(create_test_job());
    queue.add_job(create_test_job());
    assert_eq!(queue.pending(), 2);
}
```

- [ ] **Step 2: Run test to verify it fails**

- [ ] **Step 3: Implement ExportQueue with async job processing**

```rust
struct ExportQueue {
    jobs: Arc<Mutex<VecDeque<ExportJob>>>,
    workers: usize,
    running: AtomicUsize,
}

impl ExportQueue {
    async fn process(&self) { ... }
    fn add_job(&self, job: ExportJob) { ... }
}
```

- [ ] **Step 4: Implement export presets (ProRes 422/4444, H.264, HEVC, DNxHR)**

```rust
pub const PRESETS: &[ExportPreset] = &[
    ExportPreset { name: "ProRes 422 HQ", codec: Codec::ProRes422HQ, bit_depth: 10, ... },
    ExportPreset { name: "ProRes 4444 XQ", codec: Codec::ProRes4444XQ, bit_depth: 12, ... },
    ExportPreset { name: "H.264 High 4:2:2", codec: Codec::H264, profile: "high422", ... },
    ExportPreset { name: "HEVC Main 10", codec: Codec::Hevc, profile: "main10", ... },
    ExportPreset { name: "DNxHR HQX", codec: Codec::DnxhrHqx, ... },
];
```

- [ ] **Step 5: Implement burn-in options (timecode, LUT name, clip metadata)**

- [ ] **Step 6: Implement React ExportQueue component with progress bars**

- [ ] **Step 7: Run tests**

Expected: PASS

- [ ] **Step 8: Commit**

```bash
git add crates/logconvert-desktop/src/export_queue.rs crates/logconvert-desktop/app/src/components/ExportQueue.tsx crates/logconvert-desktop/app/src/components/ExportPresets.tsx
git commit -m "feat(desktop): export queue with presets (ProRes, H.264, HEVC, DNxHR) and burn-in"
```

---

### Task 13: Golden Master Tests & Color Accuracy Validation

**Files:**
- Create: `tests/golden_master/`
- Create: `tests/golden_master/reference_frames/` (git-lfs)
- Create: `tests/accuracy_test.rs`

**Interfaces:**
- Consumes: Full pipeline from Task 6
- Produces: Validated color accuracy against DaVinci Resolve references

- [ ] **Step 1: Generate reference frames in DaVinci Resolve**

For each test clip (ARRI LogC, Sony S-Log3, Panasonic V-Log, Canon Log):
- Import to Resolve
- Set project to ACES 1.3
- Apply IDT for camera, ODT to target log (LogC3)
- Export reference frames (EXR, 32-bit float)

- [ ] **Step 2: Write golden master test**

```rust
#[test]
fn test_logc_conversion_accuracy() {
    let output = convert(ConversionPipeline {
        input: VideoInput::File("test_assets/arri_logc.mov".into()),
        target_log: LogFormat::LogC3,
        color_config: ColorConfig::Aces { idt: "ARRI".into(), odt: "LogC3".into(), ... },
        ...
    }).unwrap();
    
    let diff = compare_frames(&output.frames[0], &reference_frames::ARRI_LOGC_TO_LOGC[0]);
    assert!(diff.max_error < 0.002); // < 0.2% error
    assert!(diff.mean_error < 0.0005);
}
```

- [ ] **Step 3: Implement frame comparison with SSIM and delta-E**

- [ ] **Step 4: Test round-trip accuracy (Log → Linear → Log)**

- [ ] **Step 5: Test LUT bake accuracy**

- [ ] **Step 6: Run tests**

Run: `cargo nextest run -p logconvert-core accuracy_test`
Expected: PASS (all formats within tolerance)

- [ ] **Step 7: Commit**

```bash
git add tests/golden_master/ tests/accuracy_test.rs
git commit -m "test: add golden master validation against DaVinci Resolve references"
```

---

### Task 14: Performance Optimization & Polish

**Files:**
- Modify: `crates/logconvert-core/src/pipeline.rs`
- Modify: `crates/logconvert-desktop/src/gpu/preview_pipeline.rs`
- Create: `benches/`

**Interfaces:**
- Consumes: Existing pipeline and GPU code
- Produces: Optimized performance, release binaries

- [ ] **Step 1: Add benchmarks for critical paths**

```rust
#[bench]
fn bench_pipeline_throughput(b: &mut Bencher) {
    b.iter(|| convert(test_pipeline()));
}
```

- [ ] **Step 2: Profile and optimize FFmpeg frame streaming (zero-copy where possible)**

- [ ] **Step 3: Optimize wgpu shader (reduce register pressure, use workgroup memory)**

- [ ] **Step 4: Add SIMD optimizations for color math (packed_simd)**

- [ ] **Step 5: Test memory usage with 4K 10-bit 2-hour file**

- [ ] **Step 6: Run benches**

Run: `cargo bench`
Expected: > 60fps proxy preview, > 2x realtime export for ProRes 422

- [ ] **Step 7: Commit**

```bash
git add crates/logconvert-core/src/pipeline.rs crates/logconvert-desktop/src/gpu/preview_pipeline.rs benches/
git commit -m "perf: optimize pipeline throughput and GPU shader performance"
```

---

### Task 15: Documentation, Packaging & Release

**Files:**
- Create: `README.md`
- Create: `docs/cli.md`
- Create: `docs/desktop.md`
- Create: `docs/color-science.md`
- Create: `crates/logconvert-cli/completions/` (shell completions)
- Create: `.github/workflows/release.yml`

**Interfaces:**
- Consumes: All previous tasks
- Produces: User-facing documentation, installable binaries

- [ ] **Step 1: Write comprehensive README**

- Installation (Homebrew, Scoop, Cargo, Binaries)
- Quick start (CLI and Desktop)
- Color science overview
- Supported formats table

- [ ] **Step 2: Write CLI documentation**

All commands with examples.

- [ ] **Step 3: Write Desktop app documentation**

UI guide, grading workflow, export presets.

- [ ] **Step 4: Write color science documentation**

ACES/OCIO config, log format specs, LUT handling.

- [ ] **Step 5: Generate shell completions (bash, zsh, fish, PowerShell)**

- [ ] **Step 6: Set up release workflow (cross-compile Windows/macOS/Linux)**

- [ ] **Step 7: Create Homebrew formula, Scoop manifest**

- [ ] **Step 8: Tag v0.1.0 and publish release**

```bash
git tag v0.1.0
git push origin v0.1.0
```

- [ ] **Step 9: Commit**

```bash
git add README.md docs/ crates/logconvert-cli/completions/ .github/workflows/release.yml
git commit -m "docs: add comprehensive documentation and release packaging"
```

---

## Execution Handoff

Plan complete and saved to `docs/superpowers/plans/2026-11-30-logconvert-video-color-grading.md`. Please review the plan. Does it capture what you want?

**For this plan I recommend Subagent-driven**, because:
- 15 tasks with clear interfaces between them
- Independent testability per task
- Color accuracy validation requires independent verification
- A shipped color math bug would be costly to fix post-release

Would you like me to proceed with Subagent-driven execution, or do you prefer Native?