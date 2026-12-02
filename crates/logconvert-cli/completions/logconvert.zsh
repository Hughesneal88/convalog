#compdef logconvert

_logconvert() {
    local -a subcommands
    subcommands=(
        'convert:Convert a video file to a target log format'
        'batch:Batch convert multiple video files'
        'probe:Probe video file metadata'
        'lut-bake:Bake LUTs with grade parameters'
    )

    local -a global_opts
    global_opts=(
        '--help:Show help'
        '--version:Show version'
        '--verbose:Verbose output'
        '--json:Output JSON'
    )

    local -a convert_opts
    convert_opts=(
        '--to-log:Target log format'
        '--lut:LUT file to apply'
        '--grade:Grade parameters JSON file'
        '--output:Output file path'
        '--codec:Output codec'
        '--container:Output container format'
        '--bit-depth:Bit depth'
        '--preset:Export preset name'
        '--overwrite:Overwrite output file'
        '--preserve-metadata:Preserve metadata'
    )

    local -a batch_opts
    batch_opts=(
        '--to-log:Target log format'
        '--preset:Export preset name'
        '--output-dir:Output directory'
        '--codec:Output codec'
        '--container:Output container format'
        '--bit-depth:Bit depth'
        '--jobs:Number of parallel jobs'
        '--continue-on-error:Continue on error'
    )

    local -a probe_opts
    probe_opts=(
        '--json:Output as JSON'
    )

    local -a lut_bake_opts
    lut_bake_opts=(
        '--lut:LUT file to bake'
        '--intensity:Intensity for each LUT'
        '--grid-size:LUT grid size'
        '--output:Output LUT file'
    )

    _arguments -C \
        ${global_opts} \
        '(-h --help)'{-h,--help}'[Show help]' \
        '(-v --version)'{-v,--version}'[Show version]' \
        '--verbose[Verbose output]' \
        '--json[Output JSON]' \
        '*:subcommand:->subcmds' \
        '*::arg:->args' && return 0

    if (( CURRENT == 1 )); then
        _describe 'command' subcommands
        return
    fi

    local subcmd=${words[2]}
    case $subcmd in
        convert)
            _arguments -C \
                ${global_opts} \
                ${convert_opts} \
                '*:input file:_files -g "*.(mov|mp4|mxf|mkv|avi|r3d|ari|braw)"' \
                && return 0
            ;;
        batch)
            _arguments -C \
                ${global_opts} \
                ${batch_opts} \
                '*:input files:_files -g "*.(mov|mp4|mxf|mkv|avi|r3d|ari|braw)"' \
                && return 0
            ;;
        probe)
            _arguments -C \
                ${global_opts} \
                ${probe_opts} \
                '*:input file:_files -g "*.(mov|mp4|mxf|mkv|avi|r3d|ari|braw)"' \
                && return 0
            ;;
        lut-bake)
            _arguments -C \
                ${global_opts} \
                ${lut_bake_opts} \
                '*:grade file:_files -g "*.json"' \
                && return 0
            ;;
    esac
}

# File completion for specific arguments
_logconvert_files() {
    case $words[2] in
        convert|probe)
            _files -g '*.(mov|mp4|mxf|mkv|avi|r3d|ari|braw)'
            ;;
        batch)
            _files -g '*.(mov|mp4|mxf|mkv|avi|r3d|ari|braw)'
            ;;
        lut-bake)
            _files -g '*.json'
            ;;
    esac
}

# Option completion for specific flags
_logconvert_options() {
    case $words[-1] in
        --to-log)
            _values 'log format' \
                'rec709' 'logc3' 'logc4' 'slog2' 'slog3' 'vlog' 'vlogl' \
                'canonlog' 'clog2' 'clog3' 'redlog3g10' 'applelog' 'linear'
            ;;
        --codec)
            _values 'codec' \
                'prores422' 'prores422hq' 'prores422lt' 'prores4444' 'prores4444xq' \
                'h264' 'hevc' 'dnxhrhqx' 'dnxhrhq' 'rawvideo'
            ;;
        --container)
            _values 'container' 'mov' 'mp4' 'mxf' 'mkv'
            ;;
        --bit-depth)
            _values 'bit depth' '8' '10' '12' '16'
            ;;
        --preset)
            _values 'preset' \
                'ProRes_422_Proxy' 'ProRes_422_LT' 'ProRes_422' 'ProRes_422_HQ' \
                'ProRes_4444' 'ProRes_4444_XQ' \
                'H.264_High_4:2:2' 'HEVC_Main_10' 'DNxHR_HQX'
            ;;
        --grid-size)
            _values 'grid size' '17' '33' '65'
            ;;
        --lut)
            _files -g '*.(cube|3dl|look)'
            ;;
        --grade)
            _files -g '*.json'
            ;;
        --output-dir)
            _directories
            ;;
        --lut|--grade|--output|-o|--output-dir)
            # These take arguments, don't complete
            ;;
        *)
            _logconvert_files
            ;;
    esac
}

_logconvert "$@"