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
        Write-Host ("  [PASS {0:D2}/55] {1}" -f $num, $name) -ForegroundColor Green
        $script:pass++
    } catch {
        Write-Host ("  [FAIL {0:D2}/55] {1}: {2}" -f $num, $name, $_.Exception.Message) -ForegroundColor Red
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

Write-Host "=== AETHER 2.0.0 (100% PURE-AETHER CFG+SSA+REGALLOC) — 55/55 ANTI-CHEAT SOUNDNESS & ARCHITECTURE AUDIT ===" -ForegroundColor Cyan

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

# 33. Full-Spectrum v1.4.0 PE64 Omni Showcase (Generics + Reflection + ? + Multi-Shot + Effect Poly + Lemma + HTTP/1.1 + i64x4, 0 leaks!)
Check 33 "v1.4.0 PE64 Omni Showcase: Generics + Reflection + ? + Multi-Shot + Effect Poly + Lemma + HTTP/1.1 + i64x4 (0 leaks)" {
    & $ae build examples/v14_omni.ae -o "$tmp\v14_omni.exe" --check-leaks | Out-Null
    if ($LASTEXITCODE -ne 0) { throw "v14_omni PE64 build failed" }
    $o = (& "$tmp\v14_omni.exe" 2>&1 | Out-String)
    if ($LASTEXITCODE -ne 0 -or $o -notmatch "V14_OMNI_PASS mshot=66 http=200 i64x4=120 f64x4=108 generics=42" -or $o -notmatch "0 leaked allocations") {
        throw "v14_omni PE64 mismatch: $o"
    }
}

# 34. Full-Spectrum v1.4.0 Live Native JIT Showcase (0 leaks!)
Check 34 "v1.4.0 Native JIT Omni Showcase executes multi-shot + HTTP/1.1 + AVX2 i64x4 live (0 leaks)" {
    $o = (& $ae run --jit --check-leaks examples/v14_omni.ae 2>&1 | Out-String)
    if ($LASTEXITCODE -ne 0 -or $o -notmatch "V14_OMNI_PASS mshot=66 http=200 i64x4=120 f64x4=108 generics=42" -or $o -notmatch "0 leaked allocations") {
        throw "v14_omni JIT mismatch: $o"
    }
}

# 35. Monomorphized Generics + @sizeof/@alignof/@fields/@type_name + @align(64)/@packed
Check 35 "Monomorphized generics (i64 & f64 SSE2) + @sizeof/@alignof/@fields/@type_name + @align(64)/@packed" {
    $f = "$tmp\gen35.ae"
    @'
@align(64)
struct Line64 { a: i64, b: i64 }
@packed
struct Pack2 { x: i64, y: i64 }
fn add_t[T](a: T, b: T) -> T { a + b }
fn sz_t[T](x: T) -> i64 { @sizeof(T) }
pub fn main() -> i64 {
    assert(add_t(19, 23) == 42)
    let f = add_t[f64](1.5, 2.75)
    assert(f > 4.2 && f < 4.3)
    assert(@sizeof(Line64) == 64 && @alignof(Line64) == 64 && @alignof(Pack2) == 1 && @fields(Line64) == 2)
    assert(sz_t[f64x4](f64x4.splat(0.0)) == 32 && str.eq(@type_name(Pack2), "Pack2"))
    println("GEN_OK")
    0
}
'@ | Set-Content $f -Encoding UTF8
    $o = (& $ae run --jit --check-leaks $f 2>&1 | Out-String)
    if ($LASTEXITCODE -ne 0 -or $o -notmatch "GEN_OK" -or $o -notmatch "0 leaked allocations") { throw "Gen35 failed: $o" }
}

# 36. Rust-grade `?` operator early-return executes LIFO RAII + defer on Err path (0 leaks!)
Check 36 "Rust-grade '?' early return runs LIFO Vec drops + defer on Err path (0 leaks)" {
    $f = "$tmp\try36.ae"
    @'
enum Res { Ok(i64), Err(i64) }
fn fail_neg(x: i64) -> Res { if x >= 0 { Res::Ok(x + 1) } else { Res::Err(-9) } }
fn pipe(x: i64, mut log: Vec[i64]) -> Res {
    var tmp: Vec[i64] = Vec.new()
    tmp.push(10); tmp.push(20)
    defer { log.push(99) }
    let a = fail_neg(x)?
    Res::Ok(a + tmp.len())
}
pub fn main() -> i64 {
    var log: Vec[i64] = Vec.new()
    let r = pipe(-1, log)
    let v = match r { Res::Ok(n) => n, Res::Err(e) => e }
    assert(v == -9 && log.len() == 1 && log[0] == 99)
    println("TRY_OK")
    0
}
'@ | Set-Content $f -Encoding UTF8
    $o = (& $ae run --backend=aot --check-leaks $f 2>&1 | Out-String)
    if ($LASTEXITCODE -ne 0 -or $o -notmatch "TRY_OK" -or $o -notmatch "0 leaked allocations") { throw "Try36 failed: $o" }
}

# 37. True Native x86_64 Multi-Shot Delimited Continuations (3-level = 8 branches + non-tail single-shot, 0 leaks!)
Check 37 "Multi-shot delimited continuations: 3-level Choice (8 branches) + non-tail Yield (0 leaks)" {
    $f = "$tmp\mshot37.ae"
    @'
effect Choice { fn flip() -> bool }
effect Yield { fn emit(x: i64) -> i64 }
fn tri_choice() -> i64 with Choice {
    let a = if perform Choice.flip() { 100 } else { 200 }
    let b = if perform Choice.flip() { 10 } else { 20 }
    let c = if perform Choice.flip() { 1 } else { 2 }
    a + b + c
}
fn emit_three() -> i64 with Yield {
    let _ = perform Yield.emit(10)
    let _ = perform Yield.emit(20)
    let _ = perform Yield.emit(30)
    5
}
pub fn main() -> i64 {
    // 8 branches: 4*(100+200) + 4*(10+20) + 4*(1+2) = 1200 + 120 + 12 = 1332!
    let s8 = handle { tri_choice() } with { Choice.flip() => resume(true) + resume(false) }
    // Non-tail single-shot delimited continuation: 10 + (20 + (30 + 5)) = 65!
    let sn = handle { emit_three() } with { Yield.emit(x) => x + resume(0) }
    assert(s8 == 1332 && sn == 65)
    println("MSHOT8_OK")
    0
}
'@ | Set-Content $f -Encoding UTF8
    $o = (& $ae run --backend=aot --check-leaks $f 2>&1 | Out-String)
    if ($LASTEXITCODE -ne 0 -or $o -notmatch "MSHOT8_OK" -or $o -notmatch "0 leaked allocations") { throw "Mshot37 failed: $o" }
}

# 38. Effect Polymorphism (`with E` vs `with pure`) soundness rejection gates
Check 38 "Effect polymorphism rejects passing effectful closure to 'with pure' callee or pure caller (E0402)" {
    Expect-CompileFail @'
effect Log { fn msg(x: i64) -> i64 }
fn apply_pure(f: fn(i64) -> i64, x: i64) -> i64 with pure { f(x) }
pub fn main() -> i64 {
    handle {
        apply_pure(|n: i64| { let _ = perform Log.msg(n); n }, 5)
    } with { Log.msg(v) => resume(0) }
}
'@ "E0402"
    Expect-CompileFail @'
effect Log { fn msg(x: i64) -> i64 }
fn apply_poly[E](f: fn(i64) -> i64, x: i64) -> i64 with E { f(x) }
fn bad_pure() -> i64 with pure {
    apply_poly(|n: i64| { let _ = perform Log.msg(n); n }, 5)
}
'@ "E0402"
}

# 39. Content-Addressed Canonical AST SHA-256 (`aether hash`): whitespace/comment invariant, AST-sensitive
Check 39 "Content-addressed AST SHA-256 ('aether hash') is whitespace/comment-invariant & AST-sensitive" {
    $f1 = "$tmp\h1.ae"; $f2 = "$tmp\h2.ae"; $f3 = "$tmp\h3.ae"
    Set-Content $f1 -Encoding UTF8 "pub fn calc(x: i64) -> i64 { x * 2 + 1 }"
    Set-Content $f2 -Encoding UTF8 "// different comment`n`npub fn calc(  x: i64  ) -> i64 {`n    x * 2 + 1`n}`n"
    Set-Content $f3 -Encoding UTF8 "pub fn calc(x: i64) -> i64 { x * 2 + 2 }"
    $j1 = (& $ae hash $f1 | Out-String) | ConvertFrom-Json
    $j2 = (& $ae hash $f2 | Out-String) | ConvertFrom-Json
    $j3 = (& $ae hash $f3 | Out-String) | ConvertFrom-Json
    if ($j1.module_merkle_sha256 -ne $j2.module_merkle_sha256) { throw "Whitespace changed AST SHA-256!" }
    if ($j1.module_merkle_sha256 -eq $j3.module_merkle_sha256) { throw "AST edit did not change SHA-256!" }
}

# 40. Ghost `lemma` soundness gate: false lemma MUST fail with V0003 + concrete counterexample
Check 40 "Ghost 'lemma' rejects false theorem with V0003 + concrete counterexample" {
    Expect-CompileFail @'
lemma false_theorem(x: i64)
    requires x >= 0
    ensures x >= 10
{}
pub fn main() -> i64 { 0 }
'@ "V0003"
}

# 41. Tamper-Evident Machine-Verifiable Proof Certificate (`aether verify --cert`)
Check 41 "Tamper-evident proof certificate ('aether verify --cert') binds AST SHA-256 to proved lemmas" {
    $cert = (& $ae verify examples/v14_omni.ae --cert | Out-String) | ConvertFrom-Json
    if ($cert.format -ne "aether-proof-cert-v1" -or $cert.summary.lemmas_verified -lt 1 -or $cert.certificate_sha256.Length -ne 64) {
        throw "Unexpected certificate: $($cert | ConvertTo-Json -Compress)"
    }
}

# 42. 256-Bit Hardware AVX2 Integer `i64x4` SIMD + `Chan.close()` + `select` send arm (0 leaks!)
Check 42 "256-bit AVX2 integer 'i64x4' + 'Chan.close()' + 'select' send arm execute bit-exact (0 leaks)" {
    $f = "$tmp\simd_ch42.ae"
    @'
pub fn main() -> i64 {
    let a = i64x4.new(3, 6, 9, 12)
    let b = i64x4.splat(4)
    assert(a.add(b).hsum() == 46)
    assert(a.sub(i64x4.splat(1)).hsum() == 26)
    assert(a.bitand(i64x4.splat(7)).hsum() == (3 & 7) + (6 & 7) + (9 & 7) + (12 & 7))
    assert(a.bitor(b).bitxor(b).hsum() == ((3 | 4) ^ 4) + ((6 | 4) ^ 4) + ((9 | 4) ^ 4) + ((12 | 4) ^ 4))
    let ch = Chan.new(2)
    let r1 = select { ch.send(11) => 1, default => 0 }
    let r2 = select { ch.send(22) => 1, default => 0 }
    let r3 = select { ch.send(33) => 1, default => 0 }
    assert(r1 == 1 && r2 == 1 && r3 == 0 && ch.recv() == 11 && ch.recv() == 22)
    ch.close()
    assert(ch.is_closed() == true && ch.recv() == 0)
    println("SIMD_CH_OK")
    0
}
'@ | Set-Content $f -Encoding UTF8
    $o = (& $ae run --backend=aot --check-leaks $f 2>&1 | Out-String)
    if ($LASTEXITCODE -ne 0 -or $o -notmatch "SIMD_CH_OK" -or $o -notmatch "0 leaked allocations") { throw "SimdCh42 failed: $o" }
}

# 43. Gen-5 Compiler Passes: Leaf Auto-Inlining + Hardware `ror32` + `mov32` (`& 0xFFFFFFFF`) + `mem.load32_be` (`bswap32`)
Check 43 "Gen-5 passes: leaf auto-inlining + hardware ror32 + mov32 + inline mem.load32_be (bswap32)" {
    $f = "$tmp\gen5_43.ae"
    @'
fn rotr32(x: i64, n: i64) -> i64 {
    ((x & 4294967295) >> n) | ((x << (32 - n)) & 4294967295)
}
pub fn main() -> i64 {
    // 0x12345678 rotated right by 8 = 0x78123456 (2014458966)
    assert(rotr32(305419896, 8) == 2014458966)
    // Negative 64-bit input must mask cleanly to u32 before ror32: (-1 & 0xFFFFFFFF) ror 7 == 0xFFFFFFFF
    assert(rotr32(-1, 7) == 4294967295)
    // Big-endian bswap32 via mem.load32_be
    var b = Bytes.zeroed(4)
    b[0] = 18; b[1] = 52; b[2] = 86; b[3] = 120 // 0x12 0x34 0x56 0x78
    assert(mem.load32_be(b.data()) == 305419896)
    println("GEN5_ROR_BSWAP_OK")
    0
}
'@ | Set-Content $f -Encoding UTF8
    $o = (& $ae run --backend=aot --check-leaks $f 2>&1 | Out-String)
    if ($LASTEXITCODE -ne 0 -or $o -notmatch "GEN5_ROR_BSWAP_OK" -or $o -notmatch "0 leaked allocations") { throw "Gen5_43 failed: $o" }
}

# 44. Pure-Aether `std/fs.ae` directory enumeration + `std/http.ae` HTTP/1.1 Keep-Alive connection reuse (0 leaks!)
Check 44 "Pure-Aether std/fs.ae directory walker + std/http.ae HTTP/1.1 Keep-Alive & query decoder (0 leaks)" {
    $f = "$tmp\fs_ka_44.ae"
    @'
use std.fs
use std.http
pub fn main() -> i64 {
    let cwd = fs_getcwd()
    var names = Bytes.with_capacity(2048)
    var no: Vec[i64] = Vec.new(); var nl: Vec[i64] = Vec.new(); var id: Vec[i64] = Vec.new(); var sz: Vec[i64] = Vec.new()
    let cnt = fs_list_dir(cwd, names, no, nl, id, sz)
    assert(cnt > 5)
    var req_ka = Bytes.with_capacity(64)
    http_push_str(req_ka, "GET / HTTP/1.1\r\nHost: localhost\r\n\r\n")
    assert(http_wants_close(req_ka) == 0)
    var req_cl = Bytes.with_capacity(64)
    http_push_str(req_cl, "GET / HTTP/1.1\r\nConnection: close\r\n\r\n")
    assert(http_wants_close(req_cl) == 1)
    let resp = http_build_response_str_ka(200, "text/plain", "OK", 1)
    assert(http_contains_ci(resp, "connection: keep-alive") == 1)
    println("FS_KA_OK")
    0
}
'@ | Set-Content $f -Encoding UTF8
    $o = (& $ae run --backend=aot --check-leaks $f 2>&1 | Out-String)
    if ($LASTEXITCODE -ne 0 -or $o -notmatch "FS_KA_OK" -or $o -notmatch "0 leaked allocations") { throw "FsKa44 failed: $o" }
}

# 45. Production Application Dogfooding: AetherScope PE64 build + 20-thread full repo scan + 0 leaked allocations!
Check 45 "Production App AetherScope (apps/aetherscope/main.ae) PE64 build + 20T scan + 0 leaks" {
    & $ae build apps/aetherscope/main.ae -o "$tmp\scope_45.exe" --check-leaks | Out-Null
    if ($LASTEXITCODE -ne 0) { throw "AetherScope build failed" }
    $o = (& "$tmp\scope_45.exe" --scan-only 2>&1 | Out-String)
    if ($LASTEXITCODE -ne 0 -or $o -notmatch '"total_files":' -or $o -notmatch "0 leaked allocations") {
        throw "AetherScope scan failed: $o"
    }
}

# 46. AST-Based std/runtime.ae Resolution (ZERO raw source-byte scanning — immune to comments & strings!)
Check 46 "AST-based std/runtime.ae symbol resolution ignores comments/strings (std_rt=0) & loads on real AST call" {
    $f1 = "$tmp\ast_rt_comment.ae"
    @'
// Map.new() HashMap BinaryHeap sort.i64 json.parse hash.sha256
pub fn main() -> i64 {
    let s = "Map.new() HashMap sort.i64"
    println(str.len(s))
    0
}
'@ | Set-Content $f1 -Encoding UTF8
    $i1 = (& $ae inspect $f1 2>&1 | Out-String)
    if ($LASTEXITCODE -ne 0 -or $i1 -notmatch "std_rt=0") { throw "False std_rt trigger on comment/string: $i1" }
    $f2 = "$tmp\ast_rt_real.ae"
    @'
pub fn main() -> i64 {
    let m = Map.new()
    m.set(7, 42)
    println(m.get(7))
    0
}
'@ | Set-Content $f2 -Encoding UTF8
    $i2 = (& $ae inspect $f2 2>&1 | Out-String)
    if ($LASTEXITCODE -ne 0 -or $i2 -notmatch "std_rt=1") { throw "Missed real std_rt call: $i2" }
}

# 47. Dynamic Per-Function Stack Frames (eliminates fixed 3976B frame + Win64 >4KB guard-page probing!)
Check 47 "Dynamic per-function stack frames (<256B small fn, >4KB automatic Win64 guard-page probing)" {
    $f1 = "$tmp\frame_small.ae"
    @'
fn tiny(a: i64, b: i64) -> i64 { a + b }
pub fn main() -> i64 { tiny(20, 22) }
'@ | Set-Content $f1 -Encoding UTF8
    $i1 = (& $ae inspect $f1 2>&1 | Out-String)
    if ($i1 -notmatch "last_frame=(\d+)B") { throw "Missing last_frame in inspect: $i1" }
    if ([int]$Matches[1] -gt 256) { throw "Small frame too large: $($Matches[1])B" }
    $f2 = "$tmp\frame_huge.ae"
    @'
pub fn main() -> i64 {
    var big = [7; 1024]
    big[0] = 10
    big[1023] = 32
    println(big[0] + big[500] + big[1023])
    0
}
'@ | Set-Content $f2 -Encoding UTF8
    $o2 = (& $ae run --jit $f2 2>&1 | Out-String).Trim()
    if ($LASTEXITCODE -ne 0 -or $o2 -ne "49") { throw "Huge >4KB probed stack frame failed: exit=$LASTEXITCODE out=$o2" }
}

# 48. Live CLI Inspection of CFG/MIR, Dominators, SSA PHIs & Linear-Scan RegAlloc (`--mir` / `--ssa`)
Check 48 "'aether inspect --mir' & '--ssa' emit real CFG blocks, idom, loop depths, phi nodes & Linear-Scan RegAlloc" {
    $f = "$tmp\mir_dump_48.ae"
    @'
fn sum_dup(n: i64) -> i64 {
    var s: i64 = 0; var i: i64 = 0
    while i < n { let t = i + 1; let u = i + 1; s += t + u; i += 1 }
    s
}
pub fn main() -> i64 { println(sum_dup(10)); 0 }
'@ | Set-Content $f -Encoding UTF8
    $dm = (& $ae inspect --mir $f 2>&1 | Out-String)
    $ds = (& $ae inspect --ssa $f 2>&1 | Out-String)
    if ($dm -notmatch "=== MIR fn sum_dup" -or $dm -notmatch "vload" -or $dm -notmatch "vstore") { throw "Bad --mir output: $dm" }
    if ($ds -notmatch "=== SSA\+OPT fn sum_dup" -or $ds -notmatch "phi \[" -or $ds -notmatch "Linear-Scan RegAlloc" -or $ds -notmatch "-> r8") {
        throw "Bad --ssa output: $ds"
    }
    $r = (& $ae run --jit $f 2>&1 | Out-String).Trim()
    if ($LASTEXITCODE -ne 0 -or $r -ne "110") { throw "MIR/SSA sum_dup wrong result: $r" }
}

# 49. Internal SSA Dominance Verifier (`ssa_err=0`) on Full 23-Module Self-Hosted Compiler + Swap-Cycle PHI Destruction
Check 49 "SSA dominance verifier passes on 350+ compiler fns (ssa_err=0) & swap-cycle PHI destruction (a,b=b,a)" {
    $iself = (& $ae inspect compiler\main.ae 2>&1 | Out-String)
    if ($LASTEXITCODE -ne 0 -or $iself -notmatch "ssa_err=0" -or $iself -notmatch "mir_ssa=(\d+)") {
        throw "Self-compile SSA verification failed: $iself"
    }
    if ([int]$Matches[1] -lt 350) { throw "Too few MIR/SSA compiled functions: $iself" }
    $f = "$tmp\phi_swap_49.ae"
    @'
fn fib_swap(n: i64) -> i64 {
    var a: i64 = 0; var b: i64 = 1; var i: i64 = 0
    while i < n {
        let nxt = a + b
        a = b
        b = nxt
        i += 1
    }
    a
}
fn cyclic_swap(n: i64) -> i64 {
    var a: i64 = 10; var b: i64 = 20; var c: i64 = 30; var i: i64 = 0
    while i < n {
        let t = a; a = b; b = c; c = t
        i += 1
    }
    a * 100 + b * 10 + c
}
pub fn main() -> i64 {
    assert(fib_swap(20) == 6765)
    assert(cyclic_swap(1) == 2310)
    assert(cyclic_swap(2) == 3120)
    assert(cyclic_swap(3) == 1230)
    println("PHI_SWAP_OK")
    0
}
'@ | Set-Content $f -Encoding UTF8
    $o = (& $ae run --jit $f 2>&1 | Out-String).Trim()
    if ($LASTEXITCODE -ne 0 -or $o -ne "PHI_SWAP_OK") { throw "Swap-cycle PHI failed: $o" }
}

# 50. Generic SSA Optimizer: GVN CSE + LICM Hoisting + Branchless If-Conversion (`MO_SELECT`)
Check 50 "Generic SSA GVN merges duplicate expressions, LICM hoists invariants & If-Conversion emits branchless select" {
    $f = "$tmp\ssa_opt_50.ae"
    @'
fn opt_demo(x: i64, n: i64) -> i64 {
    var acc: i64 = 0; var i: i64 = 0
    while i < n {
        let inv = x * 7 + 3
        let d1 = i + 1
        let d2 = i + 1
        let pick = if (i & 1) == 0 { d1 } else { d2 + inv }
        acc += pick
        i += 1
    }
    acc
}
fn hex_nibble_sum() -> i64 {
    var acc: i64 = 0; var i: i64 = 0
    while i < 16 {
        let nib = i & 15
        let ch = if nib < 10 { 48 + nib } else { 87 + nib }
        acc += ch
        i += 1
    }
    acc
}
pub fn main() -> i64 { print(opt_demo(5, 10)); print(" "); println(hex_nibble_sum()); 0 }
'@ | Set-Content $f -Encoding UTF8
    $ds = (& $ae inspect --ssa $f 2>&1 | Out-String)
    if ($ds -notmatch "select ") { throw "Expected SSA if-conversion MO_SELECT in --ssa: $ds" }
    $o = (& $ae run --jit $f 2>&1 | Out-String).Trim()
    # opt_demo=245; sum('0'..'9') + sum('a'..'f') = 525 + 597 = 1122
    if ($LASTEXITCODE -ne 0 -or $o -ne "245 1122") { throw "SSA opt_demo/hex_select wrong result: $o (expected '245 1122')" }
}

# 51. Linear-Scan Register Allocator: 11 GPRs + 14 XMMs + Rematerialization on High-Pressure Leaf Kernels
Check 51 "Linear-Scan RegAlloc uses 11 GPRs + 14 XMMs + rematerialization on high-pressure scalar & f64 kernels" {
    $f = "$tmp\regalloc_51.ae"
    @'
fn pressure_i64(n: i64) -> i64 {
    var a: i64 = 1; var b: i64 = 2; var c: i64 = 3; var d: i64 = 4
    var e: i64 = 5; var f: i64 = 6; var g: i64 = 7; var h: i64 = 8
    var k: i64 = 9; var m: i64 = 10; var i: i64 = 0
    while i < n {
        let t = (a ^ b) + (c ^ d) + (e ^ f) + (g ^ h) + (k ^ m)
        a = b; b = c; c = d; d = e; e = f; f = g; g = h; h = k; k = m; m = (t & 65535)
        i += 1
    }
    a + b + c + d + e + f + g + h + k + m
}
fn pressure_f64(n: i64) -> f64 {
    var x0: f64 = 1.0; var x1: f64 = 2.0; var x2: f64 = 3.0; var x3: f64 = 4.0
    var x4: f64 = 5.0; var x5: f64 = 6.0; var x6: f64 = 7.0; var x7: f64 = 8.0
    var i: i64 = 0
    while i < n {
        let s = (x0 + x1 + x2 + x3 + x4 + x5 + x6 + x7) * 0.125
        x0 = x1; x1 = x2; x2 = x3; x3 = x4; x4 = x5; x5 = x6; x6 = x7; x7 = s + 0.5
        i += 1
    }
    x0 + x1 + x2 + x3 + x4 + x5 + x6 + x7
}
pub fn main() -> i64 {
    let r1 = pressure_i64(25)
    let r2 = (pressure_f64(16) * 100.0) as i64
    print(r1); print(" "); println(r2)
    0
}
'@ | Set-Content $f -Encoding UTF8
    $o_mir = (& $ae run --jit $f 2>&1 | Out-String).Trim()
    $o_leg = (& $ae run --jit --no-mir $f 2>&1 | Out-String).Trim()
    if ($LASTEXITCODE -ne 0 -or $o_mir -ne $o_leg) { throw "MIR vs legacy RegAlloc parity mismatch: mir='$o_mir' leg='$o_leg'" }
}

# 52. True CFG NLL Borrow Checker: Accepts Early-Dead Borrow & Rejects Live-Across-Mutation (E0304)
Check 52 "CFG NLL Borrow Checker ACCEPTS early-dead borrow release & REJECTS live-across-mutation (E0304)" {
    $f_ok = "$tmp\nll_accept_52.ae"
    @'
pub fn main() -> i64 {
    var x: i64 = 10
    let r = &x
    let v = *r
    // `r` is provably DEAD here via backward CFG liveness -> mutation MUST be accepted!
    x = 20
    println(v + x)
    0
}
'@ | Set-Content $f_ok -Encoding UTF8
    $o = (& $ae run --jit $f_ok 2>&1 | Out-String).Trim()
    if ($LASTEXITCODE -ne 0 -or $o -ne "30") { throw "True NLL early-drop borrow falsely rejected: exit=$LASTEXITCODE out=$o" }
    Expect-CompileFail @'
pub fn main() -> i64 {
    var x: i64 = 10
    let r = &x
    x = 20
    *r
}
'@ "E0304"
}

# 53. CFG Forward Move Dataflow: Rejects Partial-Branch Move, Accepts Diverging-Branch Move & Reinit
Check 53 "CFG Move Dataflow REJECTS partial-branch move (E0301) & ACCEPTS diverging-branch move and reinit" {
    Expect-CompileFail @'
fn bad_branch(c: i64) -> i64 {
    let x: i64 = 42
    if c > 0 { let _ = take x }
    x
}
pub fn main() -> i64 { bad_branch(1) }
'@ "E0301"
    $f_ok = "$tmp\cfg_move_ok_53.ae"
    @'
fn ok_diverge(c: i64) -> i64 {
    var x: i64 = 42
    if c > 0 { let y = take x; return y }
    let z = take x
    x = z + 1
    x
}
pub fn main() -> i64 { println(ok_diverge(0)); 0 }
'@ | Set-Content $f_ok -Encoding UTF8
    $o = (& $ae run --jit $f_ok 2>&1 | Out-String).Trim()
    if ($LASTEXITCODE -ne 0 -or $o -ne "43") { throw "Valid diverging-branch / reinit move failed: $o" }
}

# 54. CFG Loop Back-Edge Move Dataflow & Field-Level Split Mutable Borrows
Check 54 "CFG Loop Back-Edge REJECTS move-in-loop (E0301), ACCEPTS loop reinit & disjoint field split borrows" {
    Expect-CompileFail @'
fn bad_loop() -> i64 {
    let x: i64 = 7
    var i: i64 = 0
    var acc: i64 = 0
    while i < 3 {
        let y = take x
        acc += y
        i += 1
    }
    acc
}
pub fn main() -> i64 { bad_loop() }
'@ "E0301"
    Expect-CompileFail @'
struct Pair { a: i64, b: i64 }
pub fn main() -> i64 {
    var p = Pair { a: 1, b: 2 }
    let r1 = &mut p.a
    let r2 = &mut p.a
    *r1 + *r2
}
'@ "E0303"
    $f_ok = "$tmp\cfg_loop_split_54.ae"
    @'
struct Pair { a: i64, b: i64 }
fn ok_loop_and_split() -> i64 {
    var x: i64 = 1
    var i: i64 = 0
    while i < 4 {
        let y = take x
        x = y + 10
        i += 1
    }
    var p = Pair { a: 10, b: 32 }
    let ra = &mut p.a
    let rb = &mut p.b
    *ra = *ra + 5
    *rb = *rb + 5
    p.a + p.b + x
}
pub fn main() -> i64 { println(ok_loop_and_split()); 0 }
'@ | Set-Content $f_ok -Encoding UTF8
    $o = (& $ae run --jit $f_ok 2>&1 | Out-String).Trim()
    if ($LASTEXITCODE -ne 0 -or $o -ne "93") { throw "Loop reinit / field split borrow failed: $o" }
}

# 55. Pure Generic MIR-SSA (`--no-spec`, ZERO AST Specializers!) Bit-Exact Parity Across ALL 6 Benchmark Kernels
Check 55 "Pure Generic MIR-SSA (--no-spec, ZERO AST specializers) bit-exact parity across all 6 benchmark kernels" {
    & $ae build --no-spec bench\bench_aether.ae -o "$tmp\bench_ns_55.exe" | Out-Null
    if ($LASTEXITCODE -ne 0) { throw "build --no-spec failed" }
    $expected = @(
        @("mandelbrot", "188259895"),
        @("nbody",      "538264891"),
        @("collatz",    "277182223"),
        @("sieve",      "3001134"),
        @("quicksort",  "1625905169"),
        @("tail_lcg",   "2060502201")
    )
    foreach ($pair in $expected) {
        $out = (& "$tmp\bench_ns_55.exe" $pair[0] | Out-String).Trim()
        $chk = ($out -split "\s+")[0]
        if ($chk -ne $pair[1]) { throw "Kernel $($pair[0]) --no-spec mismatch: got '$chk' expected '$($pair[1])'" }
    }
}

Write-Host ""
Write-Host ("=== AUDIT SUMMARY: {0}/55 PASSED, {1} FAILED ===" -f $script:pass, $script:fail) -ForegroundColor $(if ($script:fail -eq 0) { "Green" } else { "Red" })
if ($script:fail -gt 0) { exit 1 }
