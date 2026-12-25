param(
    [int]$Runs = 15,
    [int]$Warmups = 3
)
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path
$suite = $PSScriptRoot
$build = Join-Path $suite 'build'
New-Item -ItemType Directory -Force -Path $build | Out-Null
$daku = Join-Path $root 'target\release\daku.exe'
if (-not (Test-Path $daku)) { throw "Daku CLI not found: $daku. Build it with cargo build --release --workspace first." }
if ($Runs -lt 3) { throw 'Runs must be at least 3.' }
if ($Warmups -lt 1) { throw 'Warmups must be at least 1.' }

$source = Join-Path $suite 'daku\gpu.daku'
$exe = Join-Path $build 'daku-gpu-compute.exe'
$buildClock = [System.Diagnostics.Stopwatch]::StartNew()
& $daku build --output $exe $source
if ($LASTEXITCODE -ne 0) { throw 'Failed to build the GPU benchmark program.' }
$buildClock.Stop()
$infoExe = Join-Path $build 'daku-gpu-info.exe'
& $daku build --output $infoExe (Join-Path $suite 'daku\gpu-info.daku') | Out-Null
if ($LASTEXITCODE -ne 0) { throw 'Failed to build the GPU availability probe.' }

$modeDirs = @{
    GPU = Join-Path $build 'gpu-mode-on'
    CPU = Join-Path $build 'gpu-mode-off'
}
New-Item -ItemType Directory -Force -Path $modeDirs.GPU,$modeDirs.CPU | Out-Null
Set-Content -LiteralPath (Join-Path $modeDirs.GPU 'daku.config') -Value 'gpu = "true"' -Encoding ascii
Set-Content -LiteralPath (Join-Path $modeDirs.CPU 'daku.config') -Value 'gpu = "false"' -Encoding ascii
Push-Location $modeDirs.GPU
try { $gpuStatus = (& $infoExe).Trim() } finally { Pop-Location }
if ($LASTEXITCODE -ne 0 -or $gpuStatus -notmatch '^GPU Active: .+ \(.+\) \[mode: ForceOn\]$') {
    throw "GPU mode was requested but a GPU adapter was not confirmed: $gpuStatus"
}
$gpuName = ($gpuStatus -replace '^GPU Active: (.+) \(.+\) \[mode: ForceOn\]$','$1')
$gpuBackend = ($gpuStatus -replace '^GPU Active: .+ \((.+)\) \[mode: ForceOn\]$','$1')

function Invoke-Measure([string]$Mode) {
    $p = [System.Diagnostics.Process]::new()
    $p.StartInfo = [System.Diagnostics.ProcessStartInfo]::new()
    $p.StartInfo.FileName = $exe
    $p.StartInfo.WorkingDirectory = $modeDirs[$Mode]
    $p.StartInfo.UseShellExecute = $false
    $p.StartInfo.RedirectStandardOutput = $true
    $p.StartInfo.RedirectStandardError = $true
    $clock = [System.Diagnostics.Stopwatch]::StartNew()
    if (-not $p.Start()) { throw "Could not start Daku in $Mode mode." }
    $stdoutTask = $p.StandardOutput.ReadToEndAsync()
    $stderrTask = $p.StandardError.ReadToEndAsync()
    $p.WaitForExit()
    $clock.Stop()
    $stdout = $stdoutTask.GetAwaiter().GetResult().Trim()
    $stderr = $stderrTask.GetAwaiter().GetResult().Trim()
    $code = $p.ExitCode
    $p.Dispose()
    if ($code -ne 0) { throw "$Mode run failed ($code): $stderr`n$stdout" }
    if ($stdout -notmatch '^-?\d+$') { throw "Unexpected checksum output for $Mode mode: '$stdout'`n$stderr" }
    return [pscustomobject]@{ Mode=$Mode; Milliseconds=$clock.Elapsed.TotalMilliseconds; Checksum=$stdout }
}

Write-Host "Warming GPU and CPU modes ($Warmups launches each)..."
foreach ($mode in @('GPU','CPU')) { for ($i=0; $i -lt $Warmups; $i++) { [void](Invoke-Measure $mode) } }

$samples = @{ GPU=[System.Collections.Generic.List[double]]::new(); CPU=[System.Collections.Generic.List[double]]::new() }
$checksums = @{}
for ($i=0; $i -lt $Runs; $i++) {
    foreach ($mode in @('GPU','CPU') | Get-Random -Count 2) {
        $result = Invoke-Measure $mode
        if ($checksums.ContainsKey($mode) -and $checksums[$mode] -ne $result.Checksum) {
            throw "$mode checksum changed: $($checksums[$mode]) -> $($result.Checksum)"
        }
        $checksums[$mode] = $result.Checksum
        $samples[$mode].Add($result.Milliseconds)
    }
    Write-Host "  Completed pair $($i + 1)/$Runs"
}
if ($checksums.GPU -ne $checksums.CPU) { throw "GPU and CPU checksums differ: GPU=$($checksums.GPU), CPU=$($checksums.CPU)" }

$rows = [System.Collections.Generic.List[object]]::new()
foreach ($mode in @('GPU','CPU')) {
    $values = @($samples[$mode] | Sort-Object)
    $mean = ($values | Measure-Object -Average).Average
    $sumSquares = 0.0
    foreach ($v in $values) { $sumSquares += [math]::Pow(($v - $mean),2) }
    $rows.Add([pscustomobject]@{
        Mode=$mode
        Runs=$Runs
        MedianMs=[math]::Round($values[[int][math]::Floor($values.Count/2)],3)
        MeanMs=[math]::Round($mean,3)
        StdDevMs=[math]::Round([math]::Sqrt($sumSquares/[math]::Max(1,($values.Count-1))),3)
        MinMs=[math]::Round(($values | Measure-Object -Minimum).Minimum,3)
        MaxMs=[math]::Round(($values | Measure-Object -Maximum).Maximum,3)
        Checksum=$checksums[$mode]
        SamplesMs=@($samples[$mode] | ForEach-Object { [math]::Round($_,3) })
    })
}
$gpuMedian = ($rows | Where-Object Mode -eq 'GPU').MedianMs
$cpuMedian = ($rows | Where-Object Mode -eq 'CPU').MedianMs
$gpuSpeedup = [math]::Round($cpuMedian / $gpuMedian,2)

$hostCpu = Get-CimInstance Win32_Processor | Select-Object -First 1
$os = Get-CimInstance Win32_OperatingSystem
$hostComputer = Get-CimInstance Win32_ComputerSystem
$report = [ordered]@{
    schema='daku-gpu-benchmark-v1'
    generatedAt=(Get-Date).ToString('o')
    host=[ordered]@{CPU=$hostCpu.Name;PhysicalCores=$hostCpu.NumberOfCores;LogicalProcessors=$hostCpu.NumberOfLogicalProcessors;RAM_GiB=[math]::Round($hostComputer.TotalPhysicalMemory/1GB,1);OS=$os.Caption;OSBuild=$os.BuildNumber;GPU=$gpuName;GPUBackend=$gpuBackend}
    workload=[ordered]@{name='Daku fixed compute kernel';elements=2000000;iterationsPerElement=64;description='For each element, initialize x=i*0.001, perform x=sin(x)*cos(x)+0.5 64 times, then sum all output values and return the integer checksum.'}
    method=[ordered]@{metric='wall-clock whole-process time, including executable startup and (for GPU mode) adapter initialization, shader/pipeline creation, dispatch, synchronization, and readback';warmupProcesses=$Warmups;measuredProcessesPerMode=$Runs;modeConfig='Separate working directories set daku.config to gpu=true or gpu=false';buildMs=[math]::Round($buildClock.Elapsed.TotalMilliseconds,3);medianGpuSpeedupVsCpu=$gpuSpeedup;correctness='GPU and CPU checksums must match and remain stable across all measured launches.'}
    results=$rows
}
$gpuDataPath = Join-Path $build 'gpu-data.json'
$report | ConvertTo-Json -Depth 8 | Set-Content -LiteralPath $gpuDataPath -Encoding utf8
$renderer = Join-Path $suite 'render_report.py'
$python = (Get-Command python).Source
& $python $renderer
if ($LASTEXITCODE -ne 0) { throw 'Failed to render the unified benchmark report.' }
