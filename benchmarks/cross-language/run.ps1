param(
    [int]$Runs = 15,
    [int]$Warmups = 2,
    [int]$MemoryRuns = 5
)
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path
$suite = $PSScriptRoot
$build = Join-Path $suite 'build'
New-Item -ItemType Directory -Force -Path $build | Out-Null

$daku = Join-Path $root 'target\release\daku.exe'
if (-not (Test-Path $daku)) { throw "Daku CLI not found: $daku. Build it with cargo build --release --workspace first." }
$java = (Get-Command java).Source
$javac = (Get-Command javac).Source
$node = (Get-Command node).Source
$bun = (Get-Command bun).Source
$rustc = (Get-Command rustc).Source
$python = (Get-Command python).Source
$oha = Join-Path $suite 'tools\bin\oha.exe'
if (-not (Test-Path $oha)) { throw "oha not found at $oha. Install locally with: cargo install oha --root .\benchmarks\cross-language\tools --locked" }
$vcvars = 'C:\Program Files (x86)\Microsoft Visual Studio\18\BuildTools\VC\Auxiliary\Build\vcvars64.bat'
if (-not (Test-Path $vcvars)) { throw "MSVC vcvars64.bat not found: $vcvars" }

function Invoke-ProcessMeasure([string]$FileName, [string[]]$Arguments, [string]$WorkingDirectory, [switch]$SampleMemory) {
    $p = [System.Diagnostics.Process]::new()
    $p.StartInfo = [System.Diagnostics.ProcessStartInfo]::new()
    $p.StartInfo.FileName = $FileName
    $p.StartInfo.WorkingDirectory = $WorkingDirectory
    $p.StartInfo.UseShellExecute = $false
    $p.StartInfo.RedirectStandardOutput = $true
    $p.StartInfo.RedirectStandardError = $true
    foreach ($arg in $Arguments) { [void]$p.StartInfo.ArgumentList.Add($arg) }
    $clock = [System.Diagnostics.Stopwatch]::StartNew()
    if (-not $p.Start()) { throw "Could not start $FileName" }
    $peak = 0L
    if ($SampleMemory) { try { $p.Refresh(); $peak = [math]::Max($peak,$p.PeakWorkingSet64) } catch {} }
    $stdoutTask = $p.StandardOutput.ReadToEndAsync()
    $stderrTask = $p.StandardError.ReadToEndAsync()
    if ($SampleMemory) {
        while (-not $p.HasExited) {
            try { $p.Refresh(); $peak = [math]::Max($peak,$p.PeakWorkingSet64) } catch {}
            Start-Sleep -Milliseconds 1
        }
    }
    $p.WaitForExit()
    if ($SampleMemory) { try { $p.Refresh(); $peak = [math]::Max($peak,$p.PeakWorkingSet64) } catch {} }
    $clock.Stop()
    $outText = $stdoutTask.GetAwaiter().GetResult()
    $errText = $stderrTask.GetAwaiter().GetResult()
    $result = [pscustomobject]@{
        Milliseconds = $clock.Elapsed.TotalMilliseconds
        PeakWorkingSetBytes = $peak
        ExitCode = $p.ExitCode
        StdOut = $outText
        StdErr = $errText
    }
    $p.Dispose()
    if ($result.ExitCode -ne 0) { throw "Command failed ($($result.ExitCode)): $FileName $($Arguments -join ' ')`n$errText`n$outText" }
    return $result
}

function Get-ResultChecksum([string]$Output, [string]$Workload) {
    $lines = @($Output -split "`r?`n" | Where-Object { $_.Length -gt 0 })
    foreach ($line in $lines) {
        if ($line -match "^RESULT\|$([regex]::Escape($Workload))\|(-?\d+)$") { return $Matches[1] }
    }
    for ($i = 0; $i -lt ($lines.Count - 1); $i++) {
        if ($lines[$i] -eq "RESULT|$Workload|") { return $lines[$i + 1].Trim() }
    }
    throw "Could not find result for '$Workload' in output:`n$Output"
}

function Build-Daku([string]$Name) {
    $src = Join-Path $suite "daku\$Name.daku"
    $exe = Join-Path $build "daku-$Name.exe"
    $r = Invoke-ProcessMeasure $daku @('build','--output',$exe,$src) $root
    return [pscustomobject]@{ FileName=$exe; Args=@(); BuildMs=$r.Milliseconds }
}
function Build-Rust {
    $exe = Join-Path $build 'rust-benchmark.exe'
    $r = Invoke-ProcessMeasure $rustc @((Join-Path $suite 'rust\main.rs'),'-o',$exe,'-C','opt-level=3','-C','target-cpu=native','-C','lto=fat','-C','codegen-units=1') $root
    return [pscustomobject]@{ FileName=$exe; Args=@(); BuildMs=$r.Milliseconds }
}
function Build-Cpp {
    $exe = Join-Path $build 'cpp-benchmark.exe'
    $cmd = Join-Path $build 'build-cpp.cmd'
    $cppSrc = Join-Path $suite 'cpp\main.cpp'
    $cmdText = "@echo off`r`ncall `"$vcvars`" >nul`r`nif errorlevel 1 exit /b 1`r`ncl.exe /nologo /O2 /std:c++20 /EHsc /arch:AVX2 /Fe:`"$exe`" `"$cppSrc`"`r`n"
    [System.IO.File]::WriteAllText($cmd,$cmdText,[System.Text.Encoding]::ASCII)
    $r = Invoke-ProcessMeasure 'cmd.exe' @('/d','/c',$cmd) $root
    return [pscustomobject]@{ FileName=$exe; Args=@(); BuildMs=$r.Milliseconds }
}
function Build-CppHttp {
    $exe = Join-Path $build 'cpp-http-server.exe'
    $cmd = Join-Path $build 'build-cpp-http.cmd'
    $cppSrc = Join-Path $suite 'cpp\http_server.cpp'
    $cmdText = "@echo off`r`ncall `"$vcvars`" >nul`r`nif errorlevel 1 exit /b 1`r`ncl.exe /nologo /O2 /std:c++20 /EHsc /arch:AVX2 /Fe:`"$exe`" `"$cppSrc`"`r`n"
    [System.IO.File]::WriteAllText($cmd,$cmdText,[System.Text.Encoding]::ASCII)
    $r = Invoke-ProcessMeasure 'cmd.exe' @('/d','/c',$cmd) $root
    return [pscustomobject]@{ FileName=$exe; Args=@(); BuildMs=$r.Milliseconds }
}
function Build-RustHttp {
    $exe = Join-Path $build 'rust-http-server.exe'
    $r = Invoke-ProcessMeasure $rustc @((Join-Path $suite 'rust\http.rs'),'-o',$exe,'-C','opt-level=3','-C','target-cpu=native','-C','lto=fat','-C','codegen-units=1') $root
    return [pscustomobject]@{ FileName=$exe; Args=@(); BuildMs=$r.Milliseconds }
}
function Build-Java {
    $classes = Join-Path $build 'java-classes'
    New-Item -ItemType Directory -Force -Path $classes | Out-Null
    $r = Invoke-ProcessMeasure $javac @('-d',$classes,(Join-Path $suite 'java\Benchmark.java'),(Join-Path $suite 'java\BenchmarkHttpServer.java')) $root
    return [pscustomobject]@{ FileName=$java; Args=@('-cp',$classes,'Benchmark'); BuildMs=$r.Milliseconds }
}

Write-Host 'Building benchmark programs...'
$buildMeasures = [System.Collections.Generic.List[object]]::new()
$programs = @{}
foreach ($lang in @('node','bun')) {
    $exe = if ($lang -eq 'node') { $node } else { $bun }
    $programs[$lang] = [pscustomobject]@{ FileName=$exe; Args=@(); BuildMs=$null }
}
foreach ($name in @('numeric','calls','array','object','hof','startup')) {
    $dakuBuildSamples = [System.Collections.Generic.List[double]]::new()
    $measure = $null
    for ($i=0; $i -lt 3; $i++) { $measure = Build-Daku $name; $dakuBuildSamples.Add($measure.BuildMs) }
    $sortedDakuBuilds = @($dakuBuildSamples | Sort-Object)
    $buildMeasures.Add([pscustomobject]@{Language='Daku';Workload=$name;Milliseconds=$sortedDakuBuilds[1]})
    if ($name -eq 'startup') { $programs['Daku-startup'] = $measure }
    else { $programs["Daku-$name"] = $measure }
}
$httpDakuBuild = [System.Collections.Generic.List[double]]::new()
$httpDaku = $null
for ($i=0; $i -lt 3; $i++) { $httpDaku = Build-Daku 'http'; $httpDakuBuild.Add($httpDaku.BuildMs) }
$buildMeasures.Add([pscustomobject]@{Language='Daku';Workload='HTTP server';Milliseconds=@($httpDakuBuild | Sort-Object)[1]})
$rustHttp = Build-RustHttp
$cppHttp = Build-CppHttp
$buildMeasures.Add([pscustomobject]@{Language='Rust';Workload='HTTP server';Milliseconds=$rustHttp.BuildMs})
$buildMeasures.Add([pscustomobject]@{Language='C++/MSVC';Workload='HTTP server';Milliseconds=$cppHttp.BuildMs})

foreach ($factory in @('rust','cpp','java')) {
    $times = [System.Collections.Generic.List[double]]::new()
    $latest = $null
    for ($i=0; $i -lt 3; $i++) {
        switch ($factory) {
            'rust' { $latest = Build-Rust; $langName='Rust' }
            'cpp'  { $latest = Build-Cpp; $langName='C++/MSVC' }
            'java' { $latest = Build-Java; $langName='Java/HotSpot' }
        }
        $times.Add($latest.BuildMs)
    }
    $sorted = @($times | Sort-Object)
    $median = $sorted[[int][math]::Floor($sorted.Count / 2)]
    $buildMeasures.Add([pscustomobject]@{Language=$langName;Workload='all (single source)';Milliseconds=$median})
    if ($factory -eq 'rust') { $programs['Rust'] = $latest }
    if ($factory -eq 'cpp') { $programs['C++'] = $latest }
    if ($factory -eq 'java') { $programs['Java'] = $latest }
}

$expected = @{
    numeric='1249999975000000'
    calls='149999995000000'
    array='499999500000'
    object='12500032500000'
    hof='187499250000'
}
$runtimeRows = [System.Collections.Generic.List[object]]::new()
$memoryRows = [System.Collections.Generic.List[object]]::new()
$startupRows = [System.Collections.Generic.List[object]]::new()
$httpRows = [System.Collections.Generic.List[object]]::new()
$workloads = @('numeric','calls','array','object','hof')
$languages = @('Daku','Node.js/V8','Bun/JSC','Rust','Java/HotSpot','C++/MSVC')
$commands = @{}
foreach ($workload in $workloads) {
    $commands["Daku/$workload"] = [pscustomobject]@{FileName=$programs["Daku-$workload"].FileName;Args=@()}
    $commands["Node.js/V8/$workload"] = [pscustomobject]@{FileName=$node;Args=@((Join-Path $suite "js\$workload.js"))}
    $commands["Bun/JSC/$workload"] = [pscustomobject]@{FileName=$bun;Args=@('run',(Join-Path $suite "js\$workload.js"))}
    $commands["Rust/$workload"] = [pscustomobject]@{FileName=$programs['Rust'].FileName;Args=@($workload)}
    $commands["Java/HotSpot/$workload"] = [pscustomobject]@{FileName=$java;Args=@('-cp',(Join-Path $build 'java-classes'),'Benchmark',$workload)}
    $commands["C++/MSVC/$workload"] = [pscustomobject]@{FileName=$programs['C++'].FileName;Args=@($workload)}
}

Write-Host 'Checking outputs and timing runtime workloads...'
foreach ($workload in $workloads) {
    $keys = @("Daku/$workload","Node.js/V8/$workload","Bun/JSC/$workload","Rust/$workload","Java/HotSpot/$workload","C++/MSVC/$workload")
    foreach ($key in $keys) {
        $cmd = $commands[$key]
        $probe = Invoke-ProcessMeasure $cmd.FileName $cmd.Args $root
        $actual = Get-ResultChecksum $probe.StdOut $workload
        if ($actual -ne $expected[$workload]) { throw "$key checksum mismatch: expected $($expected[$workload]), got $actual" }
    }
    foreach ($key in $keys) {
        $cmd = $commands[$key]
        for ($i=0; $i -lt $Warmups; $i++) { [void](Invoke-ProcessMeasure $cmd.FileName $cmd.Args $root) }
    }
    $samples = @{}
    for ($i=0; $i -lt $Runs; $i++) {
        $ordered = @($keys | Get-Random -Count $keys.Count)
        foreach ($key in $ordered) {
            $cmd = $commands[$key]
            $r = Invoke-ProcessMeasure $cmd.FileName $cmd.Args $root
            $actual = Get-ResultChecksum $r.StdOut $workload
            if ($actual -ne $expected[$workload]) { throw "$key checksum changed during run ${i}: $actual" }
            if (-not $samples.ContainsKey($key)) { $samples[$key] = [System.Collections.Generic.List[double]]::new() }
            $samples[$key].Add($r.Milliseconds)
        }
    }
    foreach ($key in $keys) {
        $values = @($samples[$key] | Sort-Object)
        $median = $values[[int][math]::Floor($values.Count / 2)]
        $mean = ($values | Measure-Object -Average).Average
        $sumSquares = 0.0
        foreach ($v in $values) { $sumSquares += [math]::Pow(($v - $mean),2) }
        $sd = [math]::Sqrt($sumSquares / [math]::Max(1,($values.Count - 1)))
        $runtimeRows.Add([pscustomobject]@{Workload=$workload;Implementation=$key.Split('/')[0..($key.Split('/').Count-2)] -join '/';MedianMs=[math]::Round($median,3);MeanMs=[math]::Round($mean,3);StdDevMs=[math]::Round($sd,3);MinMs=[math]::Round(($values | Measure-Object -Minimum).Minimum,3);MaxMs=[math]::Round(($values | Measure-Object -Maximum).Maximum,3);Runs=$Runs;Checksum=$expected[$workload]})
    }
    foreach ($key in $keys) {
        $cmd = $commands[$key]
        $mem = [System.Collections.Generic.List[long]]::new()
        for ($i=0; $i -lt $MemoryRuns; $i++) { $r = Invoke-ProcessMeasure $cmd.FileName $cmd.Args $root -SampleMemory; $mem.Add($r.PeakWorkingSetBytes) }
        $m = @($mem | Sort-Object)
        $memoryRows.Add([pscustomobject]@{Workload=$workload;Implementation=$key.Split('/')[0..($key.Split('/').Count-2)] -join '/';MedianPeakWorkingSetMiB=[math]::Round($m[[int][math]::Floor($m.Count/2)] / 1MB,2);Runs=$MemoryRuns})
    }
    Write-Host "  Completed $workload"
}

Write-Host 'Measuring cold process startup...'
$startupCommands = @{
    'Daku AOT'=@($programs['Daku-startup'].FileName)
    'Node.js/V8'=@($node,(Join-Path $suite 'js\startup.js'))
    'Bun/JSC'=@($bun,'run',(Join-Path $suite 'js\startup.js'))
    'Rust'=@($programs['Rust'].FileName,'startup')
    'Java/HotSpot'=@($java,'-cp',(Join-Path $build 'java-classes'),'Benchmark','startup')
    'C++/MSVC'=@($programs['C++'].FileName,'startup')
}
foreach ($label in $startupCommands.Keys) {
    $argv = $startupCommands[$label]
    $exe = $argv[0]
    $args = @(); if ($argv.Count -gt 1) { $args = @($argv[1..($argv.Count-1)]) }
    for ($i=0; $i -lt $Warmups; $i++) { [void](Invoke-ProcessMeasure $exe $args $root) }
    $samples = [System.Collections.Generic.List[double]]::new()
    for ($i=0; $i -lt 15; $i++) {
        $r = Invoke-ProcessMeasure $exe $args $root
        if ($r.StdOut.Trim() -notmatch '^(READY|READY\r?\n)$') { throw "Startup output check failed for ${label}: $($r.StdOut)" }
        $samples.Add($r.Milliseconds)
    }
    $values = @($samples | Sort-Object)
    $startupRows.Add([pscustomobject]@{Implementation=$label;MedianMs=[math]::Round($values[[int][math]::Floor($values.Count/2)],3);P10Ms=[math]::Round($values[1],3);P90Ms=[math]::Round($values[13],3);Runs=15})
}

Write-Host 'Benchmarking HTTP servers with oha (64 connections, 3 x 4s runs)...'
$classes = Join-Path $build 'java-classes'
$httpConfigPath = Join-Path $build 'http-config.json'
$httpConfig = [ordered]@{
    cwd=$root
    oha=$oha
    servers=@(
        [ordered]@{name='Daku AOT';command=@($httpDaku.FileName)},
        [ordered]@{name='Node.js/V8';command=@($node,(Join-Path $suite 'js\http-node.js'))},
        [ordered]@{name='Bun/JSC';command=@($bun,'run',(Join-Path $suite 'js\http-bun.js'))},
        [ordered]@{name='Rust';command=@($rustHttp.FileName)},
        [ordered]@{name='Java/HotSpot';command=@($java,'-cp',$classes,'BenchmarkHttpServer')},
        [ordered]@{name='C++/MSVC';command=@($cppHttp.FileName)}
    )
}
$httpConfig | ConvertTo-Json -Depth 6 | Set-Content -Encoding utf8 $httpConfigPath
$httpRun = Invoke-ProcessMeasure $python @((Join-Path $suite 'http_oha.py'),$httpConfigPath) $root
$httpResult = $httpRun.StdOut | ConvertFrom-Json
foreach ($row in $httpResult.results) {
    if ($row.errors -ne 0) { throw "HTTP benchmark had $($row.errors) failed requests for $($row.implementation)" }
    $httpRows.Add($row)
}

$cpu = Get-CimInstance Win32_Processor | Select-Object -First 1
$os = Get-CimInstance Win32_OperatingSystem
$computer = Get-CimInstance Win32_ComputerSystem
$versions = [ordered]@{
    Daku=((Invoke-ProcessMeasure $daku @('--version') $root).StdOut.Trim())
    Node=(& $node --version).Trim()
    Bun=(& $bun --version).Trim()
    Rust=(& $rustc --version).Trim()
    Java=((& $java -version 2>&1 | Select-Object -First 1).ToString())
    CppCompiler='MSVC 14.52.37025 /O2 /arch:AVX2'
    Oha=((& $oha --version).Trim())
}
$report = [ordered]@{
    schema='daku-cross-language-benchmark-v1'
    generatedAt=(Get-Date).ToString('o')
    host=[ordered]@{Computer=$computer.Model;CPU=$cpu.Name;PhysicalCores=$cpu.NumberOfCores;LogicalProcessors=$cpu.NumberOfLogicalProcessors;RAM_GiB=[math]::Round($computer.TotalPhysicalMemory/1GB,1);OS=$os.Caption;OSVersion=$os.Version;OSBuild=$os.BuildNumber}
    tools=$versions
    method=[ordered]@{RuntimeRuns=$Runs;WarmupProcesses=$Warmups;MemoryRuns=$MemoryRuns;StartupRuns=15;RuntimeMetric='wall-clock whole-process execution; includes launch; one benchmark payload per process';MemoryMetric='Windows peak process working set counter, sampled during process lifetime at approximately 1 ms';RustFlags='-C opt-level=3 -C target-cpu=native -C lto=fat -C codegen-units=1';CppFlags='/O2 /std:c++20 /arch:AVX2';Java='OpenJDK 17 default HotSpot';Correctness='fixed expected checksums checked before and during timing'}
    workloads=$workloads
    compileTimes=$buildMeasures
    runtime=$runtimeRows
    startup=$startupRows
    memory=$memoryRows
    http=[ordered]@{workers=$httpResult.workers;durationSeconds=$httpResult.duration_s;warmupSeconds=$httpResult.warmup_s;repeats=$httpResult.repeats;response=$httpResult.response;results=$httpRows}
}
$cpuDataPath = Join-Path $build 'cpu-data.json'
$report | ConvertTo-Json -Depth 8 | Set-Content -Encoding utf8 $cpuDataPath
$renderer = Join-Path $suite 'render_report.py'
& $python $renderer
if ($LASTEXITCODE -ne 0) { throw 'Failed to render the unified benchmark report.' }
