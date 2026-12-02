# LogConvert PowerShell Completion

Register-ArgumentCompleter -CommandName logconvert -ScriptBlock {
    param($commandName, $wordToComplete, $cursorPosition)

    $subcommands = @(
        @{ Name = 'convert'; Description = 'Convert a video file to a target log format' }
        @{ Name = 'batch'; Description = 'Batch convert multiple video files' }
        @{ Name = 'probe'; Description = 'Probe video file metadata' }
        @{ Name = 'lut-bake'; Description = 'Bake LUTs with grade parameters' }
    )

    $globalOpts = @(
        @{ Name = '--help'; Description = 'Show help' }
        @{ Name = '-h'; Description = 'Show help (short)' }
        @{ Name = '--version'; Description = 'Show version' }
        @{ Name = '-v'; Description = 'Show version (short)' }
        @{ Name = '--verbose'; Description = 'Verbose output' }
        @{ Name = '--json'; Description = 'Output JSON' }
    )

    $convertOpts = @(
        @{ Name = '--to-log'; Description = 'Target log format' }
        @{ Name = '--lut'; Description = 'LUT file to apply' }
        @{ Name = '--grade'; Description = 'Grade parameters JSON file' }
        @{ Name = '--output'; Alias = 'o'; Description = 'Output file path' }
        @{ Name = '--codec'; Description = 'Output codec' }
        @{ Name = '--container'; Description = 'Output container format' }
        @{ Name = '--bit-depth'; Description = 'Bit depth' }
        @{ Name = '--preset'; Description = 'Export preset name' }
        @{ Name = '--overwrite'; Description = 'Overwrite output file if exists' }
        @{ Name = '--preserve-metadata'; Description = 'Preserve metadata from input' }
    )

    $batchOpts = @(
        @{ Name = '--to-log'; Description = 'Target log format' }
        @{ Name = '--preset'; Description = 'Export preset name' }
        @{ Name = '--output-dir'; Description = 'Output directory' }
        @{ Name = '--codec'; Description = 'Output codec' }
        @{ Name = '--container'; Description = 'Output container format' }
        @{ Name = '--bit-depth'; Description = 'Bit depth' }
        @{ Name = '--jobs'; Description = 'Number of parallel jobs' }
        @{ Name = '--continue-on-error'; Description = 'Continue on individual failures' }
    )

    $probeOpts = @(
        @{ Name = '--json'; Description = 'Output as JSON' }
    )

    $lutBakeOpts = @(
        @{ Name = '--lut'; Description = 'LUT file to bake' }
        @{ Name = '--intensity'; Description = 'Intensity for each LUT' }
        @{ Name = '--grid-size'; Description = 'LUT grid size' }
        @{ Name = '--output'; Alias = 'o'; Description = 'Output LUT file' }
    )

    $logFormats = @('rec709', 'logc3', 'logc4', 'slog2', 'slog3', 'vlog', 'vlogl', 'canonlog', 'clog2', 'clog3', 'redlog3g10', 'applelog', 'linear')
    $codecs = @('prores422', 'prores422hq', 'prores422lt', 'prores4444', 'prores4444xq', 'h264', 'hevc', 'dnxhrhqx')
    $containers = @('mov', 'mp4', 'mxf', 'mkv')
    $bitDepths = @('8', '10', '12', '16')
    $presets = @('ProRes_422_Proxy', 'ProRes_422_LT', 'ProRes_422', 'ProRes_422_HQ', 'ProRes_4444', 'ProRes_4444_XQ', 'H.264_High_4:2:2', 'HEVC_Main_10', 'DNxHR_HQX')
    $gridSizes = @('17', '33', '65')
    $videoExts = '*.mov', '*.mp4', '*.mxf', '*.mkv', '*.avi', '*.r3d', '*.ari', '*.braw'
    $lutExts = '*.cube', '*.3dl', '*.look'

    $lastWord = $wordToComplete
    $prevWord = if ($wordToComplete -eq $command) { '' } else { $words[-2] }

    # Handle subcommand completion
    if ($command -eq 'logconvert' -and $wordToComplete -notmatch '^-') {
        $subcommands | Where-Object { $_.Name -like "$wordToComplete*" } | ForEach-Object {
            [System.Management.Automation.CompletionResult]::new($_.Name, $_.Name, 'ParameterValue', $_.Description)
        }
        return
    }

    # Global options
    $globalOpts | Where-Object { $_.Name -like "$wordToComplete*" } | ForEach-Object {
        [System.Management.Automation.CompletionResult]::new($_.Name, $_.Name, 'ParameterValue', $_.Description)
    }

    # Subcommand-specific completions
    switch ($command) {
        'convert' {
            # Global options
            $globalOpts | Where-Object { $_.Name -like "$wordToComplete*" } | ForEach-Object {
                [System.Management.Automation.CompletionResult]::new($_.Name, $_.Name, 'ParameterValue', $_.Description)
            }

            # Convert-specific options
            switch ($prevWord) {
                '--to-log' { $logFormats | Where-Object { $_ -like "$wordToComplete*" } | ForEach-Object { [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterValue', $_) } }
                '--codec' { $codecs | Where-Object { $_ -like "$wordToComplete*" } | ForEach-Object { [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterValue', $_) } }
                '--container' { $containers | Where-Object { $_ -like "$wordToComplete*" } | ForEach-Object { [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterValue', $_) } }
                '--bit-depth' { $bitDepths | Where-Object { $_ -like "$wordToComplete*" } | ForEach-Object { [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterValue', $_) } }
                '--preset' { $presets | Where-Object { $_ -like "$wordToComplete*" } | ForEach-Object { [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterValue', $_) } }
                '--grid-size' { $gridSizes | Where-Object { $_ -like "$wordToComplete*" } | ForEach-Object { [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterValue', $_) } }
                '--lut' { Get-ChildItem -Filter '*.cube', '*.3dl', '*.look' | ForEach-Object { [System.Management.Automation.CompletionResult]::new($_.FullName, $_.Name, 'ParameterValue', $_.FullName) } }
                '--grade' { Get-ChildItem -Filter '*.json' | ForEach-Object { [System.Management.Automation.CompletionResult]::new($_.FullName, $_.Name, 'ParameterValue', $_.FullName) } }
                '--output' { [System.Management.Automation.CompletionResult]::new('', '', 'ParameterValue', 'Output file path') }
                '--output-dir' { Get-ChildItem -Directory | ForEach-Object { [System.Management.Automation.CompletionResult]::new($_.FullName, $_.Name, 'ParameterValue', $_.FullName) } }
                default {
                    if ($wordToComplete -notmatch '^-') {
                        Get-ChildItem -Filter '*.mov','*.mp4','*.mxf','*.mkv','*.avi','*.r3d','*.ari','*.braw' | ForEach-Object {
                            [System.Management.Automation.CompletionResult]::new($_.FullName, $_.Name, 'ParameterValue', $_.FullName)
                        }
                    }
                }
            }
        }
        'batch' {
            $globalOpts | Where-Object { $_.Name -like "$wordToComplete*" } | ForEach-Object {
                [System.Management.Automation.CompletionResult]::new($_.Name, $_.Name, 'ParameterValue', $_.Description)
            }

            $batchOpts | Where-Object { $_.Name -like "$wordToComplete*" } | ForEach-Object {
                [System.Management.Automation.CompletionResult]::new($_.Name, $_.Name, 'ParameterValue', $_.Description)
            }

            switch ($prevWord) {
                '--to-log' { $logFormats | Where-Object { $_ -like "$wordToComplete*" } | ForEach-Object { [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterValue', $_) } }
                '--codec' { $codecs | Where-Object { $_ -like "$wordToComplete*" } | ForEach-Object { [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterValue', $_) } }
                '--container' { $containers | Where-Object { $_ -like "$wordToComplete*" } | ForEach-Object { [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterValue', $_) } }
                '--bit-depth' { $bitDepths | Where-Object { $_ -like "$wordToComplete*" } | ForEach-Object { [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterValue', $_) } }
                '--preset' { $presets | Where-Object { $_ -like "$wordToComplete*" } | ForEach-Object { [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterValue', $_) } }
                '--output-dir' { Get-ChildItem -Directory | ForEach-Object { [System.Management.Automation.CompletionResult]::new($_.FullName, $_.Name, 'ParameterValue', $_.FullName) } }
                '--jobs' { }
                '--continue-on-error' { }
                default {
                    if ($wordToComplete -notmatch '^-') {
                        Get-ChildItem -Filter '*.mov','*.mp4','*.mxf','*.mkv','*.avi','*.r3d','*.ari','*.braw' | ForEach-Object {
                            [System.Management.Automation.CompletionResult]::new($_.FullName, $_.Name, 'ParameterValue', $_.FullName)
                        }
                    }
                }
            }
        }
        'probe' {
            $globalOpts | Where-Object { $_.Name -like "$wordToComplete*" } | ForEach-Object {
                [System.Management.Automation.CompletionResult]::new($_.Name, $_.Name, 'ParameterValue', $_.Description)
            }

            $probeOpts | Where-Object { $_.Name -like "$wordToComplete*" } | ForEach-Object {
                [System.Management.Automation.CompletionResult]::new($_.Name, $_.Name, 'ParameterValue', $_.Description)
            }

            if ($wordToComplete -notmatch '^-') {
                Get-ChildItem -Filter '*.mov','*.mp4','*.mxf','*.mkv','*.avi','*.r3d','*.ari','*.braw' | ForEach-Object {
                    [System.Management.Automation.CompletionResult]::new($_.FullName, $_.Name, 'ParameterValue', $_.FullName)
                }
            }
        }
        'lut-bake' {
            $globalOpts | Where-Object { $_.Name -like "$wordToComplete*" } | ForEach-Object {
                [System.Management.Automation.CompletionResult]::new($_.Name, $_.Name, 'ParameterValue', $_.Description)
            }

            $lutBakeOpts | Where-Object { $_.Name -like "$wordToComplete*" } | ForEach-Object {
                [System.Management.Automation.CompletionResult]::new($_.Name, $_.Name, 'ParameterValue', $_.Description)
            }

            switch ($prevWord) {
                '--lut' { Get-ChildItem -Filter '*.cube','*.3dl','*.look' | ForEach-Object { [System.Management.Automation.CompletionResult]::new($_.FullName, $_.Name, 'ParameterValue', $_.FullName) } }
                '--grade' { Get-ChildItem -Filter '*.json' | ForEach-Object { [System.Management.Automation.CompletionResult]::new($_.FullName, $_.Name, 'ParameterValue', $_.FullName) } }
                '--output' { [System.Management.Automation.CompletionResult]::new('', '', 'ParameterValue', 'Output file path') }
                '--grid-size' { $gridSizes | Where-Object { $_ -like "$wordToComplete*" } | ForEach-Object { [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterValue', $_) } }
                default {
                    if ($wordToComplete -notmatch '^-') {
                        Get-ChildItem -Filter '*.json' | ForEach-Object { [System.Management.Automation.CompletionResult]::new($_.FullName, $_.Name, 'ParameterValue', $_.FullName) }
                    }
                }
            }
        }
        'probe' {
            $globalOpts | Where-Object { $_.Name -like "$wordToComplete*" } | ForEach-Object {
                [System.Management.Automation.CompletionResult]::new($_.Name, $_.Name, 'ParameterValue', $_.Description)
            }

            $probeOpts | Where-Object { $_.Name -like "$wordToComplete*" } | ForEach-Object {
                [System.Management.Automation.CompletionResult]::new($_.Name, $_.Name, 'ParameterValue', $_.Description)
            }

            if ($wordToComplete -notmatch '^-') {
                Get-ChildItem -Filter '*.mov','*.mp4','*.mxf','*.mkv','*.avi','*.r3d','*.ari','*.braw' | ForEach-Object {
                    [System.Management.Automation.CompletionResult]::new($_.FullName, $_.Name, 'ParameterValue', $_.FullName)
                }
            }
        }
        'lut-bake' {
            $globalOpts | Where-Object { $_.Name -like "$wordToComplete*" } | ForEach-Object {
                [System.Management.Automation.CompletionResult]::new($_.Name, $_.Name, 'ParameterValue', $_.Description)
            }

            $lutBakeOpts | Where-Object { $_.Name -like "$wordToComplete*" } | ForEach-Object {
                [System.Management.Automation.CompletionResult]::new($_.Name, $_.Name, 'ParameterValue', $_.Description)
            }

            switch ($prevWord) {
                '--lut' { Get-ChildItem -Filter '*.cube','*.3dl','*.look' | ForEach-Object { [System.Management.Automation.CompletionResult]::new($_.FullName, $_.Name, 'ParameterValue', $_.FullName) } }
                '--grade' { Get-ChildItem -Filter '*.json' | ForEach-Object { [System.Management.Automation.CompletionResult]::new($_.FullName, $_.Name, 'ParameterValue', $_.FullName) } }
                '--output' { [System.Management.Automation.CompletionResult]::new('', '', 'ParameterValue', 'Output file path') }
                '--grid-size' { $gridSizes | Where-Object { $_ -like "$wordToComplete*" } | ForEach-Object { [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterValue', $_) } }
                default {
                    if ($wordToComplete -notmatch '^-') {
                        Get-ChildItem -Filter '*.json' | ForEach-Object { [System.Management.Automation.CompletionResult]::new($_.FullName, $_.Name, 'ParameterValue', $_.FullName) }
                    }
                }
            }
        }
    }
}