# bench/app_bench/run_app_bench.ps1 — Real-World Application Benchmark: AetherScope
# Compares Aether 2.0.0 (100% Pure Aether MIR/SSA+RegAlloc, ZERO C/LLVM/Rust) vs Go 1.26 vs Rust 1.98 (-O3) vs Node.js v24
# Identical task: Recursive repo scan (E:\bc) + 20-thread LOC/symbol analysis + full-repo NIST SHA-256 + Live HTTP/1.1 JSON API server!
$ErrorActionPreference = "Stop"

$outDir = "build\app_bench"
New-Item -ItemType Directory -Force -Path $outDir | Out-Null
$target = "E:\bc"

Write-Host "=== 1. BUILDING ALL 4 AETHERSCOPE IMPLEMENTATIONS ===" -ForegroundColor Cyan

# Aether 2.0.0
$sw = [System.Diagnostics.Stopwatch]::StartNew()
.\bin\aether.exe build apps\aetherscope\main.ae -o "$outDir\scope_ae.exe" | Out-Null
$sw.Stop()
if ($LASTEXITCODE -ne 0) { throw "Aether build failed" }
$ct_ae = [math]::Round($sw.Elapsed.TotalMilliseconds, 2)
$sz_ae = [math]::Round((Get-Item "$outDir\scope_ae.exe").Length / 1024.0, 1)

# Go 1.26
$sw = [System.Diagnostics.Stopwatch]::StartNew()
go build -o "$outDir\scope_go.exe" bench\app_bench\scope_go.go | Out-Null
$sw.Stop()
if ($LASTEXITCODE -ne 0) { throw "Go build failed" }
$ct_go = [math]::Round($sw.Elapsed.TotalMilliseconds, 2)
$sz_go = [math]::Round((Get-Item "$outDir\scope_go.exe").Length / 1024.0, 1)

# Rust 1.98 -O3
$sw = [System.Diagnostics.Stopwatch]::StartNew()
rustc -C opt-level=3 bench\app_bench\scope_rs.rs -o "$outDir\scope_rs.exe" 2>&1 | Out-Null
$sw.Stop()
if ($LASTEXITCODE -ne 0) { throw "Rust build failed" }
$ct_rs = [math]::Round($sw.Elapsed.TotalMilliseconds, 2)
$sz_rs = [math]::Round((Get-Item "$outDir\scope_rs.exe").Length / 1024.0, 1)

# Node.js v24 (runtime binary size for reference)
$nodeExe = (Get-Command node).Source
$sz_node_rt = [math]::Round((Get-Item $nodeExe).Length / 1024.0, 1)

Write-Host ("  Aether 2.0.0 : compile = {0,7:F2} ms | standalone exe = {1,7:F1} KB" -f $ct_ae, $sz_ae) -ForegroundColor Green
Write-Host ("  Rust 1.98 -O3: compile = {0,7:F2} ms | standalone exe = {1,7:F1} KB" -f $ct_rs, $sz_rs)
Write-Host ("  Go 1.26      : compile = {0,7:F2} ms | standalone exe = {1,7:F1} KB" -f $ct_go, $sz_go)
Write-Host ("  Node.js v24  : compile =     N/A    | runtime exe    = {0,7:F1} KB (+ script)" -f $sz_node_rt)

Write-Host ""
Write-Host "=== 2. COLD CLI END-TO-END SCAN (--scan-only, 1 warmup + 5 interleaved rounds, median) ===" -ForegroundColor Cyan

function Run-Scan($exe, $argList) {
    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    $out = (& $exe @argList | Out-String).Trim()
    $sw.Stop()
    $j = $out | ConvertFrom-Json
    return @{ wall_ms = $sw.Elapsed.TotalMilliseconds; scan_ms = [double]$j.scan_us / 1000.0; files = $j.total_files; code = $j.total_code; fns = $j.total_fns }
}

# Warmup
$null = Run-Scan "$outDir\scope_ae.exe" @("--dir", $target, "--scan-only")
$null = Run-Scan "$outDir\scope_rs.exe" @("--dir", $target, "--scan-only")
$null = Run-Scan "$outDir\scope_go.exe" @("--dir", $target, "--scan-only")
$null = Run-Scan "node" @("bench\app_bench\scope_node.mjs", "--dir", $target, "--scan-only")

$w_ae=@(); $s_ae=@(); $w_rs=@(); $s_rs=@(); $w_go=@(); $s_go=@(); $w_nd=@(); $s_nd=@()
$parity = $null
for ($r = 0; $r -lt 5; $r++) {
    $ra = Run-Scan "$outDir\scope_ae.exe" @("--dir", $target, "--scan-only")
    $rr = Run-Scan "$outDir\scope_rs.exe" @("--dir", $target, "--scan-only")
    $rg = Run-Scan "$outDir\scope_go.exe" @("--dir", $target, "--scan-only")
    $rn = Run-Scan "node" @("bench\app_bench\scope_node.mjs", "--dir", $target, "--scan-only")
    if ($ra.files -ne $rr.files -or $rr.files -ne $rg.files -or $rg.files -ne $rn.files) {
        throw "FILE COUNT MISMATCH: AE=$($ra.files) RS=$($rr.files) GO=$($rg.files) ND=$($rn.files)"
    }
    if ($ra.code -ne $rr.code -or $rr.code -ne $rg.code -or $rg.code -ne $rn.code) {
        throw "CODE LOC MISMATCH: AE=$($ra.code) RS=$($rr.code) GO=$($rg.code) ND=$($rn.code)"
    }
    if ($ra.fns -ne $rr.fns -or $rr.fns -ne $rg.fns -or $rg.fns -ne $rn.fns) {
        throw "FN COUNT MISMATCH: AE=$($ra.fns) RS=$($rr.fns) GO=$($rg.fns) ND=$($rn.fns)"
    }
    $parity = $ra
    $w_ae += $ra.wall_ms; $s_ae += $ra.scan_ms
    $w_rs += $rr.wall_ms; $s_rs += $rr.scan_ms
    $w_go += $rg.wall_ms; $s_go += $rg.scan_ms
    $w_nd += $rn.wall_ms; $s_nd += $rn.scan_ms
}

$mw_ae = [math]::Round(($w_ae | Sort-Object)[2], 2); $ms_ae = [math]::Round(($s_ae | Sort-Object)[2], 2)
$mw_rs = [math]::Round(($w_rs | Sort-Object)[2], 2); $ms_rs = [math]::Round(($s_rs | Sort-Object)[2], 2)
$mw_go = [math]::Round(($w_go | Sort-Object)[2], 2); $ms_go = [math]::Round(($s_go | Sort-Object)[2], 2)
$mw_nd = [math]::Round(($w_nd | Sort-Object)[2], 2); $ms_nd = [math]::Round(($s_nd | Sort-Object)[2], 2)

Write-Host ("  Parity VERIFIED: files={0}, code_loc={1}, fns={2} (4/4 EXACT MATCH!)" -f $parity.files, $parity.code, $parity.fns) -ForegroundColor Yellow
Write-Host ("  Aether 2.0.0 : wall = {0,6:F2} ms | in-proc scan = {1,5:F2} ms (pure-Aether MIR/SSA SHA-256, 20T)" -f $mw_ae, $ms_ae) -ForegroundColor Green
Write-Host ("  Rust 1.98 -O3: wall = {0,6:F2} ms | in-proc scan = {1,5:F2} ms (pure-Rust SW SHA-256, 20T)" -f $mw_rs, $ms_rs)
Write-Host ("  Go 1.26      : wall = {0,6:F2} ms | in-proc scan = {1,5:F2} ms (Go asm SHA-NI, 20 goroutines)" -f $mw_go, $ms_go)
Write-Host ("  Node.js v24  : wall = {0,6:F2} ms | in-proc scan = {1,5:F2} ms (OpenSSL C++ SHA-NI, 1T)" -f $mw_nd, $ms_nd)

Write-Host ""
Write-Host "=== 3. LIVE HTTP/1.1 API SERVER LOAD TEST (200 reqs = 10x20 concurrent, Default & Connection:close + Peak RSS) ===" -ForegroundColor Cyan

$ht_ae = (node bench\app_bench\load_driver.mjs "Aether 2.0.0" "$outDir\scope_ae.exe" (@("--dir",$target,"--port","18890") | ConvertTo-Json -Compress) 18890 $target | Out-String) | ConvertFrom-Json
$ht_rs = (node bench\app_bench\load_driver.mjs "Rust 1.98 -O3" "$outDir\scope_rs.exe" (@("--dir",$target,"--port","18891") | ConvertTo-Json -Compress) 18891 $target | Out-String) | ConvertFrom-Json
$ht_go = (node bench\app_bench\load_driver.mjs "Go 1.26" "$outDir\scope_go.exe" (@("--dir",$target,"--port","18892") | ConvertTo-Json -Compress) 18892 $target | Out-String) | ConvertFrom-Json
$ht_nd = (node bench\app_bench\load_driver.mjs "Node.js v24" "node" (@("bench\app_bench\scope_node.mjs","--dir",$target,"--port","18893") | ConvertTo-Json -Compress) 18893 $target | Out-String) | ConvertFrom-Json

if ($ht_ae.bin_sha256 -ne $ht_rs.bin_sha256 -or $ht_rs.bin_sha256 -ne $ht_go.bin_sha256 -or $ht_go.bin_sha256 -ne $ht_nd.bin_sha256) {
    throw "SHA-256 MISMATCH across HTTP servers!"
}
Write-Host ("  SHA-256 Parity on 865KB bin/aether.exe: {0} (4/4 BIT-EXACT!)" -f $ht_ae.bin_sha256) -ForegroundColor Yellow

foreach ($h in @($ht_ae, $ht_rs, $ht_go, $ht_nd)) {
    Write-Host ("  {0,-14} | first-200={1,6:F1} ms | close={2,6:F0} req/s (p50={3,5:F2}ms) | default={4,6:F0} req/s (p50={5,5:F2}ms) | RSS={6,5:F1} MB" -f `
        $h.name, $h.cold_server_first200_ms, $h.http_close.req_per_sec, $h.http_close.p50_ms, $h.http_default.req_per_sec, $h.http_default.p50_ms, $h.rss_mb)
}

$summary = [pscustomobject]@{
    cpu = "Intel Core i5-14600K (14C/20T)"
    target_repo = $target
    parity = @{ files = $parity.files; code_loc = $parity.code; fns = $parity.fns; bin_aether_sha256 = $ht_ae.bin_sha256 }
    build = @{
        aether = @{ compile_ms = $ct_ae; size_kb = $sz_ae }
        rust   = @{ compile_ms = $ct_rs; size_kb = $sz_rs }
        go     = @{ compile_ms = $ct_go; size_kb = $sz_go }
        node   = @{ compile_ms = $null;  runtime_size_kb = $sz_node_rt }
    }
    cli_scan_5round_median = @{
        aether = @{ wall_ms = $mw_ae; in_proc_ms = $ms_ae }
        rust   = @{ wall_ms = $mw_rs; in_proc_ms = $ms_rs }
        go     = @{ wall_ms = $mw_go; in_proc_ms = $ms_go }
        node   = @{ wall_ms = $mw_nd; in_proc_ms = $ms_nd }
    }
    http_server = @{ aether = $ht_ae; rust = $ht_rs; go = $ht_go; node = $ht_nd }
}
$summary | ConvertTo-Json -Depth 6 | Set-Content "bench\app_bench\results.json" -Encoding UTF8
Write-Host "Saved bench\app_bench\results.json" -ForegroundColor Green
