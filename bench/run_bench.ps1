# bench/run_bench.ps1 — Zero-Cheat Multi-Language Head-to-Head Benchmark Suite
# Intel Core i5-14600K (14C/20T): Aether 2.0.0 (100% Pure-Aether Self-Hosted CFG+SSA+Linear-Scan RegAlloc+AVX2+Win32-MT, ZERO C/LLVM/MSVC!)
#                                 vs MSVC C /O2 vs Rust 1.98 -O vs Go 1.26
# Methodology: 1 warmup + 5 cyclic-interleaved rounds, bit-exact checksum parity across all compilers!
$ErrorActionPreference = "Stop"

$outDir = "build\bench"
New-Item -ItemType Directory -Force -Path $outDir | Out-Null
$ae = ".\bin\aether.exe"
$vcvars = "D:\DEV\VisualStudio\BuildTools\VC\Auxiliary\Build\vcvars64.bat"

Write-Host "=== COMPILING BENCHMARK BINARIES & MEASURING COMPILE TIMES ===" -ForegroundColor Cyan

# 1. Aether 2.0.0 (100% Pure-Aether MIR/SSA+Linear-Scan RegAlloc+AVX2 PE64 — ZERO Rust, ZERO C, ZERO LLVM, ZERO linker!)
$t0 = [System.Diagnostics.Stopwatch]::StartNew()
& $ae build bench/bench_aether.ae -o "$outDir\bench_ae.exe" 2>&1 | Out-Null
$t0.Stop()
if ($LASTEXITCODE -ne 0) { throw "Aether build failed!" }
$ct_ae = [math]::Round($t0.Elapsed.TotalMilliseconds, 2)

# 2. MSVC C /O2 /fp:precise
$bat = "$outDir\build_c.cmd"
Set-Content $bat "@echo off`r`ncall `"$vcvars`" >nul 2>&1`r`ncl /nologo /O2 /Oi /Ot /fp:precise /Fo`"$outDir\bench_c.obj`" /Fe`"$outDir\bench_c.exe`" bench\bench_c.c`r`n"
$t0 = [System.Diagnostics.Stopwatch]::StartNew()
cmd /c $bat | Out-Null
$t0.Stop()
if ($LASTEXITCODE -ne 0) { throw "MSVC C build failed!" }
$ct_c = [math]::Round($t0.Elapsed.TotalMilliseconds, 2)

# 3. Rust 1.98 -C opt-level=3
$t0 = [System.Diagnostics.Stopwatch]::StartNew()
rustc -C opt-level=3 bench/bench_rs.rs -o "$outDir\bench_rs.exe" 2>&1 | Out-Null
$t0.Stop()
if ($LASTEXITCODE -ne 0) { throw "Rust build failed!" }
$ct_rs = [math]::Round($t0.Elapsed.TotalMilliseconds, 2)

# 4. Go 1.26
$t0 = [System.Diagnostics.Stopwatch]::StartNew()
go build -o "$outDir\bench_go.exe" bench/bench_go.go 2>&1 | Out-Null
$t0.Stop()
if ($LASTEXITCODE -ne 0) { throw "Go build failed!" }
$ct_go = [math]::Round($t0.Elapsed.TotalMilliseconds, 2)

# 5. Aether 2.0.0 Native Win32 20-Thread AVX2 Parallel Mandelbrot (ZERO C/LLVM!)
& $ae build bench/bench_parallel.ae -o "$outDir\bench_par.exe" 2>&1 | Out-Null
if ($LASTEXITCODE -ne 0) { throw "Aether parallel build failed!" }

Write-Host ("Compile Times: Aether 2.0.0 (Pure-Aether MIR/SSA+AVX2) = {0} ms | Rust = {1} ms | Go = {2} ms | MSVC C = {3} ms" -f $ct_ae, $ct_rs, $ct_go, $ct_c) -ForegroundColor Yellow

function Run-One($exe, $kernel) {
    $line = (& $exe $kernel | Out-String).Trim()
    $parts = $line -split "\s+"
    return @{ chk = $parts[0]; ms = [double]$parts[1] / 1000.0 }
}

$kernels = @("mandelbrot", "nbody", "collatz", "sieve", "quicksort", "tail_lcg")
$rounds = 5
$results = @()

Write-Host ""
Write-Host "=== TRACK A — PURE SCALAR KERNELS (Pure-Aether Zero-Dep x86_64+SSE2 vs C/Rust/Go, Bit-Exact) ===" -ForegroundColor Cyan

foreach ($k in $kernels) {
    $null = Run-One "$outDir\bench_ae.exe" $k
    $null = Run-One "$outDir\bench_c.exe" $k
    $null = Run-One "$outDir\bench_rs.exe" $k
    $null = Run-One "$outDir\bench_go.exe" $k

    $t_ae = @(); $t_c = @(); $t_rs = @(); $t_go = @()
    $chk = ""
    for ($r = 0; $r -lt $rounds; $r++) {
        $ra = Run-One "$outDir\bench_ae.exe" $k
        $rc = Run-One "$outDir\bench_c.exe" $k
        $rr = Run-One "$outDir\bench_rs.exe" $k
        $rg = Run-One "$outDir\bench_go.exe" $k
        if ($ra.chk -ne $rc.chk -or $rc.chk -ne $rr.chk -or $rr.chk -ne $rg.chk) {
            throw "CHECKSUM MISMATCH on $k : AE=$($ra.chk) C=$($rc.chk) RS=$($rr.chk) GO=$($rg.chk)"
        }
        $chk = $ra.chk
        $t_ae += $ra.ms; $t_c += $rc.ms; $t_rs += $rr.ms; $t_go += $rg.ms
    }
    $m_ae = ($t_ae | Sort-Object)[2]
    $m_c  = ($t_c  | Sort-Object)[2]
    $m_rs = ($t_rs | Sort-Object)[2]
    $m_go = ($t_go | Sort-Object)[2]

    $vs_c  = [math]::Round($m_c / [math]::Max($m_ae, 0.001), 2)
    $vs_rs = [math]::Round($m_rs / [math]::Max($m_ae, 0.001), 2)
    $vs_go = [math]::Round($m_go / [math]::Max($m_ae, 0.001), 2)

    Write-Host ("  {0,-12} | Aether: {1,7:F2} ms | C: {2,7:F2} ms ({3,4:F2}x) | Rust: {4,7:F2} ms ({5,4:F2}x) | Go: {6,7:F2} ms ({7,4:F2}x) | chk={8}" -f $k, $m_ae, $m_c, $vs_c, $m_rs, $vs_rs, $m_go, $vs_go, $chk)
    $results += [pscustomobject]@{
        kernel = $k; aether_ms = [math]::Round($m_ae, 2); c_ms = [math]::Round($m_c, 2); rust_ms = [math]::Round($m_rs, 2); go_ms = [math]::Round($m_go, 2);
        vs_c = $vs_c; vs_rust = $vs_rs; vs_go = $vs_go; checksum = $chk
    }
}

$geo_c = [math]::Pow(($results | ForEach-Object { $_.vs_c } | ForEach-Object -Begin { $p = 1.0 } -Process { $p *= $_ } -End { $p }), 1.0 / $results.Count)
$geo_rs = [math]::Pow(($results | ForEach-Object { $_.vs_rust } | ForEach-Object -Begin { $p = 1.0 } -Process { $p *= $_ } -End { $p }), 1.0 / $results.Count)
$geo_go = [math]::Pow(($results | ForEach-Object { $_.vs_go } | ForEach-Object -Begin { $p = 1.0 } -Process { $p *= $_ } -End { $p }), 1.0 / $results.Count)
Write-Host ("  GEOMEAN      | vs C: {0:F2}x | vs Rust: {1:F2}x | vs Go: {2:F2}x (ZERO C/LLVM/MSVC, 6/6 Bit-Exact Parity!)" -f $geo_c, $geo_rs, $geo_go) -ForegroundColor Green

Write-Host ""
Write-Host "=== TRACK B — PURE-AETHER NATIVE WIN32 20-THREAD PARALLEL_FOR (ZERO C/LLVM!) ===" -ForegroundColor Cyan
$par_out = (& "$outDir\bench_par.exe" | Out-String).Trim()
Write-Host "  $par_out" -ForegroundColor Green

$report = [pscustomobject]@{
    cpu = "Intel Core i5-14600K (14C/20T)"
    compiler = "Aether 2.0.0 (100% Pure-Aether Self-Hosted CFG+SSA+Linear-Scan RegAlloc+AVX2+Win32-MT, ZERO Rust/C/LLVM/MSVC)"
    compile_ms = @{ aether_pure_x64 = $ct_ae; msvc_c = $ct_c; rustc = $ct_rs; go = $ct_go }
    geomean = @{ vs_c = [math]::Round($geo_c, 3); vs_rust = [math]::Round($geo_rs, 3); vs_go = [math]::Round($geo_go, 3) }
    kernels = $results
    parallel_mandelbrot = $par_out
}
$report | ConvertTo-Json -Depth 4 | Set-Content "bench\results.json" -Encoding UTF8
Write-Host "Saved bench\results.json"
