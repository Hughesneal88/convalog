# LogConvert Desktop App Guide

Complete guide for using the LogConvert desktop application.

## Overview

The LogConvert desktop app provides a modern GUI for video log conversion and color grading with real-time GPU-accelerated preview.

## Installation

### Download
Download the latest release from [GitHub Releases](https://github.com/logconvert/logconvert/releases).

### System Requirements
- **Windows**: Windows 10+ (64-bit)
- **macOS**: macOS 12+ (Intel & Apple Silicon)
- **Linux**: Ubuntu 22.04+, Fedora 38+, Arch Linux
- **GPU**: Vulkan/Metal/DirectX12 compatible (for GPU preview)

## Getting Started

### First Launch
1. Launch LogConvert from your applications menu
2. The main window opens with three panels:
   - **Left**: Media Pool (import clips)
   - **Center**: Viewer (real-time preview)
   - **Right**: Grading Panel / Project Panel / Export Queue / Presets

### Creating a Project
1. Click **File > New Project** or press `Ctrl+N` (`Cmd+N` on macOS)
2. Enter project name and location
3. Click **Create**

### Importing Media
1. **Drag & drop** video files into the Media Pool
2. Or click **File > Import Media** (`Ctrl+I`)
3. Clips appear as thumbnails with metadata

### Basic Grading Workflow
1. Select a clip in the Media Pool
2. The clip appears in the Viewer
3. Switch to **Grading** tab in the right panel
4. Adjust Primary wheels (Lift/Gamma/Gain)
5. Add Curves, Qualifiers, Creative effects
4. Apply LUTs from the LUT Browser

### Exporting
1. Click **Export** tab or press `Ctrl+E`
2. Choose export preset or configure manually
5. Set output directory
5. Click **Export** or **Add to Queue**

---

## Interface Guide

### Media Pool (Left Panel)
- **Drag & drop** files to import
- **Right-click** for context menu: Preview, Remove, Relink, Properties
- **Thumbnails** show clip preview with metadata
- **Search/Filter** by name, log format, codec
- **Drag to reorder** clips

### Viewer (Center)
- **Real-time GPU preview** at proxy resolution
- **Playback controls**: Play/Pause, Step frame, Jump to timecode
- **Timecode display** with frame counter
- **Proxy resolution selector**: 1/2, 1/4, 1/8, Full
- **Scopes overlay**: Waveform, Vectorscope, Histogram, CIE xy
- **Zoom/Pan**: Mouse wheel zoom, middle-click pan
- **Overlays**: Safe areas, center cross, aspect ratios

### Grading Panel (Right - Grading Tab)
**Tabs:**
- **Primary**: Lift/Gamma/Gain wheels, Offset, Contrast/Pivot, Saturation, Temp/Tint
- **Curves**: Master, RGB, Hue vs Hue, Hue vs Sat, Luma vs Sat, Sat vs Sat
- **Qualifiers**: HSL keys with softness/clean black/white
- **Creative**: LUT blend, Halation, Grain, Gate Weave, Vignette
- **LUTs**: Browser with thumbnails, drag-to-apply, intensity control

**Keyboard Shortcuts:**
- `W` - Toggle Primary wheels
- `C` - Toggle Curves
- `Q` - Toggle Qualifiers
- `E` - Toggle Creative
- `L` - Toggle LUT browser
- `R` - Reset current tab
- `D` - Disable/enable grade

### Project Panel (Right - Project Tab)
- **Clips list** with metadata
- **Project settings**: Name, color management, proxy settings
- **Save/Load**: `.logconvert` project files
- **Recent projects** quick access

### Export Queue (Right - Export Tab)
- **Queue list** with progress bars
- **Presets**: ProRes 422/4444, H.264, HEVC, DNxHR
- **Custom settings**: Codec, bitrate, container, bit depth
- **Burn-in options**: Timecode, LUT name, clip metadata
- **Queue controls**: Pause, Resume, Retry, Remove, Clear completed

### Presets Panel
- **Built-in presets**: ProRes 422/4444, H.264, HEVC, DNxHR
- **Custom presets**: Save/load/share
- **Apply to queue**: Drag preset to queue items

---

## Keyboard Shortcuts

### Global
| Shortcut | Action |
|----------|--------|
| `Ctrl+N` / `Cmd+N` | New Project |
| `Ctrl+O` / `Cmd+O` | Open Project |
| `Ctrl+S` / `Cmd+S` | Save Project |
| `Ctrl+Shift+S` / `Cmd+Shift+S` | Save Project As |
| `Ctrl+I` / `Cmd+I` | Import Media |
| `Ctrl+E` / `Cmd+E` | Open Export Queue |
| `Ctrl+Q` / `Cmd+Q` | Quit |

### Viewer
| Shortcut | Action |
|----------|--------|
| `Space` | Play/Pause |
| `←` / `→` | Previous/Next Frame |
| `Shift+←` / `Shift+→` | Previous/Next Clip |
| `J` / `K` / `L` | Reverse / Pause / Forward |
| `Home` / `End` | First / Last Frame |
| `+` / `-` | Zoom In / Out |
| `0` | Fit to Window |
| `Z` | Toggle Zoom |
| `Middle Drag` | Pan |

### Grading
| Shortcut | Action |
|----------|--------|
| `W` | Primary Wheels |
| `C` | Curves |
| `Q` | Qualifiers |
| `E` | Creative |
| `L` | LUT Browser |
| `R` | Reset Current Tab |
| `D` | Disable/Enable Grade |
| `G` | Toggle Scopes |

### Timeline (Future)
| Shortcut | Action |
|----------|--------|
| `I` / `O` | In / Out Point |
| `B` | Blade (Cut) |
| `A` | Select Tool |
| `V` | Selection Tool |

---

## Color Management

### Supported Color Spaces
- **Input**: Rec.709, LogC3/4, S-Log2/3, V-Log, Canon Log, RED Log3G10, Apple Log, Linear
- **Working**: ACES 1.3 (AP0/AP1), Linear, Custom Matrix
- **Output**: Rec.709, P3-D65, Rec.2020, Custom

### ACES Workflow
1. Set **Color Management** to ACES 1.3
2. Select **IDT** for input camera (ARRI, Sony, etc.)
3. Set **ODT** for target output (LogC3, Rec709, P3-D65, etc.)
4. Apply grade in ACEScg working space

### OCIO Integration
- Load custom OCIO configs
- Select display/view transforms
- Per-clip OCIO override in clip properties

### LUT Workflow
1. Open **LUT Browser** (tab in Grading panel)
2. Browse `.cube`, `.3dl`, `.look` files
3. Drag to clip or drop on Viewer
4. Adjust **Intensity** and **Blend Mode**
5. **Bake** multiple LUTs + grade into single LUT

---

## Export & Delivery

### Export Presets
| Preset | Codec | Bit Depth | Use Case |
|--------|-------|-----------|----------|
| ProRes 422 Proxy | ProRes 422 | 10-bit | Offline/Proxy |
| ProRes 422 LT | ProRes 422 | 10-bit | Standard |
| ProRes 422 | ProRes 422 | 10-bit | Standard HQ |
| ProRes 422 HQ | ProRes 422 HQ | 10-bit | Broadcast |
| ProRes 4444 | ProRes 4444 | 12-bit | VFX/Archive |
| ProRes 4444 XQ | ProRes 4444 XQ | 12-bit | High-end VFX |
| H.264 High 4:2:2 | H.264 | 10-bit | Web/Streaming |
| HEVC Main 10 | HEVC | 10-bit | HDR Delivery |
| DNxHR HQX | DNxHR HQX | 12-bit | Avid Workflow |

### Burn-in Options
- **Timecode**: Recorded / Clip / Project
- **LUT Name**: Show applied LUT name
- **Clip Metadata**: Name, timecode, log format
- **Custom Text**: Custom burn-in text

### Batch Export
1. Add multiple clips to queue
2. Select preset or configure per clip
3. Set output directory
4. Click **Start Queue**
5. Monitor progress in Export Queue tab

---

## Performance Tuning

### GPU Acceleration
- **Auto**: Auto-detect best GPU (Metal/Vulkan/DX12)
- **Prefer Integrated**: Use iGPU for battery life
- **Prefer Discrete**: Use dGPU for performance
- **Disable GPU**: CPU-only fallback

### Proxy Settings
- **Resolution**: 1/2, 1/4, 1/8, Full
- **Codec**: ProRes Proxy, H.264, HEVC
- **Background Generation**: On import / On demand

### Memory Management
- **Frame Buffer Pool**: Pre-allocated buffers
- **Cache Size**: Auto / Manual (GB)
- **Swap to Disk**: When RAM exceeded

### Performance Tips
- Use **proxy resolution** for grading
- **Close unused scopes** to save GPU
- **Disable scopes** during playback
- Use **proxy resolution** for scrubbing
- Enable **background render** for smooth playback

---

## Troubleshooting

### Common Issues

| Issue | Solution |
|--------|----------|
| App won't start | Update GPU drivers, try `--disable-gpu` flag |
| Black viewer | Check GPU drivers, try CPU fallback |
| Slow playback | Lower proxy resolution, close scopes |
| Export fails | Check disk space, codec support, permissions |
| Color mismatch | Check color management settings, OCIO config |

### Log Files
- **Windows**: `%APPDATA%\LogConvert\logs`
- **macOS**: `~/Library/Logs/LogConvert`
- **Linux**: `~/.local/share/LogConvert/logs`

### Reset Settings
Delete config folder:
- **Windows**: `%APPDATA%\LogConvert`
- **macOS**: `~/Library/Application Support/LogConvert`
- **Linux**: `~/.config/LogConvert`

---

## Advanced Features

### Python Scripting (Future)
```python
import logconvert

pipeline = logconvert.ConversionPipeline(
    input="input.mov",
    target_log="LogC3",
    color_config=ColorConfig.Aces(idt="ARRI", odt="LogC3"),
    grade=GradeParams(primary=PrimaryGrade(lift=[0.1,0,0]))
)
result = logconvert.convert(pipeline)
```

### Command Line Integration
```bash
# Use CLI for batch processing
logconvert batch *.mov --to-log logc3 --preset "ProRes 422 HQ"

# Scripted grading
logconvert convert input.mov --grade grade.json -o output.mov
```

---

## Support & Resources

- **Documentation**: https://docs.logconvert.app
- **GitHub**: https://github.com/logconvert/logconvert
- **Discord**: https://discord.gg/logconvert
- **Issues**: https://github.com/logconvert/logconvert/issues

---

*LogConvert Desktop App v0.1.0* — Professional video log conversion and color grading