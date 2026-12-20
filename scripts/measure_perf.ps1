# Reproducible Windows memory, thread, handle, and idle CPU measurement script for ezeyes.
# Outputs JSON or a human-readable table. Uses LF line endings (eval q0005).

param(
    [string]$Binary = "target\release\ezeyes.exe",
    [int]$SettleSeconds = 5,
    [int]$SampleSeconds = 30,
    [int]$SampleIntervalMs = 1000,
    [switch]$IncludeWindowLifecycle,
    [switch]$Json
)

$ErrorActionPreference = "Stop"

function Resolve-Binary([string]$Path) {
    $resolved = Resolve-Path -LiteralPath $Path -ErrorAction Stop
    return $resolved.Path
}

function Sample-Process(
    [System.Diagnostics.Process]$Proc,
    [int]$DurationSeconds,
    [int]$IntervalMs
) {
    $Proc.Refresh()
    $startCpu = $Proc.TotalProcessorTime.TotalSeconds
    $startWall = [System.Diagnostics.Stopwatch]::StartNew()

    $wsSamples = @()
    $privSamples = @()
    $threadsSamples = @()
    $handlesSamples = @()
    $peakWs = 0L

    $endMs = $DurationSeconds * 1000
    while ($true) {
        $Proc.Refresh()
        if ($Proc.HasExited) {
            throw "Process exited unexpectedly with code $($Proc.ExitCode)"
        }
        $wsSamples += $Proc.WorkingSet64
        $privSamples += $Proc.PrivateMemorySize64
        $threadsSamples += $Proc.Threads.Count
        $handlesSamples += $Proc.HandleCount
        if ($Proc.PeakWorkingSet64 -gt $peakWs) {
            $peakWs = $Proc.PeakWorkingSet64
        }
        if ($startWall.ElapsedMilliseconds -ge $endMs) {
            break
        }
        Start-Sleep -Milliseconds $IntervalMs
    }

    $startWall.Stop()
    $Proc.Refresh()
    $cpuDeltaSec = $Proc.TotalProcessorTime.TotalSeconds - $startCpu
    $wallSec = [math]::Max($startWall.Elapsed.TotalSeconds, 0.001)
    $singleCorePct = ($cpuDeltaSec / $wallSec) * 100.0
    $totalCorePct = $singleCorePct / [Environment]::ProcessorCount

    $avgWs = ($wsSamples | Measure-Object -Average).Average
    $maxWs = ($wsSamples | Measure-Object -Maximum).Maximum
    $minWs = ($wsSamples | Measure-Object -Minimum).Minimum
    $avgPriv = ($privSamples | Measure-Object -Average).Average
    $maxPriv = ($privSamples | Measure-Object -Maximum).Maximum
    $minPriv = ($privSamples | Measure-Object -Minimum).Minimum
    $avgThreads = ($threadsSamples | Measure-Object -Average).Average
    $maxThreads = ($threadsSamples | Measure-Object -Maximum).Maximum
    $avgHandles = ($handlesSamples | Measure-Object -Average).Average
    $maxHandles = ($handlesSamples | Measure-Object -Maximum).Maximum

    return [ordered]@{
        samples            = $wsSamples.Count
        duration_sec       = [math]::Round($wallSec, 2)
        ws_avg_bytes       = [int64][math]::Round($avgWs)
        ws_min_bytes       = [int64]$minWs
        ws_max_bytes       = [int64]$maxWs
        ws_peak_bytes      = [int64]$peakWs
        private_avg_bytes  = [int64][math]::Round($avgPriv)
        private_min_bytes  = [int64]$minPriv
        private_max_bytes  = [int64]$maxPriv
        threads_avg        = [math]::Round($avgThreads, 1)
        threads_max        = [int]$maxThreads
        handles_avg        = [math]::Round($avgHandles, 1)
        handles_max        = [int]$maxHandles
        cpu_delta_sec      = [math]::Round($cpuDeltaSec, 4)
        cpu_single_core_pct = [math]::Round($singleCorePct, 3)
        cpu_total_pct      = [math]::Round($totalCorePct, 4)
    }
}

function Format-MB([int64]$Bytes) {
    return ("{0:N2} MiB" -f ($Bytes / 1MB))
}

function Stop-Ezeyes([System.Diagnostics.Process]$Proc, [string]$ExePath) {
    $started = $null -ne $Proc
    if ($started -and -not $Proc.HasExited) {
        try {
            $Proc.Kill()
            $null = $Proc.WaitForExit(3000)
        } catch {
            # Ignore if already exited.
        }
    }
    if ($started -and $ExePath) {
        try {
            $null = & $ExePath --reset 2>&1
        } catch {
            Write-Warning "Failed to run '$ExePath --reset': $_"
        }
    }
}

function Measure-Scenario(
    [string]$ExePath,
    [string[]]$ArgList,
    [int]$Settle,
    [int]$Duration,
    [int]$IntervalMs,
    [switch]$CloseWindowAfter
) {
    $proc = $null
    try {
        if ($ArgList.Count -gt 0) {
            $proc = Start-Process -FilePath $ExePath -ArgumentList $ArgList -PassThru
        } else {
            $proc = Start-Process -FilePath $ExePath -PassThru
        }
        Start-Sleep -Seconds $Settle
        $first = Sample-Process -Proc $proc -DurationSeconds $Duration -IntervalMs $IntervalMs

        $result = [ordered]@{
            phase1 = $first
        }

        if ($CloseWindowAfter) {
            $proc.Refresh()
            $closed = $proc.CloseMainWindow()
            Start-Sleep -Seconds $Settle
            $after = Sample-Process -Proc $proc -DurationSeconds $Duration -IntervalMs $IntervalMs
            $result["close_main_window_sent"] = $closed
            $result["post_close"] = $after
        }
        return $result
    } finally {
        Stop-Ezeyes -Proc $proc -ExePath $ExePath
    }
}

# Ensure no stray ezeyes process interferes with single-instance lock or measurements.
$existing = Get-Process -Name "ezeyes" -ErrorAction SilentlyContinue
if ($existing) {
    $details = ($existing | ForEach-Object { "PID $($_.Id)" }) -join ", "
    Write-Error "Refusing to run measurement: another ezeyes process is already running ($details). Stop it first."
    exit 1
}

$exePath = Resolve-Binary $Binary
$binBytes = (Get-Item -LiteralPath $exePath).Length

$idleRun = Measure-Scenario -ExePath $exePath -ArgList @("--minimized") -Settle $SettleSeconds -Duration $SampleSeconds -IntervalMs $SampleIntervalMs

$report = [ordered]@{
    timestamp_utc = (Get-Date).ToUniversalTime().ToString("o")
    binary_path   = $exePath
    binary_bytes  = [int64]$binBytes
    os            = [System.Environment]::OSVersion.VersionString
    logical_cpus  = [Environment]::ProcessorCount
    idle_minimized = $idleRun.phase1
}

if ($IncludeWindowLifecycle) {
    $winRun = Measure-Scenario -ExePath $exePath -ArgList @() -Settle $SettleSeconds -Duration ([math]::Max(5, [math]::Min($SampleSeconds, 10))) -IntervalMs $SampleIntervalMs -CloseWindowAfter
    $report["window_open"] = $winRun.phase1
    $report["post_close_close_sent"] = $winRun.close_main_window_sent
    $report["post_close_idle"] = $winRun.post_close
}

if ($Json) {
    $report | ConvertTo-Json -Depth 5
} else {
    Write-Output "ezeyes perf report ($($report.timestamp_utc))"
    Write-Output "Binary: $($report.binary_path) ($(Format-MB $report.binary_bytes))"
    Write-Output "OS: $($report.os) | Logical CPUs: $($report.logical_cpus)"
    Write-Output ""
    Write-Output ("{0,-18} {1,10} {2,10} {3,10} {4,8} {5,8} {6,10}" -f "Phase", "WS avg", "Priv avg", "WS peak", "Threads", "Handles", "CPU (1c%)")
    Write-Output ("-" * 80)
    $phases = @(,@("idle (--minimized)", $report.idle_minimized))
    if ($IncludeWindowLifecycle) {
        $phases += ,@("window open", $report.window_open)
        $phases += ,@("post-close idle", $report.post_close_idle)
    }
    foreach ($entry in $phases) {
        $name = $entry[0]
        $m = $entry[1]
        Write-Output ("{0,-18} {1,10} {2,10} {3,10} {4,8} {5,8} {6,9:N3}%" -f `
            $name,
            (Format-MB $m.ws_avg_bytes),
            (Format-MB $m.private_avg_bytes),
            (Format-MB $m.ws_peak_bytes),
            $m.threads_max,
            $m.handles_max,
            $m.cpu_single_core_pct)
    }
}
