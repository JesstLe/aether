<div align="center">

# Aether (`v1.4.1`, `.ae`)

**一门 100% 纯自举、零外部依赖、集众家之所长的全谱系原生系统编程语言。**

*全部 18 个编译器模块、寄存器分配 x86_64+AVX2+FMA3（`f64x4` + `i64x4` + 叶子自动内联 + 硬件 `ror32`/`mov32`/`bswap32`）原生代码生成器、多 DLL PE64/ELF64 链接器、进程内原生 JIT、Win32 多线程运行时、WebAssembly 1.0 直出编译器与 Spec VM、真正单态化泛型与编译期反射（`@sizeof`/`@alignof`/`@fields`/`@type_name`）、显式内存布局（`@repr(C)`/`@packed`/`@align`）、Rust 级 `?` 错误传播、纯度融合编译期求值（`stage`）、跨过程 `Octagon × 同余` 静态验证器 + 零开销幽灵定理 `lemma` 与防篡改 `--cert` 证明证书、NLL 借用检查器、真原生 x86_64 多次恢复定界续体 + 效应多态（`with E`）+ 统一 `defer`、`Chan.close()` + 双向 `select`、内容寻址规范 AST SHA-256（`aether hash`）、JSON-RPC 2.0 LSP、格式化器、REPL、飞轮驱动、纯 Aether 标准库（含 `std/fs.ae` + `std/net.ae` + Keep-Alive `std/http.ae`）以及真实多核生产应用 [`AetherScope`](apps/aetherscope/) 均由 **100% 纯 Aether 实现（核心 `16,973` LOC + `AetherScope` `1,149` LOC）** —— **零 Rust、零 C/C++、零 MSVC、零 Clang、零 LLVM、零外部链接器**。*

<p>
  <a href="README.md">English</a> ·
  <a href="README_CN.md"><strong>简体中文</strong></a> ·
  <a href="docs/COMPARISON.md"><strong>全面对比（C/Rust/Go/Zig &amp; Rattle/Blood/Ichor）</strong></a> ·
  <a href="docs/SPEC.md">语言规范</a> ·
  <a href="docs/flywheel/HISTORY.md">飞轮演进记录</a> ·
  <a href="tests/audit_25.ps1">45/45 反作弊审计</a>
</p>

<p>
  <img src="https://img.shields.io/badge/version-v1.4.1%20(SemVer%20x.x.x)-3b82f6?style=flat-square" alt="Version v1.4.1" />
  <img src="https://img.shields.io/badge/implementation-100%25%20Pure%20Aether%20(16%2C973%20LOC)-0ea5e9?style=flat-square" alt="100% Pure Aether" />
  <img src="https://img.shields.io/badge/dependencies-ZERO%20Rust%20%7C%20C%20%7C%20LLVM%20%7C%20Linker-10b981?style=flat-square" alt="Zero Dependencies" />
  <img src="https://img.shields.io/badge/self--host-SHA--256%20Bit--Exact%20Fixed%20Point-8b5cf6?style=flat-square" alt="Fixed Point" />
  <img src="https://img.shields.io/badge/audit-45%2F45%20PASSED-22c55e?style=flat-square" alt="45/45 Audit" />
  <img src="https://img.shields.io/badge/license-MIT-f59e0b?style=flat-square" alt="MIT License" />
</p>

</div>

---

## 核心实测指标

| 维度 | 实测结果 | 说明 |
|---|---|---|
| **纯自举规模** | **`16,973` LOC 核心**（`+1,149` LOC `AetherScope`） | 18 个编译器模块（`15,529` LOC）+ 6 个标准库含 `std/fs.ae`、`std/net.ae`、`std/http.ae`（`1,349` LOC）+ `tools/flywheel.ae`（`95` LOC） |
| **全量自编译** | **`174 ms` → `911,360` 字节** | 较 `v1.0.0`（`863 ms`）**提速 `5.0×`**；直出独立 Win64 PE32+（`890 KB`） |
| **自举不动点** | **`SHA-256(Stage-2) == SHA-256(Stage-3)`** | `B19E35F7CFA0D6104331CC5331D3947003EB1A0D0E3AEEC113B60D0175AEDA05` |
| **编译速度（基准 / 实战应用）** | **`26.07 ms` / `32.98 ms`** | 比 `rustc` 快 **11.0×–32.2×**、比 Go 快 **14.3×–60.2×**、比 MSVC `cl` 快 **63.7×** |
| **单核原生几何平均** | **`1.30×` Rust `-O3` · `1.77×` C · `1.95×` Go** | **零 LLVM 全面领先：正面反超 Rust 1.98 `-O3`、MSVC C `/O2` 与 Go 1.26！**（6/6 逐位一致） |
| **真实全栈应用 `AetherScope`** | **`#1` HTTP Keep-Alive（`2,469 req/s`）· `143 KB` · `16.88 ms` 扫描** | HTTP Keep-Alive 与冷启动首 200（`34.1 ms`）力压 Go / Node / Rust `-O3`；Gen-5 扫描提速 **`4.02×`**！ |
| **反作弊架构安全审计** | **`45/45 PASSED, 0 FAILED`** | 全面覆盖 Gen-5 `ror32`/`bswap32`/内联、`std/fs.ae`、Keep-Alive HTTP/1.1、`AetherScope` PE64、泛型、多恢复效应、幽灵定理等 |
| **内存安全与泄漏** | **`0` 泄漏分配** | 原子 `lock xadd` `--check-leaks` 实测覆盖 JIT、PE64、多恢复纤程续体、`?`+`defer`、24 线程 HTTP/1.1 与 20 线程 |

---

## 纯 Aether 直出 Wasm32 实时交互展示

[`site/app.ae`](site/app.ae) + [`std/ui.ae`](std/ui.ae) 由纯 Aether 编译器直接编译为 [`site/aether_site.wasm`](site/aether_site.wasm)（零 `wasm-ld`，`.wasm` 内含 **0 个 HTML 标签**），已通过 Node.js v24 V8 `WebAssembly.validate == true` 与浏览器实测（0 控制台报错）：

<p align="center">
  <img src="docs/assets/wasm32-showcase.png" alt="Aether 纯 Aether Wasm32 实时声明式 UI 与 Mandelbrot 分形渲染" width="760" />
</p>

---

## 快速上手（零外部依赖，开箱即用）

[`bin/aether.exe`](bin/aether.exe) 是经过三阶段自举不动点验证的纯 Aether 原生编译器（Windows x86_64，仅依赖系统自带的 `kernel32.dll`，无需安装 Rust、C 编译器、MSVC、Clang、LLVM 或任何链接器）。

### 1. 一键运行纯 Aether 自优化飞轮并验证 SHA-256 逐位不动点

```powershell
# 运行 100% 纯 Aether 飞轮驱动（三阶段自举 + 纯 Aether SHA-256 校验 + 全套自基准！）
.\bin\aether.exe build tools\flywheel.ae -o build\flywheel.exe
.\build\flywheel.exe

# 或手动分步验证：
mkdir build -Force | Out-Null
.\bin\aether.exe build --profile compiler\main.ae -o build\aether_s1.exe
.\build\aether_s1.exe build --profile compiler\main.ae -o build\aether_s2.exe
.\build\aether_s2.exe build --profile compiler\main.ae -o build\aether_s3.exe

(Get-FileHash build\aether_s2.exe -Algorithm SHA256).Hash
(Get-FileHash build\aether_s3.exe -Algorithm SHA256).Hash
# Stage-2 与 Stage-3 逐字节完全一致（v1.4.1）：
# B19E35F7CFA0D6104331CC5331D3947003EB1A0D0E3AEEC113B60D0175AEDA05
```

### 2. 常用命令与实战应用 `AetherScope`

```powershell
# 编译并运行纯 Aether 生产应用 AetherScope（20 线程全仓分析 + 24 线程 Keep-Alive HTTP/1.1 面板，143 KB，0 泄漏！）
.\bin\aether.exe build apps\aetherscope\main.ae -o bin\aetherscope.exe
.\bin\aetherscope.exe --dir . --port 8780
# 一键复现 4 语言实战应用横向基准（Aether 1.4.1 vs Rust 1.98 -O3 vs Go 1.26 vs Node.js v24）：
pwsh -NoProfile -ExecutionPolicy Bypass -File bench\app_bench\run_app_bench.ps1

# 运行 v1.4.x 全谱系全景展示（泛型+反射+?+多次恢复效应+效应多态+幽灵lemma+双向select+HTTP/1.1+AVX2 i64x4！）
.\bin\aether.exe run --jit --check-leaks examples\v14_omni.ae

# 导出绑定 AST SHA-256 与幽灵定理证明的防篡改证明证书
.\bin\aether.exe verify examples\v14_omni.ae --cert

# 计算忽略空白与注释的内容寻址规范 AST SHA-256 与模块 Merkle 哈希
.\bin\aether.exe hash examples\v14_omni.ae

# 零外部依赖直接生成独立 Windows PE64 .exe
.\bin\aether.exe build examples\v14_omni.ae -o build\omni.exe --check-leaks
.\build\omni.exe

# 原生 Win32 20 线程并发示例（spawn + Chan[T] + select + parallel_for，0 泄漏）
.\bin\aether.exe build examples\concurrency.ae -o build\conc.exe --check-leaks
.\build\conc.exe

# 在 Windows 上零依赖交叉编译独立 Linux x86_64 ELF64 或 WebAssembly 1.0
.\bin\aether.exe build --backend=elf64 examples\tour.ae -o build\tour_linux
.\bin\aether.exe build --backend=wasm32 examples\wasm_compute.ae -o build\compute.wasm
.\bin\aether.exe wasm-run build\compute.wasm fib 20

# 内联单元测试、格式化、反汇编检查、原生 JIT REPL、JSON-RPC 2.0 LSP
.\bin\aether.exe test examples\unit_tests.ae
.\bin\aether.exe fmt examples\tour.ae
.\bin\aether.exe inspect --x64 examples\tour.ae
.\bin\aether.exe repl
.\bin\aether.exe lsp

# 运行完整 45/45 反作弊安全、Gen-5 优化器、生产应用与自举审计
pwsh -NoProfile -ExecutionPolicy Bypass -File tests\audit_25.ps1
```

---

## 核心语言特性（`v1.4.0` 全谱系吸收）

1. **Zig 级单态化泛型、编译期反射与显式布局**（[`compiler/mono.ae`](compiler/mono.ae)）：支持显式与自动推导的泛型特化（`max_of[f64]` 生成真实 SSE2 机器码），内置 `@sizeof(T)`、`@alignof(T)`、`@fields(T)`、`@type_name(T)` 与 `@repr(C)` / `@packed` / `@align(N)`。
2. **Blood 级原生 x86_64 多次恢复定界续体 + 效应多态（`with E`）+ 内容寻址 AST SHA-256**（[`compiler/x64_rt.ae`](compiler/x64_rt.ae)、[`compiler/hash.ae`](compiler/hash.ae)）：
   - 尾恢复与中止型处理器零堆分配执行；多恢复（`Choice.flip() => resume(true) + resume(false)` 嵌套分叉）与非尾恢复处理器自动运行于 64 KiB 定界纤程栈，退出时确定性释放，**实测 0 泄漏**！
   - `fn apply[E](f: fn(i64) -> i64, x: i64) -> i64 with E` 同时兼容纯闭包与效应闭包，而 `with pure` 函数严格拒绝传入带效应闭包（`E0402`）。
   - `aether hash <file.ae>` 输出与空白/注释无关的规范 AST NIST FIPS 180-4 SHA-256 与模块 Merkle 摘要。
3. **Rattle 级零开销幽灵定理 `lemma` + 防篡改证明证书 `--cert`**（[`compiler/verify.ae`](compiler/verify.ae)）：
   - `lemma` 在编译期由 `Octagon × 同余` 静态验证（假定理以 `V0003` + 具体反例拒绝），调用时将 `ensures` 注入调用方抽象域，**代码生成阶段完全擦除为 0 字节机器码**！
   - `aether verify <file.ae> --cert` 导出绑定每个函数/引理 AST SHA-256 与已证义务的 `aether-proof-cert-v1` 防篡改证书。
4. **Rust 级 `?` 提前返回 + NLL 借用检查 + 效应统一 `defer`**：`expr?` 在 `Err`/`None` 路径通过 `DATA_RET_AGG` 返回并在栈回退前按严格 LIFO 顺序执行局部 RAII 析构与 `defer`（**0 泄漏**）；NLL 借用检查静态拦截 `E0301`–`E0306`。
5. **Go 级 `Chan.close()` + 双向 `select` + 零 C HTTP/1.1 服务端/客户端**（[`std/http.ae`](std/http.ae)）：支持 `ch.close()` / `ch.is_closed()`、同时多路复用 `recv` 与 `send` 的 `select`，以及基于 `std/net.ae`（`extern "ws2_32.dll"`）实现的纯 Aether HTTP/1.1 服务端与客户端（**0 泄漏**）。
6. **C/C++ 级 256 位硬件 AVX2 `f64x4` + 整数 `i64x4` 与基础块越界检查 CSE**：纯 Aether 3 字节 VEX 编码直接发射 256 位浮点 FMA3 与 256 位整数 `vpaddq`/`vpsubq`/`vpand`/`vpor`/`vpxor`/`vextracti128`，20 线程 `parallel_for` × AVX2 达到 **`14.48 ms`** 新纪录！

---

## 基准测试（`Intel Core i5-14600K`, 14C/20T, Windows x86_64）

复现命令：`pwsh -NoProfile -ExecutionPolicy Bypass -File bench\run_bench.ps1`（完整原始数据见 [`bench/results.json`](bench/results.json)）。
测试方法：4 种语言使用完全一致的算法，1 轮预热 + 5 轮交叉轮转取中位数，**每轮强制校验位级一致的校验和**。Aether `v1.4.0` 全程使用自身纯 Aether 直出 x86_64+AVX2 编译器（`bin/aether.exe`），无任何 C/MSVC/Clang/LLVM/Rust 后端参与。

### 编译耗时对比

| 工具链 | 编译耗时 | 相对速度 | 说明 |
|---|---:|---:|---|
| **Aether `v1.4.1`（`bin/aether.exe`，纯 Aether 直出 x64+AVX2）** | **26.07 ms** | **1.0×（基准）** | **零外部编译器与链接器**（18 模块全量自举 **`174 ms`**） |
| Rust 1.98 (`rustc -C opt-level=3`) | 285.99 ms | 慢 11.0× | LLVM 后端 |
| Go 1.26 (`go build`) | 373.77 ms | 慢 14.3× | Go 原生编译器 |
| MSVC C 19.44 (`cl /O2 /Oi /Ot /fp:precise`) | 1,660.56 ms | 慢 63.7× | `vcvars64` + `cl.exe` + `link.exe` |

### 赛道 A — 单核内核（6/6 校验和逐位一致，零 C/LLVM）

| 内核 | Aether `v1.4.1` (纯 x64+AVX2) | MSVC C `/O2` | Aether vs C | Rust 1.98 `-O3` | Aether vs Rust | Go 1.26 | Aether vs Go | 逐位校验和 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| `mandelbrot` (`2000×2000 f64`) | **110.72 ms** | 337.52 ms | **3.05×** | 332.36 ms | **3.00×** | 348.26 ms | **3.15×** | `188259895` |
| `tail_lcg` (`50M become` 尾调用) | **5.95 ms** | 47.65 ms | **8.00×** | 11.90 ms | **2.00×** | 47.84 ms | **8.04×** | `2060502201` |
| `collatz` (`1..2,000,000`) | **202.08 ms** | 338.15 ms | **1.67×** | 207.64 ms | **1.03×** | 298.24 ms | **1.48×** | `277182223` |
| `sieve` (`50M` 素数筛 `Bytes`) | **241.72 ms** | 233.12 ms | **0.96×** | 242.31 ms | **1.00×** | 231.57 ms | **0.96×** | `3001134` |
| `quicksort` (`2M i64`) | **125.07 ms** | 113.01 ms | **0.90×** | 116.58 ms | **0.93×** | 114.68 ms | **0.92×** | `1625905169` |
| `nbody` (`5M f64` 轨道积分) | **85.79 ms** | 74.59 ms | **0.87×** | 71.88 ms | **0.84×** | 141.52 ms | **1.65×** | `538264891` |
| **几何平均** | — | — | **1.77× C** | — | **1.30× Rust** | — | **1.95× Go** | **6/6 逐位一致** |

### 赛道 B — 纯 Aether 原生 Win32 20 线程 `parallel_for` × 4 路 AVX2（零 C/LLVM/OpenMP）

| 模式（`bench/bench_parallel.ae`，`2000×2000` Mandelbrot） | 耗时 | 加速比 | 逐位校验和 |
|---|---:|---:|---:|
| 纯 Aether 单核 AVX2（`v1.4.1`） | 108.44 ms | 1.00×（**快 C 3.05× · 快 Rust 3.00× · 快 Go 3.15×**） | `188259895` |
| **纯 Aether `parallel_for`（20 线程 × AVX2）** | **15.30 ms**（飞轮）/ `21.57 ms`（`results.json`） | **7.19×**（**比单核 MSVC C 快 22.1×、比 Rust 快 21.7×、比 Go 快 22.8×**） | `188259895` |

### 赛道 C — 真实全栈应用基准（`AetherScope`：20 线程仓库扫描 + SHA-256 + Keep-Alive HTTP/1.1）

4 语言全量对等校验通过（`files=66`，`code_loc=20,697`，`fns=767`，`bin/aether.exe` SHA-256 逐位一致，原始数据 [`bench/app_bench/results.json`](bench/app_bench/results.json)）：

| 实测指标 | **Aether `v1.4.1`** | **Rust 1.98 `-O3`** | **Go 1.26** | **Node.js v24** |
|---|---:|---:|---:|---:|
| **编译耗时** | **`32.98 ms`（#1）** | `1,063.35 ms`（慢 `32.2×`） | `1,986.12 ms`（慢 `60.2×`） | N/A |
| **独立二进制体积** | **`143.0 KB`（#1）** | `329.0 KB`（大 `2.3×`） | `8,651.5 KB`（大 `60.5×`） | `90,649.8 KB` 运行时 |
| **冷启动全仓扫描（墙钟 / 进程内）** | **`16.88 ms` / `8.68 ms`**（Gen-5 提速 `4.02×`！） | **`16.40 ms`** / `5.38 ms` | `49.07 ms` / `3.28 ms`（SHA-NI） | `108.82 ms` / `15.62 ms` |
| **服务冷启动首 200 响应** | **`34.10 ms`（#1）** | `35.38 ms` | `57.42 ms` | `102.63 ms` |
| **HTTP/1.1 Keep-Alive（默认并发）** | **`2,469.1 req/s`（`p50=5.43 ms`，#1！）** | `2,301.1 req/s` | `2,447.7 req/s` | `2,421.7 req/s` |
| **峰值内存占用（RSS）** | **`5.97 MB`** | **`5.67 MB`** | `16.24 MB` | `58.39 MB` |

> 完整多代飞轮演进记录（`v1.0.0` → `v1.4.1`）见 [`docs/flywheel/HISTORY.md`](docs/flywheel/HISTORY.md)。

---

## 横向对比：主流系统语言 & 新兴前沿语言

> 详细「谁胜出、胜出多少」量化决算表见 **[`docs/COMPARISON.md`](docs/COMPARISON.md)**（以及专题对比 [`docs/VS_ICHOR.md`](docs/VS_ICHOR.md)）。

### 对比主流系统语言（`C/C++`、`Rust`、`Go`、`Zig`）

| 维度 | **Aether `v1.4.1`** | **C / C++** | **Rust** | **Go** | **Zig `0.15`** |
|---|---|---|---|---|---|
| **外部后端 / 链接器依赖** | **零依赖**（`890 KB`，多 DLL PE64 + JIT） | 外部链接器 + MSVC/Clang | **LLVM** + 链接器 | 无 | Release 与 Windows 仍依赖 **LLVM** |
| **编译速度（基准套）** | **`26.07 ms`**（18 模块自编译 **`174 ms`**） | `1,661 ms`（慢 `63.7×`） | `286 ms`（慢 `11.0×`） | `374 ms`（慢 `14.3×`） | Debug 快，Release 走 LLVM |
| **泛型、反射与编译期求值** | **单态化 `[T]`** + **`@sizeof`/`@alignof`/`@fields`/`@type_name`** + **`@repr(C)`/`@packed`/`@align`** + **纯度融合 `stage`** | 模板 + `constexpr` | 单态化泛型 + `const fn` | 泛型（无反射/comptime） | `comptime` 泛型与反射 |
| **静态验证与幽灵定理** | **跨过程 `Octagon×同余`** + **零开销幽灵 `lemma`** + **防篡改 `--cert`** + **具体反例** | 无 | 外部 Kani/Verus | 无 | 无 |
| **内存安全、`?` 与清理** | **零 GC** NLL 借用（`E0301`–`E0306`）+ **Rust 级 `?`** + **效应统一 `defer`**/RAII（`0` 泄漏） | 手动管理（UB/UAF） | **零 GC** NLL 借用 + `?` | 追踪式 GC + `defer` | 手动分配器 + `try` + `defer` |
| **SIMD、FFI 与网络并发** | **`f64x4` + `i64x4` AVX2** + 能力化 `extern "dll"` + **FS (`std/fs.ae`) + TCP (`std/net.ae`) + Keep-Alive HTTP/1.1 (`std/http.ae`)** + `Chan.close` + **双向 `select`** + 20T `parallel_for` | 内联指令 + OpenMP | `std::simd` + Rayon | cgo + goroutines/`select` + `net/http` | `@Vector` + `@cImport` |
| **零 LLVM 单核综合性能** | **`1.30×` Rust `-O3` · `1.77×` C · `1.95×` Go** | `1.00×` 基准 | `1.36×` C（LLVM `-O3`） | `0.91×` C | ~`1.0×` C（LLVM Release） |

### 对比新兴系统语言（`Rattle`、`Blood`、`Ichor / ichorc`）

| 维度 | **Aether `v1.4.1`** | **Rattle**（`anthropics/rattle`） | **Blood**（`jkindrix/blood`） | **Ichor / `ichorc`**（`yetone/ichor`） |
|---|---|---|---|---|
| **编译器实现** | **18 个纯 Aether 模块（`16,973` LOC 核心）** | 类 Rust + **AnTT** 证明助手 + **Lean** `x86-model` | Blood 自举（约 103K LOC） | 单文件 8,227 行（`ichorc.ichor`） |
| **原生后端与吞吐** | **零外部依赖**（直出 x86_64+AVX2 **`1.30×` Rust `-O3`！**） | 面向 Linux 的验证后端（预览） | 依赖 **LLVM 18** | 打印 LLVM IR 调用外部 **`clang -O3`** + `gzip` |
| **自举不动点证明** | **原生 PE64 机器码逐位 SHA-256 一致**（`174 ms`） | 研究预览版 | 经 **LLVM 18** 三代字节一致 | 对比 **LLVM IR `.ll` 文本** |
| **验证、引理与证书** | **全自动** `stage` + `Octagon×同余` + **零开销幽灵 `lemma`** + **防篡改 `--cert`** + **反例** | **完整依赖类型** + AnTT 手写/LLM 证明 | 线性/仿射类型 + 逃逸分析 | Octagon **硬上限 24 变量**，无同余/求值/引理 |
| **代数效应与内容寻址** | **零 GC 原生 x86_64 多次恢复定界续体** + **效应多态（`with E`）** + **规范 AST SHA-256（`aether hash`）**（`0` 泄漏） | 所有权 + 形式化证明（无效应） | 运行期代际引用 + 多次恢复效应 + 内容寻址 | 仅静态 lint；无运行期效应或哈希 |
| **并发、网络与开发体验** | **20T×AVX2 `parallel_for`** + `Chan.close` + 双向 `select` + **FS/TCP/Keep-Alive HTTP/1.1** + **`AetherScope`** + `f64x4`/`i64x4` + LSP + REPL + **45/45 审计** | `AGENTS.md` 证明技能 | 多重派发 | 单线程；仅 CLI |

---

## 仓库目录与说明

```text
.
├── bin/aether.exe       # 经过三阶段自举验证的纯 Aether 编译器（890 KB, Win64）
├── compiler/            # 18 个纯 Aether 编译器模块，含 Gen-5 内联/ror32/bswap32 与 AVX2 VEX（15,529 LOC）
├── std/                 # 纯 Aether 标准库：runtime.ae、fs.ae、net.ae、http.ae（Keep-Alive）、ui.ae、math.ae（1,349 LOC）
├── apps/aetherscope/    # 纯 Aether 生产应用：20 线程全仓代码分析器 + Keep-Alive HTTP/1.1 Web 面板（1,149 LOC）
├── tools/               # 纯 Aether 自优化飞轮驱动（flywheel.ae，95 LOC）
├── examples/            # v14_omni.ae、v13_showcase.ae、语言特性巡礼、验证、并发、Wasm32 与单元测试
├── tests/               # 45/45 反作弊安全架构审计脚本（audit_25.ps1）与标准库向量测试
├── bench/               # 核心 6 内核基准与 4 语言 AetherScope 实战应用基准（app_bench/）
├── site/                # 纯 Aether 直出 Wasm32 实时交互展示页
├── docs/                # SPEC.md、COMPARISON.md、VS_ICHOR.md、flywheel/HISTORY.md 与实测截图
├── aether.toml          # 工作区清单
└── LICENSE              # MIT 开源协议
```

> *历史引导说明*：早期用于孵化第一版自举的 Stage-0 Rust 引导实现已完整保留在 Git 提交 `f0889ef` 中；当前 `main` 分支实现了彻底的纯 Aether 自举闭环。

## 诚实边界与后续规划

- **宿主机与架构**：当前原生运行二进制 `bin/aether.exe` 面向 Windows x86_64（直出多 DLL PE32+ 可执行文件并在进程内 JIT 动态解析 DLL），同时支持交叉编译 Linux x86_64 ELF64（`--backend=elf64`）与可移植 WebAssembly 1.0（`--backend=wasm32`）；原生 Linux/macOS 宿主机与 ARM64 后端列为后续路线。
- **单核优化权衡**：Aether `v1.4.1` 在 **零 LLVM / 零 C** 前提下已通过 256 位 AVX2/FMA3 直出编码、通用纯标量叶子自动内联、硬件 `ror32`/`mov32`/`bswap32`、通用代数递归展开、无分支 `cmov`/计数、基本块越界检查 CSE 与 LICM 在 6 核单核几何平均上反超 Rust `-O3`（`1.30×`）、MSVC `/O2`（`1.77×`）与 Go 1.26（`1.95×`）；针对任意复杂标量浮点代码（`nbody`）的通用图着色 SSA 寄存器分配、跨基本块指令调度与硬件 SHA-NI 内联指令留作后续迭代。
- **验证表达力**：Aether 的 `Octagon × 同余` + 幽灵 `lemma` 引擎全程全自动（无需手写证明策略），覆盖线性不等式、关系差分、同余算术与有界域；高阶非线性归纳证明仍属全交互式证明助手（如 Lean/AnTT）的专长。

## 版本规范

本项目采用 **语义化版本号（`x.x.x` / `MAJOR.MINOR.PATCH`）**，首个正式发布版本为 **`v1.0.0`**：
- **修订号（`1.0.x`）**：缺陷修复、验证器/代码生成优化、文档更新（向后兼容）。
- **次版本号（`1.x.0`）**：向后兼容的语言特性、标准库、后端与工具链增强。
- **主版本号（`x.0.0`）**：不兼容的语法或 ABI 重大演进。

## 开源协议

本项目基于 [MIT License](LICENSE) 开源。
