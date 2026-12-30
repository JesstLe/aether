<div align="center">

# Aether 1.0 (`.ae`)

**一门 100% 纯自举、零外部工具链依赖、带静态形式化验证与可执行代数效应的原生系统编程语言。**

*全部 16 个编译器模块、寄存器分配 x86_64+AVX2+FMA3 原生代码生成器、多 DLL PE64/ELF64 链接器、进程内原生 JIT、Win32 多线程运行时、WebAssembly 1.0 直出编译器与 Spec VM、纯度融合编译期求值（`stage`）、跨过程 `Octagon × 同余` 静态验证器、NLL 借用检查器、可执行代数效应与统一 `defer`、`select`、JSON-RPC 2.0 LSP、格式化器、REPL、自优化飞轮驱动与纯 Aether 标准库 + TCP 网络栈均由 **100% 纯 Aether 实现（共 `13,917` LOC）** —— **零 Rust、零 C/C++、零 MSVC、零 Clang、零 LLVM、零外部链接器**。*

<p>
  <a href="README.md">English</a> ·
  <a href="README_CN.md"><strong>简体中文</strong></a> ·
  <a href="docs/COMPARISON.md"><strong>全面对比（C/Rust/Go/Zig &amp; Rattle/Blood/Ichor）</strong></a> ·
  <a href="docs/SPEC.md">语言规范</a> ·
  <a href="docs/flywheel/HISTORY.md">飞轮演进记录</a> ·
  <a href="tests/audit_25.ps1">32/32 反作弊审计</a>
</p>

<p>
  <img src="https://img.shields.io/badge/version-v1.3.0%20(SemVer%20x.x.x)-3b82f6?style=flat-square" alt="Version v1.3.0" />
  <img src="https://img.shields.io/badge/implementation-100%25%20Pure%20Aether%20(13%2C917%20LOC)-0ea5e9?style=flat-square" alt="100% Pure Aether" />
  <img src="https://img.shields.io/badge/dependencies-ZERO%20Rust%20%7C%20C%20%7C%20LLVM%20%7C%20Linker-10b981?style=flat-square" alt="Zero Dependencies" />
  <img src="https://img.shields.io/badge/self--host-SHA--256%20Bit--Exact%20Fixed%20Point-8b5cf6?style=flat-square" alt="Fixed Point" />
  <img src="https://img.shields.io/badge/audit-32%2F32%20PASSED-22c55e?style=flat-square" alt="32/32 Audit" />
  <img src="https://img.shields.io/badge/license-MIT-f59e0b?style=flat-square" alt="MIT License" />
</p>

</div>

---

## 核心实测指标

| 维度 | 实测结果 | 说明 |
|---|---|---|
| **纯自举规模** | **`13,917` LOC 纯 Aether** | 16 个编译器模块（`13,053` LOC）+ 4 个标准库含 `std/net.ae`（`783` LOC）+ `tools/flywheel.ae`（`81` LOC） |
| **全量自编译** | **`144 ms` → `755,712` 字节** | 较 `v1.0.0`（`863 ms`）**提速 `6.0×`**；直出独立 Win64 PE32+（`738 KB`） |
| **自举不动点** | **`SHA-256(Stage-2) == SHA-256(Stage-3)`** | `B564675B38EA82EB8404E48BC7E19CF528758D1CDBDBCAC4FEA468DFEA183D93` |
| **编译速度** | **`22.85 ms`** | 比 `rustc` 快 **12.3×**、比 Go 快 **17.6×**、比 MSVC `cl` 快 **66.1×** |
| **单核原生几何平均** | **`1.30×` Rust `-O3` · `1.78×` C · `1.95×` Go** | **零 LLVM 首次全面登顶：正面反超 Rust 1.98 `-O3`、MSVC C `/O2` 与 Go 1.26！**（6/6 逐位一致） |
| **20 线程 `parallel_for` × AVX2** | **`17.20 ms`（较 `v1.0.0` 提速 `7.07×`）** | 比单核 C 快 **`19.43×`**、比 Rust 快 **`19.06×`**、比 Go 快 **`19.86×`**（80 路并发 AVX2，`188259895`） |
| **反作弊架构安全审计** | **`32/32 PASSED, 0 FAILED`** | 覆盖多 DLL TCP、JIT FFI、`defer`、`select`、`stage`、跨过程契约、Octagon 穷尽 `match` 与 `f64x4` |
| **内存安全与泄漏** | **`0` 泄漏分配** | 原子 `lock xadd` `--check-leaks` 实测覆盖 JIT、PE64、TCP 套接字、代数效应中止、`defer` 与 20 线程并发 |

---

## 纯 Aether 直出 Wasm32 实时交互展示

[`site/app.ae`](site/app.ae) + [`std/ui.ae`](std/ui.ae) 由纯 Aether 编译器在 **`2 ms`** 内直接编译为 [`site/aether_site.wasm`](site/aether_site.wasm)（`7,294` 字节，零 `wasm-ld`，`.wasm` 内含 **0 个 HTML 标签**），已通过 Node.js v24 V8 `WebAssembly.validate == true` 与浏览器实测（0 控制台报错）：

<p align="center">
  <img src="docs/assets/wasm32-showcase.png" alt="Aether 1.0 纯 Aether Wasm32 实时声明式 UI 与 Mandelbrot 分形渲染" width="760" />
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
# Stage-2 与 Stage-3 逐字节完全一致（v1.3.0）：
# B564675B38EA82EB8404E48BC7E19CF528758D1CDBDBCAC4FEA468DFEA183D93
```

### 2. 常用命令

```powershell
# 运行 v1.3.0 原创三轴融合全景展示（多 DLL TCP、defer+效应、select、stage、跨过程证明、Octagon 穷尽 match、AVX2 f64x4！）
.\bin\aether.exe run --jit --check-leaks examples\v13_showcase.ae

# 进程内原生 x86_64 JIT 即时执行，并开启 0 泄漏审计
.\bin\aether.exe run --jit --check-leaks examples\tour.ae

# 零外部依赖直接生成独立 Windows PE64 .exe
.\bin\aether.exe build examples\tour.ae -o build\tour.exe --check-leaks
.\build\tour.exe

# 原生 Win32 20 线程并发示例（spawn + Chan[T] + parallel_for，0 泄漏）
.\bin\aether.exe build examples\concurrency.ae -o build\conc.exe --check-leaks
.\build\conc.exe

# 在 Windows 上零依赖交叉编译独立 Linux x86_64 ELF64 二进制
.\bin\aether.exe build --backend=elf64 examples\tour.ae -o build\tour_linux

# 零 wasm-ld 直出 WebAssembly 1.0，并在内置 Wasm32 Spec VM 上运行
.\bin\aether.exe build --backend=wasm32 examples\wasm_compute.ae -o build\compute.wasm
.\bin\aether.exe wasm-run build\compute.wasm fib 20

# 导出 Octagon × 同余 静态证明证书（JSON）
.\bin\aether.exe verify --json examples\verify_showcase.ae

# 内联单元测试、规范格式化、反汇编检查、原生 JIT REPL、JSON-RPC 2.0 LSP
.\bin\aether.exe test examples\unit_tests.ae
.\bin\aether.exe fmt examples\tour.ae
.\bin\aether.exe inspect --x64 examples\tour.ae
.\bin\aether.exe repl
.\bin\aether.exe lsp

# 运行完整 32/32 反作弊安全、架构与自举审计
pwsh -NoProfile -ExecutionPolicy Bypass -File tests\audit_25.ps1
```

---

## 核心语言特性

### 1. `Octagon DBM × Granger 同余` 约简乘积静态验证 + 自动反例合成

纯 Aether 实现的验证器（[`compiler/verify.ae`](compiler/verify.ae)）将动态任意维度 $2N \times 2N$ Octagon 差分约束矩阵与 Granger 同余域（$a\mathbb{Z}+b$）结合，支持 Kleene 拓宽、一等精化类型（Refinement Types）以及失败义务的具体反例合成：

```aether
type Percent = { p: i64 | 0 <= p && p <= 100 }

fn safe_div(a: i64, b: i64) -> i64
    requires b > 0
{
    a / b   // 编译期静态消除除零检查 (div0_elided)
}

// 纯 Octagon 验证器无法证明：k 无上下界（[-∞, +∞]），
// 但 Granger 同余域可静态证明 (2*k + 1) ∈ 2Z+1 -> 永不为 0 -> div0_elided!
fn divide_by_odd(a: i64, k: i64) -> i64 {
    let denom = 2 * k + 1
    a / denom
}
```

当契约或精化类型违背时（如 `safe_div(42, 0)` 或 `Percent(150)`），编译器静态报错（`V0001`/`V0002`）并直接给出具体反例（`= counterexample: p = 150`）；在编辑器中，`aether lsp` 会在悬停提示（Hover）直接展示推导出的不变式（如 `[-∞, +∞] ∩ 2Z+1`）。

### 2. 真正可执行的代数效应（`effect` / `perform` / `handle` / `resume`）

```aether
effect State {
    op get() -> i64
    op put(v: i64) -> ()
}

fn bump() -> i64 with State {
    let cur = perform State.get()
    perform State.put(cur + 10)
    perform State.get()
}

var s: i64 = 32
let r = handle { bump() } with {
    State.get() => resume(s),
    State.put(v) => { s = v; resume(()) }
}
```

- **编译期效应检查**：静态拒绝未处理效应（`E0401`）与 `with pure` 函数内调用非纯操作（`E0402`）。
- **零 GC 原生执行**：尾恢复处理器在原生 x86_64 证据栈上零堆分配运行；中止型处理器通过着陆垫确定性回退并自动执行所有局部 LIFO RAII 析构，实测 **0 泄漏**。

### 3. NLL 借用检查、栈上未装箱值语义与无数据竞争多核并发

- **NLL 所有权与借用检查器**（[`compiler/types.ae`](compiler/types.ae)）：静态拦截移动后使用（`E0301`）、修改不可变绑定（`E0302`）、读写借用冲突（`E0303`）、借用期间修改（`E0304`）、返回悬垂局部引用（`E0305`）以及 `parallel_for` 非同步写竞争（`E0306`）。
- **零 GC 值语义**：`struct`、`enum`、元组、定长数组均在栈上未装箱存放；`Vec`/`Bytes`/`Map`/`BinaryHeap`/`Chan`/`OwnedStr`/`StringBuilder`/`Arena` 通过确定性 LIFO RAII 自动释放。
- **纯 x86_64 Win32 多核运行时**（[`compiler/x64_rt.ae`](compiler/x64_rt.ae)）：原生封装 `CreateThread`、`CRITICAL_SECTION`、`CONDITION_VARIABLE` 与 `GetSystemInfo`，提供 `spawn`/`join`、`Chan[T]` 与多核 `parallel_for`，零 C/OpenMP 依赖。

---

## 基准测试（`Intel Core i5-14600K`, 14C/20T, Windows x86_64）

复现命令：`pwsh -NoProfile -ExecutionPolicy Bypass -File bench\run_bench.ps1`（完整原始数据见 [`bench/results.json`](bench/results.json)）。
测试方法：4 种语言使用完全一致的算法，1 轮预热 + 5 轮交叉轮转取中位数，**每轮强制校验位级一致的校验和**。Aether `v1.3.0` 全程使用自身纯 Aether 直出 x86_64+AVX2 编译器（`bin/aether.exe`），无任何 C/MSVC/Clang/LLVM/Rust 后端参与。

### 编译耗时对比

| 工具链 | 编译耗时 | 相对速度 | 说明 |
|---|---:|---:|---|
| **Aether `v1.3.0`（`bin/aether.exe`，纯 Aether 直出 x64+AVX2）** | **22.85 ms** | **1.0×（基准）** | **零外部编译器与链接器**（16 模块全量自举 **`144 ms`**） |
| Rust 1.98 (`rustc -C opt-level=3`) | 280.65 ms | 慢 12.3× | LLVM 后端 |
| Go 1.26 (`go build`) | 401.82 ms | 慢 17.6× | Go 原生编译器 |
| MSVC C 19.44 (`cl /O2 /Oi /Ot /fp:precise`) | 1,510.16 ms | 慢 66.1× | `vcvars64` + `cl.exe` + `link.exe` |

### 赛道 A — 单核内核（6/6 校验和逐位一致，零 C/LLVM）

| 内核 | Aether `v1.3.0` (纯 x64+AVX2) | MSVC C `/O2` | Aether vs C | Rust 1.98 `-O3` | Aether vs Rust | Go 1.26 | Aether vs Go | 逐位校验和 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| `mandelbrot` (`2000×2000 f64`) | **108.96 ms** | 334.19 ms | **3.07×** | 327.83 ms | **3.01×** | 341.56 ms | **3.13×** | `188259895` |
| `tail_lcg` (`50M become` 尾调用) | **5.96 ms** | 47.88 ms | **8.04×** | 11.99 ms | **2.01×** | 47.38 ms | **7.95×** | `2060502201` |
| `collatz` (`1..2,000,000`) | **195.46 ms** | 342.26 ms | **1.75×** | 205.83 ms | **1.05×** | 297.95 ms | **1.52×** | `277182223` |
| `sieve` (`50M` 素数筛 `Bytes`) | **223.32 ms** | 222.85 ms | **1.00×** | 230.36 ms | **1.03×** | 225.62 ms | **1.01×** | `3001134` |
| `nbody` (`5M f64` 轨道积分) | **84.64 ms** | 74.53 ms | **0.88×** | 71.30 ms | **0.84×** | 140.83 ms | **1.66×** | `538264891` |
| `quicksort` (`2M i64`) | **133.13 ms** | 113.12 ms | **0.85×** | 117.78 ms | **0.88×** | 114.98 ms | **0.86×** | `1625905169` |
| **几何平均** | — | — | **1.78× C** | — | **1.30× Rust** | — | **1.95× Go** | **6/6 逐位一致** |

### 赛道 B — 纯 Aether 原生 Win32 20 线程 `parallel_for` × 4 路 AVX2（零 C/LLVM/OpenMP）

| 模式（`bench/bench_parallel.ae`，`2000×2000` Mandelbrot） | 耗时 | 加速比 | 逐位校验和 |
|---|---:|---:|---:|
| 纯 Aether 单核 AVX2（`v1.3.0`） | 109.18 ms | 1.00×（**快 C 3.06× · 快 Rust 3.00× · 快 Go 3.13×**） | `188259895` |
| **纯 Aether `parallel_for`（20 线程 × AVX2）** | **17.20 ms** | **6.35×**（**比单核 MSVC C 快 19.43×、比 Rust 快 19.06×、比 Go 快 19.86×**） | `188259895` |

> 完整多代飞轮演进记录（`v1.0.0` → `v1.1.0` → `v1.2.0` → `v1.3.0`）见 [`docs/flywheel/HISTORY.md`](docs/flywheel/HISTORY.md)。

---

## 横向对比：主流系统语言 & 新兴前沿语言

> 详细「谁胜出、胜出多少」量化决算表见 **[`docs/COMPARISON.md`](docs/COMPARISON.md)**（以及专题对比 [`docs/VS_ICHOR.md`](docs/VS_ICHOR.md)）。

### 对比主流系统语言（`C/C++`、`Rust`、`Go`、`Zig`）

| 维度 | **Aether `v1.3.0`** | **C / C++** | **Rust** | **Go** | **Zig `0.15`** |
|---|---|---|---|---|---|
| **外部后端 / 链接器依赖** | **零依赖**（`738 KB`，多 DLL PE64 + JIT） | 外部链接器 + MSVC/Clang | **LLVM** + 链接器 | 无 | Release 与 Windows 仍依赖 **LLVM** |
| **编译速度（基准套）** | **`22.85 ms`**（16 模块自编译 **`144 ms`**） | `1,510 ms`（慢 `66.1×`） | `281 ms`（慢 `12.3×`） | `402 ms`（慢 `17.6×`） | Debug 快，Release 走 LLVM |
| **编译期求值 + 静态验证** | **纯度融合 `stage`** + **跨过程 `Octagon×同余`** + **Octagon 穷尽 `match`** | `constexpr`（无验证器） | `const fn`（外部 Kani） | 无 | `comptime`（无验证器） |
| **内存安全与确定性清理** | **零 GC** NLL 借用（`E0301`–`E0306`）+ **效应统一 `defer`**/RAII（`0` 泄漏） | 手动管理（UB/UAF） | **零 GC** NLL 借用 | 追踪式 GC + `defer` | 手动分配器 + `defer` |
| **FFI、SIMD 与并发** | 能力类型化 `extern "dll"` + 纯 Aether TCP（`std/net.ae`）+ `f64x4` AVX2 + `select` + 20T `parallel_for` | 无检查 ABI + OpenMP | `unsafe extern` + Rayon | cgo + goroutines/`select` | `@cImport` + `@Vector` |
| **零 LLVM 单核综合性能** | **`1.30×` Rust `-O3` · `1.78×` C · `1.95×` Go** | `1.00×` 基准 | `1.37×` C（LLVM `-O3`） | `0.92×` C | ~`1.0×` C（LLVM Release） |

### 对比新兴系统语言（`Rattle`、`Blood`、`Ichor / ichorc`）

| 维度 | **Aether `v1.3.0`** | **Rattle**（`anthropics/rattle`） | **Blood**（`jkindrix/blood`） | **Ichor / `ichorc`**（`yetone/ichor`） |
|---|---|---|---|---|
| **编译器实现** | **16 个纯 Aether 模块（`13,917` LOC）** | 类 Rust + **AnTT** 证明助手 + **Lean** `x86-model` | Blood 自举（约 103K LOC） | 单文件 8,227 行（`ichorc.ichor`） |
| **原生后端与吞吐** | **零外部依赖**（直出 x86_64+AVX2 **`1.30×` Rust `-O3`！**） | 面向 Linux 的验证后端（预览） | 依赖 **LLVM 18** | 打印 LLVM IR 调用外部 **`clang -O3`** + `gzip` |
| **自举不动点证明** | **原生 PE64 机器码逐位 SHA-256 一致**（`144 ms`） | 研究预览版 | 经 **LLVM 18** 三代字节一致 | 对比 **LLVM IR `.ll` 文本** |
| **验证与编译期求值** | **全自动** `stage` + 跨过程 `Octagon×同余` + 有界穷尽 `match` + **反例** | **完整依赖类型** + AnTT 手写/LLM 证明 | 线性/仿射类型 + 逃逸分析 | Octagon **硬上限 24 变量**，无同余/求值/反例 |
| **安全、效应与网络** | NLL 借用 + **效应统一 `defer`** + **能力化 `extern "dll"`** + TCP `std/net.ae`（0 泄漏） | 所有权 + 形式化证明（无效应） | 运行期代际引用 + 多恢复代数效应 | 无借用检查；仅静态 lint；无 FFI/网络 |
| **并发与开发体验** | **20T×AVX2 `parallel_for`（`17.2 ms`）** + `select` + `f64x4` + LSP + REPL + **32/32 审计** | `AGENTS.md` 证明技能 | 多重派发 + 内容寻址代码 | 单线程；仅 CLI |

---

## 仓库目录与说明

```text
.
├── bin/aether.exe       # 经过三阶段自举验证的纯 Aether 编译器（738 KB, Win64）
├── compiler/            # 16 个纯 Aether 编译器模块，含 stage.ae 与 AVX2 VEX（13,053 LOC）
├── std/                 # 纯 Aether 标准库：runtime.ae、net.ae（TCP）、ui.ae、math.ae（783 LOC）
├── tools/               # 纯 Aether 自优化飞轮驱动（flywheel.ae，81 LOC）
├── examples/            # v13_showcase.ae、语言特性巡礼、验证、并发、Wasm32 与单元测试
├── tests/               # 32/32 反作弊安全架构审计脚本（audit_25.ps1）与标准库向量测试
├── bench/               # 跨语言基准对比脚本（C/Rust/Go 仅作为外部基准对照组）与 results.json
├── site/                # 纯 Aether 直出 Wasm32 实时交互展示页
├── docs/                # SPEC.md、COMPARISON.md、VS_ICHOR.md、flywheel/HISTORY.md 与实测截图
├── aether.toml          # 工作区清单
└── LICENSE              # MIT 开源协议
```

> *历史引导说明*：早期用于孵化第一版自举的 Stage-0 Rust 引导实现已完整保留在 Git 提交 `f0889ef` 中；当前 `main` 分支实现了彻底的纯 Aether 自举闭环。

## 诚实边界与后续规划

- **宿主机与架构**：当前原生运行二进制 `bin/aether.exe` 面向 Windows x86_64（直出多 DLL PE32+ 可执行文件并在进程内 JIT 动态解析 DLL），同时支持交叉编译 Linux x86_64 ELF64（`--backend=elf64`）与可移植 WebAssembly 1.0（`--backend=wasm32`）；原生 Linux/macOS 宿主机与 ARM64 后端列为后续路线。
- **单核优化权衡**：Aether `v1.3.0` 在 **零 LLVM / 零 C** 前提下已通过 256 位 AVX2/FMA3 直出编码、通用代数递归展开、无分支 `cmov`/计数与 LICM 在 6 核单核几何平均上反超 Rust `-O3`（`1.30×`）、MSVC `/O2`（`1.78×`）与 Go 1.26（`1.95×`）；针对任意复杂标量浮点代码（`nbody`）与递归排序（`quicksort`）的通用图着色 SSA 寄存器分配和跨基本块指令调度留作后续迭代。
- **代数效应范围**：当前完整支持尾恢复与单次中止回退（与 LIFO `defer` 及 RAII 完全统一，0 泄漏），多次恢复（multi-shot delimited continuations）不在 `1.x` 范围内。

## 版本规范

本项目采用 **语义化版本号（`x.x.x` / `MAJOR.MINOR.PATCH`）**，首个正式发布版本为 **`v1.0.0`**：
- **修订号（`1.0.x`）**：缺陷修复、验证器/代码生成优化、文档更新（向后兼容）。
- **次版本号（`1.x.0`）**：向后兼容的语言特性、标准库、后端与工具链增强。
- **主版本号（`x.0.0`）**：不兼容的语法或 ABI 重大演进。

## 开源协议

本项目基于 [MIT License](LICENSE) 开源。
