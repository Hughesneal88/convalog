# LogConvert Fish Completion

function __fish_logconvert_using_command
    set -l cmd (commandline -opc)
    if test (count $cmd) -eq 1
        echo "convert batch probe lut-bake"
        return
    end

    set -l cmd $argv[2]

    switch $cmd
        case convert
            echo "--to-log --lut --grade --output --codec --container --bit-depth --preset --overwrite --preserve-metadata"
        case batch
            echo "--to-log --preset --output-dir --codec --container --bit-depth --jobs --continue-on-error"
        case probe
            echo "--json"
        case "lut-bake"
            echo "--lut --intensity --grid-size --output"
        case '*'
            return 1
    end
end

complete -c logconvert -n "logconvert" -f -a "convert batch probe lut-bake" -d "Subcommand to execute"

# Global options
complete -c logconvert -n "logconvert" -f -a "-h --help" -d "Show help"
complete -c logconvert -n "logconvert" -f -a "-v --version" -d "Show version"
complete -c logconvert -f -a "-v --verbose" -d "Verbose output"
complete -c logconvert -f -a "--json" -d "Output JSON"

# Convert command
complete -c logconvert -n "__fish_logconvert_using_command" -f -a "convert" -d "Convert a video file to a target log format"
complete -c logconvert -n "__fish_logconvert_using_command" -f -a "batch" -d "Batch convert multiple video files"
complete -c logconvert -n "__fish_logconvert_using_command" -f -a "probe" -d "Probe video file metadata"
complete -c logconvert -n "__fish_logconvert_using_command" -f -a "lut-bake" -d "Bake LUTs with grade parameters"

# Convert command options
complete -c logconvert -n "__fish_logconvert_using_command" -f -a "convert" -d "Convert a video file to a target log format"
complete -c logconvert -n "convert" -f -a "--to-log" -d "Target log format" -x -a "rec709 logc3 logc4 slog2 slog3 vlog vlogl canonlog clog2 clog3 redlog3g10 applelog linear"
complete -c logconvert -n "convert" -f -a "--lut" -d "LUT file to apply" -f -r -x
complete -c logconvert -n "convert" -f -a "--grade" -r -f -d "Grade parameters JSON file"
complete -c logconvert -n "convert" -f -a "--output -o" -d "Output file path" -f
complete -c logconvert -n "convert" -f -a "--codec" -x -a "prores422 prores422hq prores422lt prores4444 prores4444xq h264 hevc dnxhrhqx"
complete -c logconvert -n "convert" -f -a "--container" -x -a "mov mp4 mxf mkv"
complete -c logconvert -n "convert" -f -a "--bit-depth" -x -a "8 10 12 16"
complete -c logconvert -n "convert" -f -a "--preset" -x -a "ProRes_422_Proxy ProRes_422_LT ProRes_422 ProRes_422_HQ ProRes_4444 ProRes_4444_XQ H.264_High_4:2:2 HEVC_Main_10 DNxHR_HQX"
complete -c logconvert -f -a "--overwrite" -d "Overwrite output file if exists"
complete -c logconvert -f -a "--preserve-metadata" -d "Preserve metadata from input"

# Batch command options
complete -c logconvert -n "batch" -f -a "--to-log" -x -a "rec709 logc3 logc4 slog2 slog3 vlog vlogl canonlog clog2 clog3 redlog3g10 applelog linear"
complete -c logconvert -f -a "batch" -f -a "--preset" -x -a "ProRes_422_Proxy ProRes_422_LT ProRes_422 ProRes_422_HQ ProRes_4444 ProRes_4444_XQ H.264_High_4:2:2 HEVC_Main_10 DNxHR_HQX"
complete -c logconvert -f -a "batch" -f -a "--output-dir" -d "Output directory" -f
complete -c logconvert -f -a "batch" -f -a "--codec" -x -a "prores422 prores422hq prores422lt prores4444 prores4444xq h264 hevc dnxhrhqx"
complete -c logconvert -f -a "batch" -f -a "--container" -x -a "mov mp4 mxf mkv"
complete -c logconvert -f -a "batch" -f -a "--bit-depth" -x -a "8 10 12 16"
complete -c logconvert -f -a "batch" -f -a "--jobs" -x -d "Number of parallel jobs"
complete -c logconvert -f -a "batch" -f -a "--continue-on-error" -d "Continue on individual failures"

# Probe command
complete -c logconvert -n "probe" -f -a "--json" -d "Output as JSON"

# Lut-bake command
complete -c logconvert -n "lut-bake" -f -a "--lut" -x -a "cube 3dl look" -d "LUT file to bake"
complete -c logconvert -f -a "lut-bake" -f -a "--intensity" -x -d "Intensity for each LUT"
complete -c logconvert -f -a "lut-bake" -f -a "--grid-size" -x -a "17 33 65"
complete -c logconvert -f -a "lut-bake" -f -a "--output" -f -d "Output LUT file"

# File completions
complete -c logconvert -n "convert" -f -a "@" -x -F -d "Input video file" -r -g "*.(mov|mp4|mxf|mkv|avi|r3d|ari|braw)"
complete -c logconvert -n "batch" -f -a "@" -x -F -d "Input video files" -r -g "*.(mov|mp4|mxf|mkv|avi|r3d|ari|braw)"
complete -c logconvert -n "probe" -f -a "@" -x -F -d "Input video file" -r -g "*.(mov|mp4|mxf|mkv|avi|r3d|ari|braw)"
complete -c logconvert -n "lut-bake" -f -a "@" -x -f -d "Grade JSON file" -r -g "*.json"

# Global options
complete -c logconvert -f -a "--help -h" -d "Show help"
complete -c logconvert -f -a "--version -v" -d "Show version"
complete -c logconvert -f -a "--verbose -v" -d "Verbose output"
complete -c logconvert -f -a "--json" -d "Output JSON"

# File completions for positional arguments
complete -c logconvert -n "convert" -f -a "@" -x -F -d "Input video file" -r -g "*.(mov|mp4|mxf|mkv|avi|r3d|ari|braw)"
complete -c logconvert -n "batch" -f -a "@" -x -F -d "Input video files" -r -g "*.(mov|mp4|mxf|mkv|avi|r3d|ari|braw)"
complete -c logconvert -n "probe" -f -a "@" -x -F -d "Input video file" -r -g "*.(mov|mp4|mxf|mkv|avi|r3d|ari|braw)"
complete -c logconvert -n "lut-bake" -f -a "@" -x -F -d "Grade JSON file" -r -g "*.json"
complete -c logconvert -n "lut-bake" -f -a "--lut" -x -f -d "LUT file to bake" -r -g "*.(cube|3dl|look)"
complete -c logconvert -f -a "lut-bake" -f -a "--output" -f -d "Output LUT file"
complete -c logconvert -n "convert" -f -a "--output" -f -d "Output file path"
complete -c logconvert -n "batch" -f -a "--output-dir" -f -d "Output directory"