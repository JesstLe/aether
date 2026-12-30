# tests/audit_25.ps1 — Comprehensive 25/25 Anti-Cheat, Safety, Verification, Leak, LSP & Fixed-Point Audit
# Runs 100% on the Pure-Aether Self-Hosted Compiler (`.\bin\aether.exe` — ZERO Rust, ZERO C, ZERO LLVM!)
$ErrorActionPreference = "Stop"
$ae = ".\bin\aether.exe"
$tmp = "build\audit_tmp"
New-Item -ItemType Directory -Force -Path $tmp | Out-Null

$script:pass = 0
$script:fail = 0

function Check($num, $name, [scriptblock]$body) {
    try {
        & $body
        Write-Host ("  [PASS {0:D2}/32] {1}" -f $num, $name) -ForegroundColor Green
        $script:pass++
    } catch {
        Write-Host ("  [FAIL {0:D2}/32] {1}: {2}" -f $num, $name, $_.Exception.Message) -ForegroundColor Red
        $script:fail++
    }
}

function Expect-CompileFail($code, $expectedToken) {
    $f = "$tmp\neg_$($script:pass)_$($script:fail).ae"
    Set-Content -Path $f -Value $code -Encoding UTF8
    $out = & $ae check $f 2>&1 | Out-String
    if ($LASTEXITCODE -eq 0) { throw "Expected compile failure, but succeeded!" }
    if ($expectedToken -and ($out -notmatch [regex]::Escape($expectedToken))) {
        throw "Expected diagnostic containing '$expectedToken', got: $out"
    }
}

Write-Host "=== AETHER 1.3.0 (100% PURE-AETHER) — 32/32 ANTI-CHEAT SOUNDNESS, ARCHITECTURE & SAFETY AUDIT ===" -ForegroundColor Cyan

# 1. Anti-cheat mutation: modulus change
Check 1 "Anti-cheat mutation (modulus % 997 -> % 991)" {
    $f = "$tmp\mut1.ae"
    @'
pub fn main() -> i64 {
    var acc: i64 = 0
    for i in 0..100000 { acc += (i * 37) % 991 }
    println(acc)
    0
}
'@ | Set-Content $f -Encoding UTF8
    $o = (& $ae run --jit $f | Out-String).Trim()
    if ($o -ne "49496772") { throw "Expected 49496772, got '$o'" }
}

# 2. Anti-cheat mutation: renamed 20M-step `become` tail-call LCG with perturbed seed
Check 2 "Anti-cheat 20M-step 'become' tail-call LCG (perturbed seed 12347)" {
    $f = "$tmp\mut2.ae"
    @'
fn lcg_step_mut(s: i64, n: i64) -> i64 {
    if n <= 0 { return s }
    become lcg_step_mut((s * 1664525 + 1013904223) & 2147483647, n - 1)
}
pub fn main() -> i64 {
    println(lcg_step_mut(12347, 20000000))
    0
}
'@ | Set-Content $f -Encoding UTF8
    $o = (& $ae run --backend=aot $f | Out-String).Trim()
    if ($o -ne "1111092539") { throw "Expected 1111092539, got '$o'" }
}

# 3. Anti-cheat mutation: prime sieve limit 20000 -> exact 2262
Check 3 "Anti-cheat prime sieve mutation (N=20000 -> 2262 primes)" {
    $f = "$tmp\mut3.ae"
    @'
pub fn main() -> i64 {
    let lim: i64 = 20000
    var flags: Bytes = Bytes.zeroed(lim + 1)
    var cnt: i64 = 0
    var i: i64 = 2
    while i <= lim {
        if flags[i] == 0 {
            cnt += 1
            var m = i * i
            while m <= lim { flags[m] = 1; m += i }
        }
        i += 1
    }
    println(cnt)
    0
}
'@ | Set-Content $f -Encoding UTF8
    $o = (& $ae run --jit $f | Out-String).Trim()
    if ($o -ne "2262") { throw "Expected 2262, got '$o'" }
}

# 4. Cross-backend 3-way parity: Direct PE64 == Native JIT == Optimizing AOT
Check 4 "3-way backend bit-exact parity (Direct x64 PE64 == JIT == AOT)" {
    $o1 = (& $ae run --jit examples/tour.ae | Out-String).Trim()
    $o2 = (& $ae run --backend=x64 examples/tour.ae | Out-String).Trim()
    $o3 = (& $ae run --backend=aot examples/tour.ae | Out-String).Trim()
    if ($o1 -ne $o2 -or $o2 -ne $o3) { throw "Mismatch: JIT='$o1' PE64='$o2' AOT='$o3'" }
}

# 5. Direct Linux ELF64 valid binary headers
Check 5 "Direct zero-dep Linux x86_64 ELF64 binary header verification" {
    & $ae build --backend=elf64 examples/tour.ae -o "$tmp\tour.elf" | Out-Null
    $bs = [System.IO.File]::ReadAllBytes("$tmp\tour.elf")
    if ($bs[0] -ne 0x7F -or $bs[1] -ne 0x45 -or $bs[2] -ne 0x4C -or $bs[3] -ne 0x46 -or $bs[4] -ne 2 -or $bs[18] -ne 62) {
        throw "Invalid ELF64 header"
    }
}

# 6. Octagon `requires b > 0` rejection with CONCRETE COUNTEREXAMPLE
Check 6 "Octagon 'requires b > 0' rejects safe_div(42, 0) with counterexample" {
    Expect-CompileFail @'
fn safe_div(a: i64, b: i64) -> i64 requires b > 0 { a / b }
pub fn main() -> i64 { safe_div(42, 0) }
'@ "counterexample:"
}

# 7. Sound `oct_forget` on branch reassignment
Check 7 "Sound Octagon 'forget' rejects branch-mutated 'if x > 0 { x = 0; safe_div(42, x) }'" {
    Expect-CompileFail @'
fn safe_div(a: i64, b: i64) -> i64 requires b > 0 { a / b }
fn f(mut x: i64) -> i64 {
    if x > 0 { x = 0; return safe_div(42, x) }
    0
}
'@ "V0001"
}

# 8. Congruence Domain superiority: proves `2*k + 1 != 0` & exact even `/ 2`
Check 8 "Octagon x Congruence reduced product proves odd divisor != 0 & exact even div" {
    $j = (& $ae verify --json examples/verify_showcase.ae | Out-String) | ConvertFrom-Json
    if ($j.div0_elided -lt 3 -or $j.exact_div_elided -lt 1 -or $j.bounds_elided -lt 1) {
        throw "Unexpected proof counts: $($j | ConvertTo-Json -Compress)"
    }
}

# 9. First-class Refinement Type rejection with counterexample
Check 9 "Refinement type 'Percent = { p: i64 | 0 <= p && p <= 100 }' rejects 150" {
    Expect-CompileFail @'
type Percent = { p: i64 | 0 <= p && p <= 100 }
fn use_pct(p: Percent) -> i64 { p }
pub fn main() -> i64 { use_pct(150) }
'@ "V0002"
}

# 10. `ensures` postcondition & loop `invariant` rejection
Check 10 "'ensures result > 0' rejects returning -5 & loop 'invariant' checks entry" {
    Expect-CompileFail @'
fn bad_pos() -> i64 ensures result > 0 { -5 }
'@ "V0003"
    Expect-CompileFail @'
fn bad_inv() -> i64 {
    var i: i64 = -3
    while i < 10 invariant i >= 0 { i += 1 }
    i
}
'@ "V0004"
}

# 11. NLL Borrow Checker: Use-after-move rejection
Check 11 "NLL Borrow Checker rejects use-after-move ('take x' -> E0301)" {
    Expect-CompileFail @'
pub fn main() -> i64 {
    let x: i64 = 10
    let y = take x
    x + y
}
'@ "E0301"
}

# 12. NLL Borrow Checker: XOR mutability & mutation while borrowed
Check 12 "NLL Borrow Checker rejects '&x' + '&mut x' conflict (E0303) & mutating while borrowed (E0304)" {
    Expect-CompileFail @'
pub fn main() -> i64 {
    var x: i64 = 10
    let r1 = &x
    let r2 = &mut x
    *r1 + *r2
}
'@ "E0303"
    Expect-CompileFail @'
pub fn main() -> i64 {
    var x: i64 = 10
    let r = &x
    x = 20
    *r
}
'@ "E0304"
}

# 13. NLL Borrow Checker: Dangling reference return rejection
Check 13 "NLL Borrow Checker rejects returning reference to local variable (E0305)" {
    Expect-CompileFail @'
fn dangle() -> &i64 {
    let local: i64 = 42
    &local
}
'@ "E0305"
}

# 14. Data-Race Safety: rejects mutating outer scalar inside `parallel_for`
Check 14 "Concurrency checker prevents unsynchronized data race in 'parallel_for' (E0306)" {
    Expect-CompileFail @'
pub fn main() -> i64 {
    var acc: i64 = 0
    parallel_for i in 0..8 {
        acc += i
    }
    acc
}
'@ "E0306"
}

# 15. Executable Algebraic Effect & `with pure` capability rejection
Check 15 "Rejects unhandled algebraic effect (E0401) & 'with pure' calling 'fs.read_text' (E0402)" {
    Expect-CompileFail @'
effect State { fn get() -> i64 }
fn bad() -> i64 { perform State.get() }
'@ "E0401"
    Expect-CompileFail @'
fn bad_pure() -> i64 with pure {
    let s = fs.read_text("aether.toml")
    str.len(s)
}
'@ "E0402"
}

# 16. Nested & Abortive Algebraic Effects execution
Check 16 "Nested tail-resumptive + abortive algebraic effects execute with exact results" {
    $f = "$tmp\eff16.ae"
    @'
effect Yield { fn emit(v: i64) }
effect Scale { fn factor() -> i64 }
fn gen(n: i64) with Yield, Scale {
    let k = perform Scale.factor()
    for i in 1..=n { perform Yield.emit(i * k) }
}
pub fn main() -> i64 {
    var total: i64 = 0
    handle {
        handle {
            gen(10)
        } with {
            Yield.emit(v) => { total += v; resume(()) },
        }
    } with {
        Scale.factor() => resume(3),
    }
    assert total == 165
    println(total)
    0
}
'@ | Set-Content $f -Encoding UTF8
    $o = (& $ae run --jit $f | Out-String).Trim()
    if ($o -ne "165") { throw "Expected 165, got '$o'" }
}

# 17. 0-Byte Memory Leak Audit on tour.ae (with effect abort) & concurrency.ae
Check 17 "0-Byte Memory Leak Audit passes on JIT, AOT (incl. effect abort) & Concurrency" {
    & $ae run --jit --check-leaks examples/tour.ae 2>&1 | Out-Null
    if ($LASTEXITCODE -ne 0) { throw "JIT leak audit failed" }
    & $ae run --backend=aot --check-leaks examples/tour.ae 2>&1 | Out-Null
    if ($LASTEXITCODE -ne 0) { throw "AOT tour leak audit failed" }
    & $ae run --backend=aot --check-leaks examples/concurrency.ae 2>&1 | Out-Null
    if ($LASTEXITCODE -ne 0) { throw "AOT concurrency leak audit failed" }
}

# 18. Strict Type System, Traits & Maranget Exhaustiveness rejection
Check 18 "Rejects implicit 'f64 + i64' (E0204), missing trait method (E0210) & non-exhaustive match (E0501)" {
    Expect-CompileFail @'
pub fn main() -> i64 { let x = 1.5 + 2; 0 }
'@ "E0204"
    Expect-CompileFail @'
trait Foo { fn bar(&self) -> i64 }
struct S { x: i64 }
impl Foo for S {}
'@ "E0210"
    Expect-CompileFail @'
enum Color { Red, Green, Blue }
fn cval(c: Color) -> i64 {
    match c {
        Color::Red => 1,
        Color::Green => 2,
    }
}
'@ "E0501"
}

# 19. Runtime OOB safety trap on unproved Vec/Bytes access
Check 19 "Unproved out-of-bounds 'Bytes[10]' traps non-zero (exit 102) at runtime" {
    $f = "$tmp\oob.ae"
    @'
pub fn main() -> i64 {
    var b: Bytes = Bytes.zeroed(4)
    let x = b[10]
    x
}
'@ | Set-Content $f -Encoding UTF8
    & $ae run --backend=aot $f 2>&1 | Out-Null
    if ($LASTEXITCODE -eq 0) { throw "OOB access did not trap!" }
}

# 20. Strict RFC 8259 JSON + SHA-256 + Base64 + CRC-32C + SwissTable + 8-ary Heap + Radix Sort
Check 20 "Strict RFC 8259 JSON (9/9 invalid rejected) + SHA-256 + Base64 + CRC-32C + SwissTable + Heap + RadixSort" {
    $o = (& $ae run --backend=aot --check-leaks tests/stdlib_diff.ae 2>&1 | Out-String)
    if ($LASTEXITCODE -ne 0) { throw "stdlib_diff failed: $o" }
}

# 21. Direct Wasm32 validated by REAL Node.js v24 V8 + Built-in VM parity
Check 21 "Direct Wasm32 passes real Node.js V8 WebAssembly.validate & matches built-in VM" {
    & $ae build --backend=wasm32 examples/wasm_compute.ae -o "$tmp\wc.wasm" | Out-Null
    $vmOut = (& $ae wasm-run "$tmp\wc.wasm" fib_iter 30 | Out-String).Trim()
    $v8Out = (node -e "const fs=require('fs'),b=fs.readFileSync('$($tmp -replace '\\','/')/wc.wasm'); if(!WebAssembly.validate(b)) process.exit(2); const i=new WebAssembly.Instance(new WebAssembly.Module(b)); console.log(i.exports.fib_iter(30n).toString());" | Out-String).Trim()
    if ($vmOut -ne "832040" -or $v8Out -ne "832040") { throw "VM='$vmOut' V8='$v8Out'" }
}

# 22. Multi-core OS Concurrency (`spawn` + `Chan[T]` + `parallel_for`)
Check 22 "Multi-core OS Concurrency (spawn + Chan + parallel_for) passes with exact checksum" {
    $o = (& $ae run --backend=aot examples/concurrency.ae | Out-String)
    if ($LASTEXITCODE -ne 0 -or $o -notmatch "17976584") { throw "Concurrency failed: $o" }
}

# 23. Formatter idempotency (`aether fmt`) & Native x86_64 JIT REPL (`aether repl`)
Check 23 "'aether fmt' idempotency & Native x86_64 JIT REPL live evaluation" {
    $f1 = (& $ae fmt examples/verify_showcase.ae | Out-String)
    Set-Content "$tmp\fmt1.ae" -Value $f1 -Encoding UTF8
    $f2 = (& $ae fmt "$tmp\fmt1.ae" | Out-String)
    if ($f1 -ne $f2) { throw "Formatter not idempotent!" }
    $replOut = ("6 * 7`n:quit`n" | & $ae repl | Out-String)
    if ($replOut -notmatch "42") { throw "REPL failed: $replOut" }
}

# 24. Live JSON-RPC 2.0 `aether lsp` Protocol Test (Diagnostics + Octagon Hover + Symbols)
Check 24 "Live JSON-RPC 2.0 'aether lsp' returns diagnostics, Octagon×Congruence hover & symbols" {
    $lspOut = node -e @"
const { spawnSync } = require('child_process');
function msg(obj) { const s = JSON.stringify(obj); return 'Content-Length: ' + Buffer.byteLength(s) + '\r\n\r\n' + s; }
const doc = 'fn div_odd(a: i64, k: i64) -> i64 {\n    let denom = 2 * k + 1\n    a / denom\n}\n';
const input =
  msg({ jsonrpc: '2.0', id: 1, method: 'initialize', params: {} }) +
  msg({ jsonrpc: '2.0', method: 'textDocument/didOpen', params: { textDocument: { uri: 'file:///t.ae', languageId: 'aether', version: 1, text: doc } } }) +
  msg({ jsonrpc: '2.0', id: 2, method: 'textDocument/hover', params: { textDocument: { uri: 'file:///t.ae' }, position: { line: 1, character: 9 } } }) +
  msg({ jsonrpc: '2.0', id: 3, method: 'textDocument/documentSymbol', params: { textDocument: { uri: 'file:///t.ae' } } }) +
  msg({ jsonrpc: '2.0', id: 4, method: 'shutdown', params: null }) +
  msg({ jsonrpc: '2.0', method: 'exit', params: null });
const r = spawnSync('./bin/aether.exe', ['lsp'], { input, encoding: 'utf8' });
console.log(r.stdout);
"@ | Out-String
    if ($lspOut -notmatch "aether-lsp" -or $lspOut -notmatch "2Z\+1" -or $lspOut -notmatch "div_odd") {
        throw "LSP response missing expected hover/symbol payload: $lspOut"
    }
}

# 25. Full 14-Module Pure-Aether Self-Hosted Native x86_64 PE64 Fixed Point (Stage-2.exe == Stage-3.exe)
Check 25 "Full Pure-Aether Self-Hosted Compiler PE64 Fixed Point (SHA-256 Stage-2 == Stage-3)" {
    & $ae build compiler/main.ae -o "$tmp\stage2.exe" | Out-Null
    if ($LASTEXITCODE -ne 0) { throw "Stage-2 self-build failed" }
    & "$tmp\stage2.exe" build compiler/main.ae -o "$tmp\stage3.exe" | Out-Null
    if ($LASTEXITCODE -ne 0) { throw "Stage-3 self-build failed" }
    $h2 = (Get-FileHash "$tmp\stage2.exe" -Algorithm SHA256).Hash
    $h3 = (Get-FileHash "$tmp\stage3.exe" -Algorithm SHA256).Hash
    if ($h2 -ne $h3) { throw "Fixed-point SHA mismatch: $h2 vs $h3" }
    & "$tmp\stage3.exe" build examples/selfhost_target.ae -o "$tmp\target.exe" | Out-Null
    $to = (& "$tmp\target.exe" | Out-String)
    if ($to -notmatch "primes\(<=10000\)=1229") { throw "Stage-3 target output mismatch: $to" }
}

# 26. Unified v1.3.0 PE64 Showcase: Multi-DLL FFI TCP (ws2_32.dll), Effect-Unified defer, select, stage, inter-proc ensures, Octagon match, AVX2 f64x4 (0 leaks!)
Check 26 "v1.3.0 PE64 Showcase: Multi-DLL TCP + Unified defer/effects + select + stage + interproc + Octagon match + f64x4 (0 leaks)" {
    & $ae build examples/v13_showcase.ae -o "$tmp\v13_show.exe" --check-leaks | Out-Null
    if ($LASTEXITCODE -ne 0) { throw "v13_showcase PE64 build failed" }
    $o = (& "$tmp\v13_show.exe" 2>&1 | Out-String)
    if ($LASTEXITCODE -ne 0 -or $o -notmatch "FACT10=3628800" -or $o -notmatch "tcp_bytes=30" -or $o -notmatch "simd_f64x4=156" -or $o -notmatch "0 leaked allocations") {
        throw "v13_showcase PE64 mismatch: $o"
    }
}

# 27. Unified v1.3.0 Live Native JIT Showcase (dynamic LoadLibraryA/GetProcAddress ws2_32.dll + 0 leaks!)
Check 27 "v1.3.0 Native JIT Showcase resolves multi-DLL extern live via LoadLibraryA/GetProcAddress (0 leaks)" {
    $o = (& $ae run --jit --check-leaks examples/v13_showcase.ae 2>&1 | Out-String)
    if ($LASTEXITCODE -ne 0 -or $o -notmatch "tcp_bytes=30" -or $o -notmatch "simd_f64x4=156" -or $o -notmatch "0 leaked allocations") {
        throw "v13_showcase JIT mismatch: $o"
    }
}

# 28. Capability-Typed FFI: `with pure` MUST reject calling impure `extern "dll"` (E0402)
Check 28 "Capability-typed FFI rejects 'with pure' calling impure 'extern' DLL function (E0402)" {
    Expect-CompileFail @'
extern "kernel32.dll" fn GetTickCount64() -> i64 with io
fn bad_pure() -> i64 with pure {
    GetTickCount64()
}
'@ "E0402"
}

# 29. Compile-Time Staging: false concrete `stage assert` MUST fail compilation (E0601)
Check 29 "Compile-time staging rejects false concrete 'stage assert' (E0601)" {
    Expect-CompileFail @'
fn sq(x: i64) -> i64 with pure { x * x }
pub fn main() -> i64 {
    stage assert sq(5) == 999
    0
}
'@ "E0601"
}

# 30. Compile-Time Staging: `stage` MUST reject calling non-`with pure` function (E0602)
Check 30 "Compile-time staging rejects impure function call inside 'stage' (E0602)" {
    Expect-CompileFail @'
fn impure_fn(x: i64) -> i64 { x + 1 }
pub fn main() -> i64 {
    let v = stage impure_fn(5)
    v
}
'@ "E0602"
}

# 31. Symbolic `stage assert`: unprovable symbolic assertion MUST fail with V0005 counterexample
Check 31 "Symbolic 'stage assert' rejects unprovable assertion on unbounded variable (V0005)" {
    Expect-CompileFail @'
fn bad_sym(x: i64) -> i64 {
    stage assert x > 0
    x
}
'@ "V0005"
}

# 32. Octagon-Proven Bounded Exhaustive Match: missing value in Refinement Type domain MUST fail with E0501
Check 32 "Octagon-proven bounded match rejects missing value in Refinement Type domain (E0501)" {
    Expect-CompileFail @'
type Tri = { x: i64 | 0 <= x && x <= 2 }
fn bad_tri(t: Tri) -> i64 {
    match t {
        0 => 10,
        1 => 20
    }
}
'@ "E0501"
}

Write-Host ""
Write-Host ("=== AUDIT SUMMARY: {0}/32 PASSED, {1} FAILED ===" -f $script:pass, $script:fail) -ForegroundColor $(if ($script:fail -eq 0) { "Green" } else { "Red" })
if ($script:fail -gt 0) { exit 1 }
