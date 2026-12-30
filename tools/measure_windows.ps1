# Run a release build of the native_performance example. Write one JSON document to stdout.
# Use the application executable from the same build to measure the file size separately.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Probe,
    [Parameter(Mandatory)][string]$Editor,
    [Parameter(Mandatory)][string[]]$Maps
)

$ErrorActionPreference = 'Stop'
if ($Maps.Count -lt 2) { throw 'Supply two or more maps.' }
$application = Get-Item -LiteralPath $Editor
$executable = (Get-Item -LiteralPath $Probe).FullName
$arguments = foreach ($map in $Maps) { '"' + (Get-Item -LiteralPath $map).FullName + '"' }
$events = [IO.Path]::GetTempFileName()
$errorsFile = [IO.Path]::GetTempFileName()
$samples = [Collections.Generic.List[object]]::new()
$counters = @()
$counterError = $null
$gpu = $null
try {
    # Load the Windows performance counters before the process starts.
    # The initial query can take longer than the first idle interval.
    try {
        $category = [Diagnostics.PerformanceCounterCategory]::new('GPU Process Memory')
        $null = $category.GetInstanceNames()
        $gpu = $category
    } catch {
        $counterError = $_.Exception.Message
    }
    $process = Start-Process -FilePath $executable -ArgumentList $arguments -PassThru -WindowStyle Hidden -RedirectStandardOutput $events -RedirectStandardError $errorsFile
    $started = $process.StartTime
    $timer = [Diagnostics.Stopwatch]::StartNew()
    $retry = 500
    while (-not $process.WaitForExit(125)) {
        if ($timer.Elapsed.TotalSeconds -gt 180) {
            if (!$process.HasExited) { $process.Kill() }
            throw 'The native measurement took more than 180 seconds.'
        }
        $process.Refresh()
        if ($process.HasExited) { break }
        $sample = [ordered]@{
            time_ms = [int]([DateTime]::Now - $started).TotalMilliseconds
            private_bytes = $process.PrivateMemorySize64
            working_set_bytes = $process.WorkingSet64
            cpu_ms = [int]$process.TotalProcessorTime.TotalMilliseconds
        }
        try {
            if ($gpu -and !$counters.Count -and $timer.ElapsedMilliseconds -gt $retry) {
                $retry += 1000
                $matchesPid = 'pid_' + $process.Id + '_*'
                $counters = @(foreach ($instance in $gpu.GetInstanceNames()) {
                    if ($instance -like $matchesPid) {
                        [PSCustomObject]@{
                            dedicated = [Diagnostics.PerformanceCounter]::new($gpu.CategoryName,'Dedicated Usage',$instance,$true)
                            shared = [Diagnostics.PerformanceCounter]::new($gpu.CategoryName,'Shared Usage',$instance,$true)
                        }
                    }
                })
            }
            if ($counters.Count) {
                $dedicated = 0L
                $shared = 0L
                foreach ($counter in $counters) {
                    $dedicated += $counter.dedicated.RawValue
                    $shared += $counter.shared.RawValue
                }
                $sample.dedicated_bytes = $dedicated
                $sample.shared_bytes = $shared
            }
        } catch {
            if (!$process.HasExited) { $counterError = $_.Exception.Message }
        }
        $samples.Add($sample)
    }
    $process.WaitForExit()
    if ($process.ExitCode -ne 0) {
        throw (Get-Content -LiteralPath $errorsFile -Raw -Encoding utf8)
    }
    if ($null -eq $counterError -and !$counters.Count) {
        $counterError = 'Windows did not report GPU memory for this process.'
    }
    $frames = @(Get-Content -LiteralPath $events -Encoding utf8 | ForEach-Object { ConvertFrom-Json -InputObject $_ })
    if ($frames[-1].event -ne 'idle' -or $frames[-1].open -ne (1 + 4 * $Maps.Count)) {
        throw 'The last map did not reach the idle state.'
    }
    [PSCustomObject]@{
        executable_bytes = $application.Length
        windows = [Environment]::OSVersion.VersionString
        gpu_counter_error = $counterError
        frames = $frames
        samples = $samples
    } | ConvertTo-Json -Depth 8
} finally {
    foreach ($counter in $counters) {
        $counter.dedicated.Dispose()
        $counter.shared.Dispose()
    }
    Remove-Item -LiteralPath $events,$errorsFile -ErrorAction SilentlyContinue
}
