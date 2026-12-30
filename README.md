# LogConvert

Professional video log conversion and color grading tool with a shared Rust core engine, CLI, and Tauri desktop app.

## Features

- **Log Format Support:** ARRI LogC, Sony S-Log2/3, Panasonic V-Log, Canon Log, RED Log3G10, Apple ProRes Log, and more
- **Color Science:** ACES 1.3, OCIO 2.x, custom LUTs, 3D LUT tetrahedral interpolation
- **Grading Tools:** Primary wheels (LGG), curves, qualifiers, creative effects
- **GPU Acceleration:** wgpu compute shaders for real-time preview
- **Batch Processing:** Export queue with presets (ProRes, H.264, HEVC, DNxHR)
- **Cross-platform:** Windows, macOS, Linux

## Installation

### Download Binaries

Download pre-built binaries from [GitHub Releases](https://github.com/Hughesneal88/convalog/releases).

Available builds:
- `logconvert-x86_64-unknown-linux-gnu.tar.gz` — Linux (x86_64)
- `logconvert-x86_64-pc-windows-msvc.zip` — Windows (x86_64), includes FFmpeg DLLs
- `logconvert-aarch64-apple-darwin.tar.gz` — macOS (Apple Silicon)

#### Install (Linux / macOS)
```bash
# Linux / macOS
tar -xzf logconvert-<target>.tar.gz
sudo mv logconvert /usr/local/bin/
```

#### Install (Windows PowerShell)
```powershell
# Windows (PowerShell)
Expand-Archive .\logconvert-x86_64-pc-windows-msvc.zip -DestinationPath .
```

### Build from Source

#### Prerequisites
- Rust 1.78+
- FFmpeg 7.x
- OpenColorIO 2.x
- wgpu 0.19+
- Tauri v2 (for desktop app)

#### Building
```bash
# Core library and CLI
cargo build --release --workspace

# Desktop app
cd crates/logconvert-desktop
cargo tauri build
```

## Quick Start

### CLI Usage
```bash
# Probe video metadata
logconvert probe input.mov

# Convert log format
logconvert convert input.mov --to-log logc3 -o output.mov

# Batch convert
logconvert batch *.mov --to-log logc3 --preset "ProRes 422 HQ"

# Probe and export LUT
logconvert lut-bake grade.json --lut lut1.cube --lut lut2.cube -o baked.cube
```

### Desktop App
```bash
logconvert-desktop
```

## Documentation

- [CLI Reference](docs/cli.md)
- [Desktop App Guide](docs/desktop.md)
- [Color Science](docs/color-science.md)

## Supported Formats

### Input Log Formats
- ARRI LogC3, LogC4
- Sony S-Log2, S-Log3
- Panasonic V-Log, V-Log L
- Canon Log, C-Log2, C-Log3
- RED Log3G10, Log3G12
- Apple ProRes Log
- Blackmagic Design Film
- Nikon N-Log
- Fuji F-Log
- Linear / Rec.709

### Output Formats
- Apple ProRes (422 Proxy, LT, Standard, HQ, 4444, 4444 XQ)
- H.264 / H.265 (HEVC)
- DNxHR (LB, SQ, HQ, HQX)
- Raw Video

### LUT Formats
- `.cube` (Resolve/Iridas)
- `.3dl` (Lustre)
- `.look` (Sony)

## Color Science

LogConvert uses industry-standard color science:

- **ACES 1.3** via OpenColorIO 2.x
- **Tetrahedral 3D LUT interpolation** (no banding)
- **Primary grading:** Lift/Gamma/Gain/Offset/Contrast/Pivot/Saturation/Temp/Tint
- **Curves:** Master, RGB, Hue vs Hue/Sat, Luma vs Sat
- **HSL Qualifiers** with softness
- **Creative:** LUT blend, halation, grain, gate weave, vignette

## Development

### Prerequisites
- Rust 1.78+
- FFmpeg 7.x
- OpenColorIO 2.x
- wgpu 0.19+
- Tauri v2 (for desktop app)

### Building
```bash
# Core library and CLI
cargo build --release --workspace

# Desktop app
cd crates/logconvert-desktop
cargo tauri build
```

## License

LGPL-2.1 for FFmpeg components, MIT/Apache-2.0 for project code.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

## Community

- [GitHub Discussions](https://github.com/Hughesneal88/convalog/discussions)
- [Discord](https://discord.gg/logconvert)
- [Issue Tracker](https://github.com/Hughesneal88/convalog/issues)
