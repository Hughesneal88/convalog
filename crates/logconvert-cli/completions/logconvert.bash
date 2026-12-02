# LogConvert Bash Completion

_logconvert() {
    local cur prev opts
    COMPREPLY=()
    cur="${COMP_WORDS[COMP_CWORD]}"
    prev="${COMP_WORDS[COMP_CWORD-1]}"

    # Global options
    local global_opts="--help --version --verbose --json"

    # Subcommands
    local subcommands="convert batch probe lut-bake"

    # Convert options
    local convert_opts="--to-log --lut --grade --output --codec --container --bit-depth --preset --overwrite --preserve-metadata"

    # Batch options
    local batch_opts="--to-log --preset --output-dir --codec --container --bit-depth --jobs --continue-on-error"

    # Probe options
    local probe_opts="--json"

    # Lut-bake options
    local lut_bake_opts="--lut --intensity --grid-size --output"

    case "${prev}" in
        logconvert)
            COMPREPLY=( $(compgen -W "${subcommands} ${global_opts}" -- ${cur}) )
            return 0
            ;;
        convert)
            COMPREPLY=( $(compgen -W "${convert_opts} ${global_opts}" -- ${cur}) )
            return 0
            ;;
        batch)
            COMPREPLY=( $(compgen -W "${batch_opts} ${global_opts}" -- ${cur}) )
            return 0
            ;;
        probe)
            COMPREPLY=( $(compgen -W "${probe_opts} ${global_opts}" -- ${cur}) )
            return 0
            ;;
        lut-bake)
            COMPREPLY=( $(compgen -W "${lut_bake_opts} ${global_opts}" -- ${cur}) )
            return 0
            ;;
        --to-log)
            COMPREPLY=( $(compgen -W "rec709 logc3 logc4 slog2 slog3 vlog vlogl canonlog clog2 clog3 redlog3g10 applelog linear" -- ${cur}) )
            return 0
            ;;
        --codec)
            COMPREPLY=( $(compgen -W "prores422 prores422hq prores422lt prores4444 prores4444xq h264 hevc dnxhrhqx" -- ${cur}) )
            return 0
            ;;
        --container)
            COMPREPLY=( $(compgen -W "mov mp4 mxf mkv" -- ${cur}) )
            return 0
            ;;
        --bit-depth)
            COMPREPLY=( $(compgen -W "8 10 12 16" -- ${cur}) )
            return 0
            ;;
        --preset)
            COMPREPLY=( $(compgen -W "ProRes_422_Proxy ProRes_422_LT ProRes_422 ProRes_422_HQ ProRes_4444 ProRes_4444_XQ H.264_High_4:2:2 HEVC_Main_10 DNxHR_HQX" -- ${cur}) )
            return 0
            ;;
        --grid-size)
            COMPREPLY=( $(compgen -W "17 33 65" -- ${cur}) )
            return 0
            ;;
        --lut)
            _filedir '@(cube|3dl|look)'
            return 0
            ;;
        --grade)
            _filedir 'json'
            return 0
            ;;
        --output|-o)
            _filedir
            return 0
            ;;
        --output-dir)
            _filedir -d
            return 0
            ;;
        --lut|--grade|--output|-o|--output-dir)
            # These take arguments, don't complete
            return 0
            ;;
        *)
            # File completion for positional arguments
            case "${COMP_WORDS[1]}" in
                convert|probe)
                    _filedir '@(mov|mp4|mxf|mkv|avi|mxf|r3d|ari|braw)'
                    ;;
                batch)
                    _filedir '@(mov|mp4|mxf|mkv|avi|mxf|r3d|ari|braw)'
                    ;;
                lut-bake)
                    _filedir 'json'
                    ;;
            esac
            return 0
            ;;
    esac
}

complete -F _logconvert logconvert