# CLI Reference

Complete reference for the `logconvert` command-line interface.

## Global Options

```
logconvert [OPTIONS] <COMMAND>
```

| Option | Description |
|--------|-------------|
| `-h, --help` | Show help |
| `-V, --version` | Show version |
| `-v, --verbose` | Verbose output |
| `--json` | Output JSON |

## Commands

### `probe` - Probe Video Metadata

```
logconvert probe [OPTIONS] <INPUT>
```

**Arguments:**
- `<INPUT>` - Input video file path

**Options:**
- `--json` - Output as JSON

**Examples:**
```bash
logconvert probe input.mov
logconvert probe input.mov --json
```

---

### `convert` - Convert Video Log Format

```
logconvert convert [OPTIONS] <INPUT> -o <OUTPUT>
```

**Arguments:**
- `<INPUT>` - Input video file path

**Options:**
- `-o, --output <PATH>` - Output file path (required)
- `--to-log <FORMAT>` - Target log format (default: logc3)
- `--lut <PATH>` - LUT file to apply (.cube, .3dl, .look)
- `--grade <PATH>` - Grade parameters JSON file
- `--codec <CODEC>` - Output codec [prores422, prores422hq, prores422lt, prores4444, prores4444xq, h264, hevc, dnxhrhqx]
- `--container <FORMAT>` - Container format [mov, mp4, mxf, mkv] (default: mov)
- `--bit-depth <BITS>` - Bit depth: 8, 10, 12, 16 (default: 10)
- `--preset <NAME>` - Export preset name
- `--overwrite` - Overwrite output file if exists
- `--preserve-metadata` - Preserve metadata (timecode, GPS, etc.)

**Log Formats:**
- `rec709` - Rec.709
- `logc3`, `logc4` - ARRI LogC3/LogC4
- `slog2`, `slog3` - Sony S-Log2/3
- `vlog`, `vlogl` - Panasonic V-Log/V-Log L
- `canonlog`, `clog2`, `clog3` - Canon Log/C-Log2/C-Log3
- `redlog3g10` - RED Log3G10
- `applelog` - Apple ProRes Log
- `lineear` - Linear

**Examples:**
```bash
# Basic conversion
logconvert convert input.mov --to-log logc3 -o output.mov

# With LUT and grade
logconvert convert input.mov --to-log logc3 --lut look.cube --grade grade.json -o output.mov

# Batch-friendly
logconvert convert input.mov --to-log logc3 -o output.mov --codec prores422hq --bit-depth 10
```

---

### `batch` - Batch Convert Multiple Files

```
logconvert batch [OPTIONS] <INPUTS>...
```

**Arguments:**
- `<INPUTS>...` - Input video files (multiple)

**Options:**
- `--to-log <FORMAT>` - Target log format (required)
- `--preset <NAME>` - Export preset name (required)
- `--output-dir <DIR>` - Output directory (default: current directory)
- `--codec <CODEC>` - Override preset codec
- `--container <FORMAT>` - Override preset container
- `--bit-depth <BITS>` - Override preset bit depth
- `--jobs <N>` - Parallel jobs (default: CPU count)
- `--continue-on-error` - Continue on individual failures

**Examples:**
```bash
logconvert batch *.mov --to-log logc3 --preset "ProRes 422 HQ" --output-dir ./output
logconvert batch *.mov --to-log logc3 --preset "ProRes 422 HQ" -j 4
```

---

### `probe` - Probe Video Metadata (alias for `probe`)

Same as `logconvert probe`.

---

### `lut-bake` - Bake LUT with Grade

```
logconvert lut-bake [OPTIONS] <GRADE_JSON> -o <OUTPUT>
```

**Arguments:**
- `<GRADE_JSON>` - Grade parameters JSON file

**Options:**
- `-o, --output <PATH>` - Output LUT file path (required)
- `--lut <PATH>` - LUT files to bake (multiple)
- `--intensity <FLOAT>` - Intensity for each LUT (multiple)
- `--grid-size <N>` - LUT grid size: 17, 33, 65 (default: 33)

**Example:**
```bash
logconvert lut-bake grade.json --lut lut1.cube --lut lut2.cube --intensity 1.0 --intensity 0.5 -o baked.cube
```

---

### `probe` - Probe Video File

```
logconvert probe <INPUT> [--json]
```

Shows video metadata: resolution, bit depth, codec, detected log format, color space, etc.

---

## Configuration Files

### Grade JSON Format

```json
{
  "primary": {
    "lift": [0.0, 0.0, 0.0],
    "gamma": [1.0, 1.0, 1.0],
    "gain": [1.0, 1.0, 1.0],
    "offset": [0.0, 0.0, 0.0],
    "contrast": 1.0,
    "pivot": 0.5,
    "saturation": 1.0,
    "temperature": 0,
    "tint": 0
  },
  "curves": {
    "master": [[0,0],[1,1]],
    "red": [[0,0],[1,1]],
    "green": [[0,0],[1,1]],
    "blue": [[0,0],[1,1]],
    "hue_vs_hue": [[0,0],[1,1]],
    "hue_vs_sat": [[0,0],[1,1]],
    "luma_vs_sat": [[0,0],[1,1]],
    "sat_vs_sat": [[0,0],[1,1]]
  },
  "qualifiers": [],
  "creative": {
    "lut_blend": 1.0,
    "halation": 0,
    "grain": 0,
    "gate_weave": 0,
    "vignette": 0
  }
}
```

### Export Presets

Built-in presets:
- `ProRes 422 Proxy`
- `ProRes 422 LT`
- `ProRes 422`
- `ProRes 422 HQ`
- `ProRes 4444`
- `ProRes 4444 XQ`
- `H.264 High 4:2:2`
- `HEVC Main 10`
- `DNxHR HQX`

Custom presets can be created in the desktop app or via CLI.

## Environment Variables

| Variable | Description |
|----------|-------------|
| `LOGCONVERT_FFMPEG_PATH` | Custom FFmpeg binary path |
| `LOGCONVERT_OCIO_CONFIG` | Custom OCIO config path |
| `LOGCONVERT_TEMP_DIR` | Temporary directory for processing |
| `RUST_LOG` | Logging level (trace, debug, info, warn, error) |

## Exit Codes

| Code | Meaning |
|--------|---------|
| 0 | Success |
| 1 | General error |
| 2 | Invalid arguments |
| 3 | Input file not found |
| 4 | Output path invalid |
| 5 | Conversion failed |
| 6 | Unsupported format |
| 7 | License/permission error |

## Shell Completions

Generate completions for your shell:

```bash
# Bash
logconvert --generate-completion bash > /usr/share/bash-completion/completions/logconvert

# Zsh
logconvert --generate-completion zsh > /usr/share/zsh/site-functions/_logconvert

# Fish
logconvert --generate-completion fish > ~/.config/fish/completions/logconvert.fish

# PowerShell
logconvert --generate-completion powershell > logconvert.ps1
```

## Exit Codes

| Code | Description |
|------|-------------|
| 0 | Success |
| 1 | General error |
| 2 | Invalid arguments |
| 2 | File not found |
| 3 | Conversion failed |
| 4 | Unsupported format |
| 5 | Permission denied |