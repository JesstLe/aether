<#
.SYNOPSIS
    Aether Dual-Agent Flywheel (Neon <-> Astra) fail-closed CLI enforcer (Schema v2.0.0, v17 Hardened).
.DESCRIPTION
    Enforces immutable single-checkout worktree & dedicated generation branch binding
    (`flywheel/gen-<N>-v<X.Y.Z>`) using platform-appropriate ordinal path + directory-identity
    comparison across every command, authoritative base_sha:bin/aether.exe re-derivation of
    valid-PE64 prior_binary_sha256 at every transition (and inside evidence-pack.json),
    recursive case-insensitive JSON duplicate-key rejection & closed-keyset schemas with strict
    non-coerced scalar typing, real CommonMark AST (Markdig) single-decision extraction with
    lone-CR normalization in parsing view, top-level column-0 canonical ```json fence and
    WHATWG HTML5 namespace/integration-point/self-closing/tag-name/unclosed-tag-state container
    rejection (blocking HTML comments, custom/dot/underscore/Unicode tags, unclosed quoted raw-text
    end tags, HTML integration points inside <svg>/<math>, foreign breakout tags, <pre>/<div>/
    <title>/<code> blocks, nested quote/list/indented fences, info-space tags, prose/text fences,
    and competing JSON objects at both ingestion and replay while accepting valid self-closing
    foreign SVG/MathML fragments), strict physical path containment from frozen checkout root
    BEFORE lock creation and EVERY read/copy/hash/write, crash-released OS exclusive file
    locking with handle-level link-count (NumberOfLinks == 1) and file-type verification BEFORE
    any truncation or write, canonical review & snapshot filename enforcement plus orphan round-K
    snapshot rejection, full ISO-8601-with-zone timestamps and end-to-end causal ordering
    enforced identically at generation, live replay (<= generated_at_utc + exact benchmark mtime),
    check-gate, and promote, unified per-track, scoped/short/of, fractional, & bracketed negative
    verdict grammar + complete signed exit-code validation + symmetric structured failure/skip
    counters, intact-line positive verdict matching + ALL-array structured JSON string inspection
    (preserving bracketed numeric holdout names `[123]`) + strict scalar counter validation +
    order-independent per-scope count reconciliation across printed summaries and split telemetry
    (including AUDIT OK & complete decoded-workload shared holdout sequence accounting), nested
    leak-object precedence BEFORE generic dispatch + strict nested status/detection field types +
    zero-skip assignment-boundary plain-text memory scanning + unified position-ordered lifetime
    allocation/deallocation balance across plain text, decoded JSON strings, and JSON objects,
    case-insensitive obligation uniqueness + balanced-bracket mandatory-separator ordinal holdout
    parsing, complete-field single-declaration bootstrap digest/size/unit validation, tracked Git
    index preservation for bin/aether.exe, coherent finalization of IN_PROGRESS attempts +
    Attempt-1 pre-swap crash recovery, unique T3 provenance per round, and GIT_OPTIONAL_LOCKS=0
    dry-runs.
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory = $true, Position = 0)]
    [ValidateSet('status', 'init', 'evidence', 'record-review', 'check-gate', 'inspect-review', 'promote', 'closeout', 'recover')]
    [string]$Action,

    [string]$RepoPath = '',
    [int]$Gen = 0,
    [string]$Version = '',
    [string]$Title = '',
    [string]$CycleDir = '',
    [ValidateSet('', 'A', 'B', 'Promote')]
    [string]$Gate = '',
    [int]$Round = 0,
    [string]$RawResponsePath = '',
    [string]$T3TaskId = '',
    [string]$T3ChildThreadId = '',
    [string]$T3ChildRunId = '',
    [string]$VerificationJson = '',
    [string]$Stage3Binary = '',
    [string]$UserApprovalNote = '',
    [ValidateSet('', 'abort', 'reopen-design', 'reopen-rework')]
    [string]$RecoveryAction = '',
    [switch]$DryRun
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

# R7-M5: Canonicalize case-insensitive CLI enum inputs ONCE at entry before validation, DryRun, or persistence!
$Action = $Action.ToLowerInvariant()
if (-not [string]::IsNullOrEmpty($Gate)) {
    $Gate = switch ($Gate.ToLowerInvariant()) {
        'a'       { 'A' }
        'b'       { 'B' }
        'promote' { 'Promote' }
        default   { $Gate }
    }
}
if (-not [string]::IsNullOrEmpty($RecoveryAction)) {
    $RecoveryAction = $RecoveryAction.ToLowerInvariant()
}

# ============================================================================
# Strict JSON, Lossless STJ Wrapper Builder, NTFS Identity & PE64 Guard (C#)
# ============================================================================
if (-not ('AetherFlywheelGuardV17' -as [type])) {
    Add-Type -Language CSharp -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.Collections.Specialized;
using System.IO;
using System.Runtime.InteropServices;
using System.Text;
using System.Text.Json;
using System.Text.RegularExpressions;
using Microsoft.Win32.SafeHandles;

public sealed class HtmlElementFrameV17 {
    public string Tag { get; }
    public string Namespace { get; }
    public HtmlElementFrameV17(string tag, string ns) {
        Tag = tag;
        Namespace = ns;
    }
}

public sealed class HtmlScanStateV17 {
    public Stack<HtmlElementFrameV17> OpenTags { get; } = new Stack<HtmlElementFrameV17>();
    public string ActiveRawTextTag { get; set; } = null;
    public bool InComment { get; set; } = false;
    public bool InBogusComment { get; set; } = false;
    public bool InCdata { get; set; } = false;
    public bool InUnclosedTag { get; set; } = false;
}

public sealed class ExtractedStringSpanV17 {
    public int CharOffset { get; set; }
    public int SubOrder { get; set; }
    public string Text { get; set; } = "";
}

public sealed class TimedCountV17 {
    public int CharOffset { get; set; }
    public int SubOrder { get; set; }
    public long Value { get; set; }
}

public sealed class StreamJsonInspectionResultV17 {
    public string StrippedText { get; set; } = "";
    public List<string> ExtractedStrings { get; } = new List<string>();
    public List<ExtractedStringSpanV17> ExtractedStringSpans { get; } = new List<ExtractedStringSpanV17>();
    public List<long> ObservedTotalCounts { get; } = new List<long>();
    public List<long> ObservedExecutedCounts { get; } = new List<long>();
    public List<long> ObservedPassedCounts { get; } = new List<long>();
    public List<long> ObservedAllocCounts { get; } = new List<long>();
    public List<long> ObservedFreedCounts { get; } = new List<long>();
    public List<long> ObservedAllocBytes { get; } = new List<long>();
    public List<long> ObservedFreedBytes { get; } = new List<long>();
    public List<TimedCountV17> TimedAllocCounts { get; } = new List<TimedCountV17>();
    public List<TimedCountV17> TimedFreedCounts { get; } = new List<TimedCountV17>();
    public List<TimedCountV17> TimedAllocBytes { get; } = new List<TimedCountV17>();
    public List<TimedCountV17> TimedFreedBytes { get; } = new List<TimedCountV17>();
    internal List<Tuple<int, long>> PosTotalCounts { get; } = new List<Tuple<int, long>>();
    internal List<Tuple<int, long>> PosExecutedCounts { get; } = new List<Tuple<int, long>>();
    internal List<Tuple<int, long>> PosPassedCounts { get; } = new List<Tuple<int, long>>();
    internal List<Tuple<int, long>> PosAllocCounts { get; } = new List<Tuple<int, long>>();
    internal List<Tuple<int, long>> PosFreedCounts { get; } = new List<Tuple<int, long>>();
    internal List<Tuple<int, long>> PosAllocBytes { get; } = new List<Tuple<int, long>>();
    internal List<Tuple<int, long>> PosFreedBytes { get; } = new List<Tuple<int, long>>();
}

public static class AetherFlywheelGuardV17 {
    [StructLayout(LayoutKind.Sequential)]
    private struct FILETIME {
        public uint dwLowDateTime;
        public uint dwHighDateTime;
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct BY_HANDLE_FILE_INFORMATION {
        public uint FileAttributes;
        public FILETIME CreationTime;
        public FILETIME LastAccessTime;
        public FILETIME LastWriteTime;
        public uint VolumeSerialNumber;
        public uint FileSizeHigh;
        public uint FileSizeLow;
        public uint NumberOfLinks;
        public uint FileIndexHigh;
        public uint FileIndexLow;
    }

    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    private static extern SafeFileHandle CreateFileW(
        string lpFileName,
        uint dwDesiredAccess,
        uint dwShareMode,
        IntPtr lpSecurityAttributes,
        uint dwCreationDisposition,
        uint dwFlagsAndAttributes,
        IntPtr hTemplateFile);

    [DllImport("kernel32.dll", SetLastError = true)]
    private static extern bool GetFileInformationByHandle(
        SafeFileHandle hFile,
        out BY_HANDLE_FILE_INFORMATION lpFileInformation);

    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    private static extern uint GetFinalPathNameByHandleW(
        SafeFileHandle hFile,
        StringBuilder lpszFilePath,
        uint cchFilePath,
        uint dwFlags);

    public static string GetWindowsFileIdentity(string path) {
        if (string.IsNullOrWhiteSpace(path)) throw new ArgumentException("Empty path.");
        string full = Path.GetFullPath(path);
        const uint FILE_READ_ATTRIBUTES = 0x0080;
        const uint FILE_SHARE_ALL = 0x00000007;
        const uint OPEN_EXISTING = 3;
        const uint FILE_FLAG_BACKUP_SEMANTICS = 0x02000000;
        using var handle = CreateFileW(full, FILE_READ_ATTRIBUTES, FILE_SHARE_ALL, IntPtr.Zero, OPEN_EXISTING, FILE_FLAG_BACKUP_SEMANTICS, IntPtr.Zero);
        if (handle.IsInvalid) {
            int err = Marshal.GetLastWin32Error();
            throw new IOException("Failed to open file identity handle for '" + full + "' (Win32 error " + err + ").");
        }
        if (!GetFileInformationByHandle(handle, out BY_HANDLE_FILE_INFORMATION info)) {
            int err = Marshal.GetLastWin32Error();
            throw new IOException("GetFileInformationByHandle failed for '" + full + "' (Win32 error " + err + ").");
        }
        return string.Format("{0:X8}:{1:X8}:{2:X8}", info.VolumeSerialNumber, info.FileIndexHigh, info.FileIndexLow);
    }

    public static string GetFinalPhysicalPath(string path) {
        if (string.IsNullOrWhiteSpace(path)) throw new ArgumentException("Empty path.");
        string full = Path.GetFullPath(path);
        const uint FILE_READ_ATTRIBUTES = 0x0080;
        const uint FILE_SHARE_ALL = 0x00000007;
        const uint OPEN_EXISTING = 3;
        const uint FILE_FLAG_BACKUP_SEMANTICS = 0x02000000;
        using var handle = CreateFileW(full, FILE_READ_ATTRIBUTES, FILE_SHARE_ALL, IntPtr.Zero, OPEN_EXISTING, FILE_FLAG_BACKUP_SEMANTICS, IntPtr.Zero);
        if (handle.IsInvalid) {
            int err = Marshal.GetLastWin32Error();
            throw new IOException("Failed to open physical path handle for '" + full + "' (Win32 error " + err + ").");
        }
        var sb = new StringBuilder(1024);
        uint len = GetFinalPathNameByHandleW(handle, sb, (uint)sb.Capacity, 0);
        if (len == 0) {
            int err = Marshal.GetLastWin32Error();
            throw new IOException("GetFinalPathNameByHandleW failed for '" + full + "' (Win32 error " + err + ").");
        }
        if (len >= sb.Capacity) {
            sb = new StringBuilder((int)len + 4);
            len = GetFinalPathNameByHandleW(handle, sb, (uint)sb.Capacity, 0);
            if (len == 0) {
                int err = Marshal.GetLastWin32Error();
                throw new IOException("GetFinalPathNameByHandleW failed for '" + full + "' (Win32 error " + err + ").");
            }
        }
        string res = sb.ToString();
        if (res.StartsWith(@"\\?\UNC\", StringComparison.OrdinalIgnoreCase)) {
            res = @"\\" + res.Substring(8);
        } else if (res.StartsWith(@"\\?\", StringComparison.Ordinal)) {
            res = res.Substring(4);
        }
        return res.TrimEnd('\\', '/');
    }

    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    private static extern uint GetFileAttributesW(string lpFileName);

    [DllImport("kernel32.dll", SetLastError = true)]
    private static extern uint GetFileType(SafeFileHandle hFile);

    public static bool PathEntryExistsNoFollow(string path) {
        if (string.IsNullOrWhiteSpace(path)) return false;
        uint attrs = GetFileAttributesW(Path.GetFullPath(path));
        return attrs != 0xFFFFFFFFu;
    }

    public static bool IsReparsePoint(string path) {
        uint attrs = GetFileAttributesW(Path.GetFullPath(path));
        if (attrs == 0xFFFFFFFFu) return false;
        return (attrs & 0x00000400u) != 0; // FILE_ATTRIBUTE_REPARSE_POINT
    }

    // R11-B6: Verify file type (FILE_TYPE_DISK), link count (NumberOfLinks == 1), regular file attributes, and physical path on the OPEN exclusive handle BEFORE any truncation or write!
    public static void AssertExclusiveLockHandleSafe(SafeFileHandle handle, string expectedLockPath, string expectedRootPath) {
        if (handle == null || handle.IsInvalid) {
            throw new IOException("Security violation: invalid lock file handle.");
        }
        const uint FILE_TYPE_DISK = 0x0001;
        uint ftype = GetFileType(handle);
        if (ftype != FILE_TYPE_DISK) {
            throw new IOException("Security violation: lock handle is not a regular disk file (GetFileType=0x" + ftype.ToString("X") + ").");
        }
        if (!GetFileInformationByHandle(handle, out BY_HANDLE_FILE_INFORMATION info)) {
            int err = Marshal.GetLastWin32Error();
            throw new IOException("Security violation: GetFileInformationByHandle failed on lock handle (Win32 error " + err + ").");
        }
        const uint FILE_ATTRIBUTE_DIRECTORY = 0x00000010;
        const uint FILE_ATTRIBUTE_DEVICE = 0x00000040;
        const uint FILE_ATTRIBUTE_REPARSE_POINT = 0x00000400;
        if ((info.FileAttributes & (FILE_ATTRIBUTE_DIRECTORY | FILE_ATTRIBUTE_DEVICE | FILE_ATTRIBUTE_REPARSE_POINT)) != 0) {
            throw new IOException("Security violation: lock handle attributes (0x" + info.FileAttributes.ToString("X") + ") indicate directory, reparse point, or device.");
        }
        if (info.NumberOfLinks != 1) {
            throw new IOException("Security violation: lock file '" + expectedLockPath + "' has ambiguous hard-link count (" + info.NumberOfLinks + ", expected 1); refusing to truncate or write.");
        }
        var sb = new StringBuilder(1024);
        uint len = GetFinalPathNameByHandleW(handle, sb, (uint)sb.Capacity, 0);
        if (len == 0) {
            int err = Marshal.GetLastWin32Error();
            throw new IOException("Security violation: GetFinalPathNameByHandleW failed on lock handle (Win32 error " + err + ").");
        }
        if (len >= sb.Capacity) {
            sb = new StringBuilder((int)len + 4);
            len = GetFinalPathNameByHandleW(handle, sb, (uint)sb.Capacity, 0);
            if (len == 0) {
                int err = Marshal.GetLastWin32Error();
                throw new IOException("Security violation: GetFinalPathNameByHandleW failed on lock handle (Win32 error " + err + ").");
            }
        }
        string res = sb.ToString();
        if (res.StartsWith(@"\\?\UNC\", StringComparison.OrdinalIgnoreCase)) {
            res = @"\\" + res.Substring(8);
        } else if (res.StartsWith(@"\\?\", StringComparison.Ordinal)) {
            res = res.Substring(4);
        }
        string physLock = res.TrimEnd('\\', '/').ToLowerInvariant();
        string physRoot = GetFinalPhysicalPath(expectedRootPath).ToLowerInvariant();
        string parentDir = Path.GetDirectoryName(Path.GetFullPath(expectedLockPath)) ?? "";
        string physExp = Path.Combine(GetFinalPhysicalPath(parentDir), Path.GetFileName(expectedLockPath)).TrimEnd('\\', '/').ToLowerInvariant();
        if (!string.Equals(physLock, physExp, StringComparison.Ordinal) ||
            !physLock.StartsWith(physRoot + Path.DirectorySeparatorChar, StringComparison.Ordinal)) {
            throw new IOException("Security violation: open lock handle resolved outside expected lock path ('" + physLock + "' vs '" + physExp + "').");
        }
    }

    public static void AssertValidPe64Bytes(byte[] bytes, string label) {
        if (bytes == null || bytes.Length < 256) {
            int len = bytes == null ? 0 : bytes.Length;
            throw new FormatException("Invalid PE64 executable '" + label + "': file too small (" + len + " bytes, minimum 256).");
        }
        if (bytes[0] != 0x4D || bytes[1] != 0x5A) {
            throw new FormatException("Invalid PE64 executable '" + label + "': missing MZ DOS header signature.");
        }
        uint peOff = BitConverter.ToUInt32(bytes, 0x3C);
        if (peOff < 0x40 || peOff + 26 > (uint)bytes.Length) {
            throw new FormatException("Invalid PE64 executable '" + label + "': e_lfanew out of bounds (" + peOff + ").");
        }
        int p = (int)peOff;
        if (bytes[p] != 0x50 || bytes[p + 1] != 0x45 || bytes[p + 2] != 0x00 || bytes[p + 3] != 0x00) {
            throw new FormatException("Invalid PE64 executable '" + label + "': missing PE\\0\\0 signature.");
        }
        ushort machine = BitConverter.ToUInt16(bytes, p + 4);
        if (machine != 0x8664) {
            throw new FormatException("Invalid PE64 executable '" + label + "': unexpected COFF machine 0x" + machine.ToString("X4") + " (expected 0x8664 AMD64).");
        }
        ushort optMagic = BitConverter.ToUInt16(bytes, p + 24);
        if (optMagic != 0x020B) {
            throw new FormatException("Invalid PE64 executable '" + label + "': unexpected OptionalHeader magic 0x" + optMagic.ToString("X4") + " (expected 0x020B PE32+).");
        }
    }

    public static void AssertValidPe64(string path) {
        byte[] bytes = File.ReadAllBytes(path);
        AssertValidPe64Bytes(bytes, path);
    }

    private static readonly Regex PassStatusRx = new Regex(@"^(?i)(?:ok|pass|passed|success|clean|verified)$", RegexOptions.Compiled);
    private static readonly Regex CamelSplit1Rx = new Regex(@"([a-z0-9])([A-Z])", RegexOptions.Compiled);
    private static readonly Regex CamelSplit2Rx = new Regex(@"([A-Z]+)([A-Z][a-z])", RegexOptions.Compiled);
    private static readonly Regex SepNormRx = new Regex(@"[^a-z0-9]+", RegexOptions.Compiled);
    // R10-B1: Sole canonical fence MUST open at column 0 (0 leading spaces — mathematically impossible inside CommonMark <li> or <blockquote>)!
    private static readonly Regex Col0FenceOpenRx = new Regex(@"^(`{3,}|~{3,})([^\n]*)$", RegexOptions.Compiled);
    private static readonly Regex IndentedFenceOpenRx = new Regex(@"^ {1,3}(`{3,}|~{3,})([^\n]*)$", RegexOptions.Compiled);
    private static readonly Regex ContainerPrefixStripRx = new Regex(@"^(?:[ \t]*>[ \t]?|[ \t]*(?:[-*+]|\d+[.)])[ \t]+)+", RegexOptions.Compiled);
    private static readonly Regex QuoteStripRx = new Regex(@"^(?:[ \t]*>[ \t]?)+", RegexOptions.Compiled);
    private static readonly Regex AnyFenceOpenRx = new Regex(@"^[ \t]*(`{3,}|~{3,})([^\n]*)$", RegexOptions.Compiled);
    private static readonly Regex JsonLangTokenRx = new Regex(@"^(?i)json(?:c|5)?$", RegexOptions.Compiled);

    private static readonly HashSet<string> PositiveBoolOrCountKeys = new HashSet<string>(StringComparer.Ordinal) {
        "ok", "pass", "passed", "success", "clean", "verified", "all_passed", "fixed_point_ok", "parity_ok"
    };
    private static readonly HashSet<string> ZeroLeakBoolKeys = new HashSet<string>(StringComparer.Ordinal) {
        "zero_leaks", "no_leaks", "leak_free", "memory_clean"
    };
    private static readonly HashSet<string> NegativeBoolKeys = new HashSet<string>(StringComparer.Ordinal) {
        "has_leaks", "leaks_detected", "has_errors", "has_failures", "is_failed", "aborted", "crashed", "panicked", "timed_out", "timeout"
    };
    private static readonly HashSet<string> FailureCounterKeys = new HashSet<string>(StringComparer.Ordinal) {
        "fail", "failed", "failure", "failures", "fail_count", "failed_count",
        "error", "errors", "error_count",
        "mismatch", "mismatches", "mismatch_count",
        "skip", "skipped", "skip_count", "skipped_count",
        "exit_code", "exitcode", "exit_status", "return_code", "returncode"
    };
    // R11-B2 & R14-B4: Symmetric structured failure/skip/error/timeout/crash/abort/reject counter recognizer!
    private static readonly Regex FailureCounterKeyRx = new Regex(
        @"^(?:(?:tests?|checks?|cases?|runs?|suites?|workloads?|steps?|assertions?|items?|num|total)_)?(?:fail|fails|failed|failure|failures|error|errors|errored|mismatch|mismatches|mismatched|skip|skips|skipped|timeout|timeouts|timed_out|crash|crashed|crashes|abort|aborts|aborted|reject|rejects|rejected|panic|panics|panicked)(?:_(?:count|num|total|tests?|checks?|cases?|runs?|suites?|workloads?|steps?|assertions?|items?))?$",
        RegexOptions.Compiled);
    private static readonly HashSet<string> HtmlVoidTags = new HashSet<string>(StringComparer.OrdinalIgnoreCase) {
        "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source", "track", "wbr"
    };
    private static readonly HashSet<string> HtmlRawTextTags = new HashSet<string>(StringComparer.OrdinalIgnoreCase) {
        "textarea", "title", "xmp", "iframe", "noembed", "noframes", "style", "script", "plaintext"
    };
    // R16-B1 & R16-M3: HTML5 13.2.6.5 foreign-content breakout start tags that exit SVG/MathML back to HTML namespace!
    private static readonly HashSet<string> HtmlForeignBreakoutTags = new HashSet<string>(StringComparer.OrdinalIgnoreCase) {
        "b", "big", "blockquote", "body", "br", "center", "code", "dd", "div", "dl", "dt", "em", "embed", "font",
        "h1", "h2", "h3", "h4", "h5", "h6", "head", "hr", "i", "img", "li", "listing", "menu", "meta", "nobr",
        "ol", "p", "pre", "ruby", "s", "small", "span", "strong", "strike", "sub", "sup", "table", "tt", "u", "ul", "var"
    };
    private static readonly HashSet<string> HtmlInlineContainerTags = new HashSet<string>(StringComparer.OrdinalIgnoreCase) {
        "html", "head", "body", "div", "span", "p", "pre", "details", "summary", "template", "noscript",
        "script", "style", "textarea", "title", "iframe", "object", "svg", "math", "section", "article", "aside",
        "header", "footer", "main", "nav", "blockquote", "figure", "figcaption", "table", "thead", "tbody",
        "tfoot", "tr", "td", "th", "colgroup", "caption", "ul", "ol", "li", "dl", "dt", "dd", "form", "fieldset",
        "legend", "dialog", "datalist", "select", "optgroup", "button", "canvas", "video", "audio", "frameset",
        "marquee", "applet", "picture", "slot", "del", "ins", "center", "xmp", "plaintext", "listing", "noembed", "noframes"
    };
    // R10-B3 & R13-B2: Consistent documented counter sets across ALL tracks, separating boolean status flags from strict integer counts!
    private static readonly HashSet<string> DeclaredTotalCountKeys = new HashSet<string>(StringComparer.Ordinal) {
        "total", "declared_total", "total_tests", "tests_total", "tests_declared", "total_checks", "checks_total", "num_tests", "test_count", "total_cases", "cases_total", "planned", "expected_tests"
    };
    private static readonly HashSet<string> ExecutedBoolOrCountKeys = new HashSet<string>(StringComparer.Ordinal) {
        "executed", "ran"
    };
    private static readonly HashSet<string> ExecutedStrictCountKeys = new HashSet<string>(StringComparer.Ordinal) {
        "run_count", "tests_run", "checks_run", "executed_tests", "executed_count", "cases_run"
    };
    private static readonly HashSet<string> PassedCountKeys = new HashSet<string>(StringComparer.Ordinal) {
        "passed_count", "pass_count", "tests_passed", "passed_tests", "checks_passed", "cases_passed"
    };
    private static readonly HashSet<string> StatusStringKeys = new HashSet<string>(StringComparer.Ordinal) {
        "status", "verdict", "result", "outcome", "overall"
    };
    // R16-M4: Nested leak detection boolean flags MUST strictly be boolean false (never [] or {} or true)!
    private static readonly HashSet<string> NestedLeakBoolFlagKeys = new HashSet<string>(StringComparer.Ordinal) {
        "detected", "found", "present", "occurred", "triggered", "leak_detected", "active_leaks"
    };
    private static readonly Regex HoldoutBracketNameInnerRx = new Regex(@"^[A-Za-z0-9_.:/-]+$", RegexOptions.Compiled);
    private static readonly HashSet<string> BenignTotalAllocCountKeys = new HashSet<string>(StringComparer.Ordinal) {
        "allocations", "allocs", "total_allocations", "total_allocs", "allocations_total", "allocs_total", "alloc_count", "allocated_count", "allocated_blocks"
    };
    private static readonly HashSet<string> BenignFreedAllocCountKeys = new HashSet<string>(StringComparer.Ordinal) {
        "deallocations", "deallocs", "dealloc_count", "freed", "freed_allocations", "freed_allocs", "freed_blocks", "released", "released_allocations", "released_allocs"
    };
    private static readonly HashSet<string> BenignTotalBytesKeys = new HashSet<string>(StringComparer.Ordinal) {
        "total_bytes", "allocated_bytes", "bytes_allocated"
    };
    private static readonly HashSet<string> BenignFreedBytesKeys = new HashSet<string>(StringComparer.Ordinal) {
        "freed_bytes", "bytes_freed", "released_bytes", "bytes_released"
    };
    private static readonly HashSet<string> BenignPeakKeys = new HashSet<string>(StringComparer.Ordinal) {
        "peak_allocations", "peak_allocs", "peak_bytes", "peak_blocks"
    };

    private static readonly Regex LiveQualifierRx = new Regex(@"(?:^|_)(?:live|active|unfreed|outstanding|remaining|in_use|inuse|retained|dangling)(?:$|_)", RegexOptions.Compiled);
    // R15-B5: Include size|total|num in shared unit predicate so live_size, retained_total, dangling_num are classified identically across scalar, nested, and plain-text paths!
    private static readonly Regex MemUnitRx = new Regex(@"(?:^|_)(?:alloc|allocs|allocation|allocations|allocated|byte|bytes|size|total|num|block|blocks|object|objects|chunk|chunks|count|mem|memory|heap|node|nodes|item|items)(?:$|_)", RegexOptions.Compiled);
    // R14-M2 & R15-M1: Disjoint explicit-counter vs pure-container classification so compound numeric keys (live_count, live_bytes, live_blocks, retained_allocations, live_size, retained_total, dangling_num) ALWAYS require strict integer 0 at EVERY depth!
    private static readonly Regex NestedLeakExplicitCounterKeyRx = new Regex(@"(?i)(?:^|_)(?:count|num|total|byte|bytes|size|alloc|allocs|allocation|allocations|allocated|block|blocks)(?:$|_)", RegexOptions.Compiled);
    private static readonly Regex NestedLeakPureContainerKeyRx = new Regex(@"(?i)(?:^|_)(?:mem|memory|heap|live|active|unfreed|outstanding|remaining|retained|dangling|in_use|inuse|leak|leaks|leaked|summary|details|stats|report)(?:$|_)", RegexOptions.Compiled);
    private static readonly Regex NestedLeakCounterKeyRx = new Regex(@"(?i)(?:^|_)(?:count|num|total|byte|bytes|block|blocks|alloc|allocs|allocation|allocations|allocated|size|live|leak|leaks|leaked|unfreed|outstanding|remaining|retained|dangling|object|objects|chunk|chunks|node|nodes|item|items|entry|entries|record|records|addr|addrs|ptr|ptrs|handle|handles)(?:$|_)", RegexOptions.Compiled);
    private static readonly Regex NestedLeakSuspiciousStringRx = new Regex(@"(?i)(?:^\s*$|^\s*0x[0-9a-f]+\s*$|^\s*-?\d+(?:\.\d+)?\s*$|^\s*(?:true|yes)\s*$|\b(?:fail(?:ed|ure)?|error|detected|leak(?:s|ed)?|corrupt|panic|abort)\b)", RegexOptions.Compiled);

    private static string NormalizeTelemetryKey(string key) {
        if (string.IsNullOrEmpty(key)) return "";
        string s = CamelSplit1Rx.Replace(key, "$1_$2");
        s = CamelSplit2Rx.Replace(s, "$1_$2");
        s = SepNormRx.Replace(s.ToLowerInvariant(), "_").Trim('_');
        return s;
    }

    // R14-B5, R15-B5 & R16-B4: Shared normalized live/leak key classifier reused verbatim by BOTH JSON telemetry and plain-text leak log scanning!
    public static bool IsLiveOrLeakCounterKey(string rawKey) {
        string nk = NormalizeTelemetryKey(rawKey);
        if (string.IsNullOrEmpty(nk)) return false;
        if (nk.IndexOf("leak", StringComparison.Ordinal) >= 0) return true;
        if (nk == "live" || nk == "active" || nk == "retained" || nk == "dangling" ||
            nk == "unfreed" || nk == "outstanding" || nk == "remaining" ||
            nk == "in_use" || nk == "inuse" || nk == "live_count") return true;
        return LiveQualifierRx.IsMatch(nk) && MemUnitRx.IsMatch(nk);
    }

    // R15-M4: Shared plain-text leak & lifetime key classifier mirroring JSON telemetry dispatch 1-to-1!
    public static string ClassifyLeakPlainKey(string rawKey) {
        string nk = NormalizeTelemetryKey(rawKey);
        if (string.IsNullOrEmpty(nk)) return "";
        if (BenignTotalAllocCountKeys.Contains(nk)) return "alloc_count";
        if (BenignFreedAllocCountKeys.Contains(nk)) return "freed_count";
        if (BenignTotalBytesKeys.Contains(nk)) return "alloc_bytes";
        if (BenignFreedBytesKeys.Contains(nk)) return "freed_bytes";
        if (BenignPeakKeys.Contains(nk)) return "peak";
        if (IsLiveOrLeakCounterKey(nk)) return "live_or_leak";
        return "";
    }

    private static int TryFindBalancedJsonEnd(string text, int startIdx) {
        if (startIdx < 0 || startIdx >= text.Length) return -1;
        char openCh = text[startIdx];
        if (openCh != '{' && openCh != '[') return -1;
        var stack = new Stack<char>();
        stack.Push(openCh);
        bool inStr = false;
        bool escaped = false;
        for (int i = startIdx + 1; i < text.Length; i++) {
            char c = text[i];
            if (inStr) {
                if (escaped) {
                    escaped = false;
                } else if (c == '\\') {
                    escaped = true;
                } else if (c == '"') {
                    inStr = false;
                }
                continue;
            }
            if (c == '"') {
                inStr = true;
                continue;
            }
            if (c == '{' || c == '[') {
                stack.Push(c);
            } else if (c == '}' || c == ']') {
                if (stack.Count == 0) return -1;
                char top = stack.Pop();
                if ((c == '}' && top != '{') || (c == ']' && top != '[')) return -1;
                if (stack.Count == 0) return i;
            }
        }
        return -1;
    }

    private static bool ElementContainsDecisionObject(JsonElement el) {
        if (el.ValueKind == JsonValueKind.Array) {
            foreach (var item in el.EnumerateArray()) {
                if (ElementContainsDecisionObject(item)) return true;
            }
            return false;
        }
        if (el.ValueKind != JsonValueKind.Object) return false;
        bool hasVerdict = false;
        bool hasPromoCleared = false;
        bool hasGate = false;
        bool hasMeta = false;
        foreach (var p in el.EnumerateObject()) {
            string kl = (p.Name ?? "").ToLowerInvariant();
            if (kl == "verdict") hasVerdict = true;
            else if (kl == "promotion_cleared") hasPromoCleared = true;
            else if (kl == "gate") hasGate = true;
            else if (kl == "cycle_id" || kl == "schema_version" || kl == "round" || kl == "checkout_root" || kl == "reviewer_model" || kl == "blockers") hasMeta = true;
        }
        if (hasVerdict || hasPromoCleared || (hasGate && hasMeta)) return true;
        foreach (var p in el.EnumerateObject()) {
            if (p.Value.ValueKind == JsonValueKind.Object || p.Value.ValueKind == JsonValueKind.Array) {
                if (ElementContainsDecisionObject(p.Value)) return true;
            }
        }
        return false;
    }

    private static bool ContainsDecisionJsonObject(string text) {
        if (string.IsNullOrEmpty(text)) return false;
        var opts = new JsonDocumentOptions { AllowTrailingCommas = false, CommentHandling = JsonCommentHandling.Disallow };
        for (int i = 0; i < text.Length; i++) {
            char c = text[i];
            if (c != '{' && c != '[') continue;
            int endIdx = TryFindBalancedJsonEnd(text, i);
            if (endIdx < 0) continue;
            string span = text.Substring(i, endIdx - i + 1);
            try {
                using var doc = JsonDocument.Parse(span, opts);
                if (ElementContainsDecisionObject(doc.RootElement)) return true;
                i = endIdx;
            } catch {
                // Malformed outer span: continue scanning at i + 1 so inner valid JSON is still inspected!
            }
        }
        return false;
    }

    private static bool HasJsonInfoToken(string infoTrim) {
        if (string.IsNullOrWhiteSpace(infoTrim)) return false;
        string[] toks = infoTrim.Split(new[] { ' ', '\t' }, StringSplitOptions.RemoveEmptyEntries);
        foreach (string tok in toks) {
            if (JsonLangTokenRx.IsMatch(tok)) return true;
        }
        return false;
    }

    private static bool IsHtmlAsciiWs(char ch) {
        return ch == ' ' || ch == '\t' || ch == '\n' || ch == '\r' || ch == '\f';
    }

    private static bool IsAsciiAlpha(char ch) {
        return (ch >= 'A' && ch <= 'Z') || (ch >= 'a' && ch <= 'z');
    }

    private static bool IsHtmlIntegrationPoint(HtmlElementFrameV17 frame) {
        if (frame == null) return false;
        if (string.Equals(frame.Namespace, "svg", StringComparison.Ordinal)) {
            return string.Equals(frame.Tag, "foreignobject", StringComparison.Ordinal) ||
                   string.Equals(frame.Tag, "desc", StringComparison.Ordinal) ||
                   string.Equals(frame.Tag, "title", StringComparison.Ordinal);
        }
        if (string.Equals(frame.Namespace, "math", StringComparison.Ordinal)) {
            return string.Equals(frame.Tag, "mi", StringComparison.Ordinal) ||
                   string.Equals(frame.Tag, "mo", StringComparison.Ordinal) ||
                   string.Equals(frame.Tag, "mn", StringComparison.Ordinal) ||
                   string.Equals(frame.Tag, "ms", StringComparison.Ordinal) ||
                   string.Equals(frame.Tag, "mtext", StringComparison.Ordinal) ||
                   string.Equals(frame.Tag, "annotation-xml", StringComparison.Ordinal);
        }
        return false;
    }

    private static bool StackContainsTag(Stack<HtmlElementFrameV17> stack, string tag) {
        foreach (var fr in stack) {
            if (string.Equals(fr.Tag, tag, StringComparison.Ordinal)) return true;
        }
        return false;
    }

    // R15-B1, R16-B1 & R16-M3: Exact HTML5 13.2.5 attribute tokenizer tracking self-closing '/>' ONLY immediately before '>' in tag/attribute states (never inside attribute values or '/ >')!
    private static bool ScanHtmlTagAttributes(string text, int startIdx, out int afterGt, out bool hasNonWsAttr, out bool isSelfClosing) {
        int n = text.Length;
        int p = startIdx;
        hasNonWsAttr = false;
        isSelfClosing = false;
        afterGt = n;
        int st = 0; // 0=BeforeAttrName, 1=AttrName, 2=AfterAttrName, 3=BeforeAttrVal, 4=DoubleQuoted, 5=SingleQuoted, 6=Unquoted
        while (p < n) {
            char ch = text[p];
            switch (st) {
                case 0:
                    if (ch == '>') { afterGt = p + 1; return true; }
                    if (ch == '/') {
                        if (p + 1 < n && text[p + 1] == '>') {
                            isSelfClosing = true;
                            afterGt = p + 2;
                            return true;
                        }
                        p++;
                        break;
                    }
                    if (IsHtmlAsciiWs(ch)) { p++; break; }
                    hasNonWsAttr = true;
                    st = 1;
                    p++;
                    break;
                case 1:
                    if (ch == '>') { afterGt = p + 1; return true; }
                    if (ch == '=') { st = 3; p++; break; }
                    if (ch == '/') {
                        if (p + 1 < n && text[p + 1] == '>') {
                            isSelfClosing = true;
                            afterGt = p + 2;
                            return true;
                        }
                        st = 0;
                        p++;
                        break;
                    }
                    if (IsHtmlAsciiWs(ch)) { st = 2; p++; break; }
                    p++;
                    break;
                case 2:
                    if (ch == '>') { afterGt = p + 1; return true; }
                    if (ch == '=') { st = 3; p++; break; }
                    if (IsHtmlAsciiWs(ch)) { p++; break; }
                    if (ch == '/') {
                        if (p + 1 < n && text[p + 1] == '>') {
                            isSelfClosing = true;
                            afterGt = p + 2;
                            return true;
                        }
                        st = 0;
                        p++;
                        break;
                    }
                    hasNonWsAttr = true;
                    st = 1;
                    p++;
                    break;
                case 3:
                    if (ch == '>') { afterGt = p + 1; return true; }
                    if (IsHtmlAsciiWs(ch)) { p++; break; }
                    if (ch == '"') { st = 4; p++; break; }
                    if (ch == '\'') { st = 5; p++; break; }
                    st = 6;
                    p++;
                    break;
                case 4:
                    if (ch == '"') { st = 0; }
                    p++;
                    break;
                case 5:
                    if (ch == '\'') { st = 0; }
                    p++;
                    break;
                case 6:
                    if (ch == '>') { afterGt = p + 1; return true; }
                    if (IsHtmlAsciiWs(ch)) { st = 0; p++; break; }
                    p++;
                    break;
            }
        }
        return false;
    }

    // R12-B1, R13-B1, R14-B1, R14-M1, R15-B1, R16-B1 & R16-M3: Full HTML5 namespace + integration-point + foreign-breakout + self-closing + arbitrary HTML5 tag-name + irreversible raw-text end-tag + unclosed-tag-state lexer!
    public static void ScanHtmlTagsIntoState(string text, bool knownHtmlBlock, HtmlScanStateV17 state) {
        if (string.IsNullOrEmpty(text) || state == null) return;
        if (state.InUnclosedTag) return;
        Stack<HtmlElementFrameV17> openTags = state.OpenTags;
        int n = text.Length;
        int i = 0;
        while (i < n) {
            // HTML5 RCDATA / Raw-Text / Plaintext state: irreversible commit on first valid '</tagname' followed by ws/'/'/'>' (HTML5 13.2.5.13 — NEVER restart inside an unfinished attribute quote)!
            if (state.ActiveRawTextTag != null) {
                if (string.Equals(state.ActiveRawTextTag, "plaintext", StringComparison.Ordinal)) {
                    i = n;
                    continue;
                }
                string needle = "</" + state.ActiveRawTextTag;
                int searchFrom = i;
                int matchedCloseEnd = -1;
                bool hitUnclosedEndTag = false;
                while (searchFrom < n) {
                    int idx = text.IndexOf(needle, searchFrom, StringComparison.OrdinalIgnoreCase);
                    if (idx < 0) break;
                    int afterName = idx + needle.Length;
                    if (afterName < n && (text[afterName] == '>' || text[afterName] == '/' || IsHtmlAsciiWs(text[afterName]))) {
                        if (ScanHtmlTagAttributes(text, afterName, out int closeEnd, out _, out _)) {
                            matchedCloseEnd = closeEnd;
                        } else {
                            hitUnclosedEndTag = true;
                        }
                        break;
                    }
                    searchFrom = idx + 2;
                }
                if (hitUnclosedEndTag) {
                    openTags.Push(new HtmlElementFrameV17("!unclosed-tag", "html"));
                    state.InUnclosedTag = true;
                    i = n;
                    continue;
                }
                if (matchedCloseEnd < 0) {
                    i = n;
                    continue;
                }
                if (openTags.Count > 0 && string.Equals(openTags.Peek().Tag, state.ActiveRawTextTag, StringComparison.Ordinal)) {
                    openTags.Pop();
                }
                state.ActiveRawTextTag = null;
                i = matchedCloseEnd;
                continue;
            }
            // HTML5 open foreign CDATA state: closes at ']]>'!
            if (state.InCdata) {
                int closeIdx = text.IndexOf("]]>", i, StringComparison.Ordinal);
                if (closeIdx < 0) {
                    i = n;
                    continue;
                }
                if (openTags.Count > 0 && string.Equals(openTags.Peek().Tag, "![cdata[", StringComparison.Ordinal)) {
                    openTags.Pop();
                }
                state.InCdata = false;
                i = closeIdx + 3;
                continue;
            }
            // HTML5 open comment state: closes at earliest of '-->' or '--!>'!
            if (state.InComment) {
                int c1 = text.IndexOf("-->", i, StringComparison.Ordinal);
                int c2 = text.IndexOf("--!>", i, StringComparison.Ordinal);
                int closeEnd = -1;
                if (c1 >= 0 && (c2 < 0 || c1 <= c2)) closeEnd = c1 + 3;
                else if (c2 >= 0) closeEnd = c2 + 4;
                if (closeEnd < 0) {
                    i = n;
                    continue;
                }
                if (openTags.Count > 0 && string.Equals(openTags.Peek().Tag, "!--", StringComparison.Ordinal)) {
                    openTags.Pop();
                }
                state.InComment = false;
                i = closeEnd;
                continue;
            }
            // HTML5 open bogus comment state: closes at FIRST '>'!
            if (state.InBogusComment) {
                int gt = text.IndexOf('>', i);
                if (gt < 0) {
                    i = n;
                    continue;
                }
                if (openTags.Count > 0 && string.Equals(openTags.Peek().Tag, "!bogus", StringComparison.Ordinal)) {
                    openTags.Pop();
                }
                state.InBogusComment = false;
                i = gt + 1;
                continue;
            }
            if (text[i] != '<') {
                i++;
                continue;
            }
            // HTML5 comment: handle abrupt '<!-->' / '<!--->' and earliest of '-->' or '--!>'!
            if (i + 3 < n && text[i + 1] == '!' && text[i + 2] == '-' && text[i + 3] == '-') {
                if (i + 4 < n && text[i + 4] == '>') {
                    i += 5;
                    continue;
                }
                if (i + 5 < n && text[i + 4] == '-' && text[i + 5] == '>') {
                    i += 6;
                    continue;
                }
                int c1 = text.IndexOf("-->", i + 4, StringComparison.Ordinal);
                int c2 = text.IndexOf("--!>", i + 4, StringComparison.Ordinal);
                int closeEnd = -1;
                if (c1 >= 0 && (c2 < 0 || c1 <= c2)) closeEnd = c1 + 3;
                else if (c2 >= 0) closeEnd = c2 + 4;
                if (closeEnd >= 0) {
                    i = closeEnd;
                } else {
                    openTags.Push(new HtmlElementFrameV17("!--", "html"));
                    state.InComment = true;
                    i = n;
                }
                continue;
            }
            // HTML5 CDATA: true CDATA (closing at ']]>') ONLY in foreign content (NOT at HTML integration points!); otherwise bogus comment closing at FIRST '>'!
            if (i + 8 < n && string.Compare(text, i, "<![CDATA[", 0, 9, StringComparison.Ordinal) == 0) {
                bool inForeignCdata = openTags.Count > 0 &&
                    !string.Equals(openTags.Peek().Namespace, "html", StringComparison.Ordinal) &&
                    !IsHtmlIntegrationPoint(openTags.Peek());
                if (inForeignCdata) {
                    int closeIdx = text.IndexOf("]]>", i + 9, StringComparison.Ordinal);
                    if (closeIdx >= 0) {
                        i = closeIdx + 3;
                    } else {
                        openTags.Push(new HtmlElementFrameV17("![cdata[", "foreign"));
                        state.InCdata = true;
                        i = n;
                    }
                } else {
                    int gt = text.IndexOf('>', i + 9);
                    if (gt >= 0) {
                        i = gt + 1;
                    } else {
                        openTags.Push(new HtmlElementFrameV17("!bogus", "html"));
                        state.InBogusComment = true;
                        i = n;
                    }
                }
                continue;
            }
            // HTML5 processing instruction '<?': ALWAYS a bogus comment closing at FIRST '>' (NOT '?>')!
            if (i + 1 < n && text[i + 1] == '?') {
                int gt = text.IndexOf('>', i + 2);
                if (gt >= 0) {
                    i = gt + 1;
                } else {
                    openTags.Push(new HtmlElementFrameV17("!bogus", "html"));
                    state.InBogusComment = true;
                    i = n;
                }
                continue;
            }
            // HTML5 DOCTYPE / bogus markup declaration '<!': closes at FIRST '>'!
            if (i + 1 < n && text[i + 1] == '!') {
                int gt = text.IndexOf('>', i + 2);
                if (gt >= 0) {
                    i = gt + 1;
                } else {
                    if (knownHtmlBlock) {
                        openTags.Push(new HtmlElementFrameV17("!bogus", "html"));
                        state.InBogusComment = true;
                    }
                    i = n;
                }
                continue;
            }
            int p = i + 1;
            bool isClosing = false;
            if (p < n && text[p] == '/') {
                isClosing = true;
                p++;
                if (p < n && text[p] == '>') {
                    i = p + 1;
                    continue;
                }
                if (p < n && !IsAsciiAlpha(text[p])) {
                    int gt = text.IndexOf('>', p);
                    if (gt >= 0) {
                        i = gt + 1;
                    } else if (knownHtmlBlock) {
                        openTags.Push(new HtmlElementFrameV17("!bogus", "html"));
                        state.InBogusComment = true;
                        i = n;
                    } else {
                        i++;
                    }
                    continue;
                }
            }
            if (p >= n || !IsAsciiAlpha(text[p])) {
                i++;
                continue;
            }
            // R16-B1: HTML5 13.2.5.8 tag-name state reads ANY non-whitespace non-'/' non-'>' non-NUL character (covers dot, underscore, Unicode custom tags like <x-review.note hidden>, <x_review hidden>, <review中 hidden>)!
            int nameStart = p;
            while (p < n && !IsHtmlAsciiWs(text[p]) && text[p] != '/' && text[p] != '>' && text[p] != '\0') {
                p++;
            }
            string tag = text.Substring(nameStart, p - nameStart).ToLowerInvariant();
            bool foundEnd = ScanHtmlTagAttributes(text, p, out int afterGt, out bool hasNonWsAttr, out bool isSelfClosing);
            bool inAnyForeignStack = openTags.Count > 0 && !string.Equals(openTags.Peek().Namespace, "html", StringComparison.Ordinal);
            bool inForeignNow = inAnyForeignStack && !IsHtmlIntegrationPoint(openTags.Peek());
            // R14-B1, R14-M1, R15-B1 & R16-B1: Never apply prose generic-type skip (Option<i64>) inside known HTML blocks OR inside any open SVG/MathML element; preserve matching closers, nested same-tag openings, raw-text elements, containers, and attributed tags!
            bool isRawTextTag = HtmlRawTextTags.Contains(tag);
            bool matchesOpenTop = isClosing && openTags.Count > 0 && string.Equals(openTags.Peek().Tag, tag, StringComparison.Ordinal);
            bool nestedSameOpen = !isClosing && StackContainsTag(openTags, tag);
            if (!knownHtmlBlock && !inAnyForeignStack && !matchesOpenTop && !nestedSameOpen && !isRawTextTag && !HtmlInlineContainerTags.Contains(tag) && !hasNonWsAttr) {
                i = foundEnd ? afterGt : (i + 1);
                continue;
            }
            // R16-B1: Any unclosed start OR end tag (even void <input title=" or closing </a title=") inside a raw HTML block enters permanent unclosed-tag state!
            if (!foundEnd) {
                if (knownHtmlBlock) {
                    openTags.Push(new HtmlElementFrameV17("!unclosed-tag", "html"));
                    state.InUnclosedTag = true;
                    i = n;
                    continue;
                }
                i++;
                continue;
            }
            i = afterGt;
            if (tag == "style" || tag == "script" || tag == "noscript") {
                throw new FormatException("Astra response contains forbidden raw HTML <" + tag + "> element; review decisions must not rely on CSS/script/noscript HTML blocks.");
            }
            if (isClosing) {
                // Strict LIFO exact-top pop ONLY (defeats mismatched <p><div hidden></p> and <svg><title><div hidden>x</title></svg>!)
                if (openTags.Count > 0 && string.Equals(openTags.Peek().Tag, tag, StringComparison.Ordinal)) {
                    openTags.Pop();
                }
                continue;
            }
            // Start tag dispatch with HTML5 namespace + integration-point + foreign-breakout + foreign self-closing semantics!
            if (!inForeignNow) {
                // HTML insertion context (empty stack, HTML element, OR HTML integration point such as <svg><title>/<desc>/<foreignObject>, <math><mi|mo|mn|ms|mtext|annotation-xml>)!
                if (tag == "svg" || tag == "math") {
                    if (!isSelfClosing) {
                        openTags.Push(new HtmlElementFrameV17(tag, tag));
                    }
                    continue;
                }
                if (HtmlVoidTags.Contains(tag)) {
                    continue;
                }
                // HTML5 ignores self-closing '/>' on normal HTML elements (so <div hidden/> remains open and rejected!)
                openTags.Push(new HtmlElementFrameV17(tag, "html"));
                if (isRawTextTag) {
                    state.ActiveRawTextTag = tag;
                }
            } else {
                // Foreign content (<svg>/<math> child, NOT an integration point): check HTML5 13.2.6.5 breakout start tags first!
                if (HtmlForeignBreakoutTags.Contains(tag)) {
                    while (openTags.Count > 0 &&
                           !string.Equals(openTags.Peek().Namespace, "html", StringComparison.Ordinal) &&
                           !IsHtmlIntegrationPoint(openTags.Peek())) {
                        openTags.Pop();
                    }
                    if (!HtmlVoidTags.Contains(tag)) {
                        openTags.Push(new HtmlElementFrameV17(tag, "html"));
                        if (isRawTextTag) {
                            state.ActiveRawTextTag = tag;
                        }
                    }
                    continue;
                }
                // Foreign elements respect self-closing '/>' (e.g. <svg><path d="M0 0" /></svg>) and do NOT enter HTML raw-text mode!
                if (!isSelfClosing) {
                    openTags.Push(new HtmlElementFrameV17(tag, openTags.Peek().Namespace));
                }
            }
        }
    }

    public static bool IsDecisionRelevantFenceBody(string bodyRaw, string infoFull) {
        string bodyTrim = (bodyRaw ?? "").Trim();
        string infoTrim = (infoFull ?? "").Trim();
        bool hasJsonInfo = HasJsonInfoToken(infoTrim);
        bool looksJsonContainer = (bodyTrim.StartsWith("{") && bodyTrim.EndsWith("}")) || (bodyTrim.StartsWith("[") && bodyTrim.EndsWith("]"));
        bool isUnlabeledJson = string.IsNullOrEmpty(infoTrim) && looksJsonContainer;
        bool hasEmbeddedDecision = ContainsDecisionJsonObject(bodyRaw ?? "");
        return hasJsonInfo || isUnlabeledJson || hasEmbeddedDecision;
    }

    public static void AssertNoCompetingDecisionOutsideSpan(string normText, int spanStart, int spanEnd) {
        char[] remChars = normText.ToCharArray();
        int spStart = Math.Max(0, spanStart);
        int spEnd = Math.Min(remChars.Length - 1, spanEnd);
        for (int k = spStart; k <= spEnd; k++) {
            if (remChars[k] != '\n') remChars[k] = ' ';
        }
        string remainderRaw = new string(remChars);
        var unquotedLines = new List<string>();
        var uncontainerizedLines = new List<string>();
        foreach (string rln in remainderRaw.Split('\n')) {
            string contStripped = ContainerPrefixStripRx.Replace(rln, "");
            foreach (string probeLn in new[] { rln, contStripped }) {
                var nm = AnyFenceOpenRx.Match(probeLn);
                if (nm.Success) {
                    string delim = nm.Groups[1].Value;
                    string info = nm.Groups[2].Value.Trim();
                    if (!(delim[0] == '`' && info.IndexOf('`') >= 0) && HasJsonInfoToken(info)) {
                        throw new FormatException("Astra response contains multiple/nested fenced JSON/decision blocks (must contain exactly one top-level canonical ```json decision block).");
                    }
                }
            }
            unquotedLines.Add(QuoteStripRx.Replace(rln, ""));
            uncontainerizedLines.Add(contStripped);
        }
        string remainderUnquoted = string.Join("\n", unquotedLines);
        string remainderUncontainerized = string.Join("\n", uncontainerizedLines);
        if (ContainsDecisionJsonObject(remainderRaw) || ContainsDecisionJsonObject(remainderUnquoted) || ContainsDecisionJsonObject(remainderUncontainerized)) {
            throw new FormatException("Astra response contains multiple/competing fenced JSON/decision blocks or embedded decision objects (must contain exactly one top-level canonical ```json decision block).");
        }
    }

    private static bool IsStrictNonNegInt(JsonElement v, out long val) {
        val = 0;
        if (v.ValueKind != JsonValueKind.Number) return false;
        string raw = v.GetRawText();
        if (raw.IndexOf('.') >= 0 || raw.IndexOf('e') >= 0 || raw.IndexOf('E') >= 0) return false;
        return v.TryGetInt64(out val) && val >= 0;
    }

    private static void WalkTelemetryJsonElement(JsonElement el, string trackName, string logPath, bool isLeakTrack, bool insideLeakObj, StreamJsonInspectionResultV17 result, int spanCharOffset, ref int subOrder, ref int seqPos) {
        if (el.ValueKind == JsonValueKind.Array) {
            foreach (var item in el.EnumerateArray()) {
                if (item.ValueKind == JsonValueKind.String) {
                    string sv = item.GetString() ?? "";
                    if (!string.IsNullOrWhiteSpace(sv)) {
                        result.ExtractedStrings.Add(sv);
                        result.ExtractedStringSpans.Add(new ExtractedStringSpanV17 { CharOffset = spanCharOffset, SubOrder = subOrder++, Text = sv });
                    }
                } else {
                    WalkTelemetryJsonElement(item, trackName, logPath, isLeakTrack, insideLeakObj, result, spanCharOffset, ref subOrder, ref seqPos);
                }
            }
            return;
        }
        if (el.ValueKind != JsonValueKind.Object) return;
        string prefix = isLeakTrack ? ("Leak track '" + trackName + "'") : ("Verification track '" + trackName + "' log (" + logPath + ")");

        long? objAllocCount = null; int objAllocCountPos = -1; int objAllocCountSub = -1;
        long? objFreedCount = null; int objFreedCountPos = -1; int objFreedCountSub = -1;
        long? objAllocBytes = null; int objAllocBytesPos = -1; int objAllocBytesSub = -1;
        long? objFreedBytes = null; int objFreedBytesPos = -1; int objFreedBytesSub = -1;
        long? objTotal = null; int objTotalPos = -1;
        long? objExec = null; int objExecPos = -1;
        long? objPassed = null; int objPassedPos = -1;

        foreach (var p in el.EnumerateObject()) {
            string k = p.Name ?? "";
            string nk = NormalizeTelemetryKey(k);
            JsonElement v = p.Value;

            // R10-B4 & R16-B5: Collect EVERY non-empty string value inside structured JSON with exact (CharOffset, SubOrder) stream provenance!
            if (v.ValueKind == JsonValueKind.String) {
                string svAll = v.GetString() ?? "";
                if (!string.IsNullOrWhiteSpace(svAll)) {
                    result.ExtractedStrings.Add(svAll);
                    result.ExtractedStringSpans.Add(new ExtractedStringSpanV17 { CharOffset = spanCharOffset, SubOrder = subOrder++, Text = svAll });
                }
            }

            // R11-B5, R13-B4 & R16-M4: Leak-context rules MUST run FIRST — BEFORE ALL generic status/counter/positive/lifetime dispatch, enforcing strict field types at EVERY depth!
            if (isLeakTrack && insideLeakObj) {
                if (ZeroLeakBoolKeys.Contains(nk) || PositiveBoolOrCountKeys.Contains(nk)) {
                    if (v.ValueKind != JsonValueKind.True) {
                        throw new FormatException(prefix + " reported non-true nested leak status flag ('" + k + "'=" + v.GetRawText() + ") in '" + logPath + "'.");
                    }
                    continue;
                }
                // R16-M4: Explicit nested leak detection flags (detected, found, present, etc.) MUST be strictly boolean false (NEVER [], {}, true, or string)!
                if (NestedLeakBoolFlagKeys.Contains(nk)) {
                    if (v.ValueKind != JsonValueKind.False) {
                        throw new FormatException(prefix + " reported malformed or truthy nested leak detection flag ('" + k + "'=" + v.GetRawText() + ") in '" + logPath + "'.");
                    }
                    continue;
                }
                if (NegativeBoolKeys.Contains(nk)) {
                    bool allowZeroNum = string.Equals(nk, "timeout", StringComparison.Ordinal) && v.ValueKind == JsonValueKind.Number && string.Equals(v.GetRawText(), "0", StringComparison.Ordinal);
                    if (v.ValueKind != JsonValueKind.False && !allowZeroNum) {
                        throw new FormatException(prefix + " reported nested leak failure flag ('" + k + "'=" + v.GetRawText() + ") in '" + logPath + "'.");
                    }
                    continue;
                }
                if (StatusStringKeys.Contains(nk)) {
                    if (v.ValueKind == JsonValueKind.String) {
                        if (!PassStatusRx.IsMatch(v.GetString() ?? "")) {
                            throw new FormatException(prefix + " reported non-passing nested leak status ('" + k + "'=" + v.GetRawText() + ") in '" + logPath + "'.");
                        }
                        continue;
                    }
                    if (v.ValueKind == JsonValueKind.True) { continue; }
                    // R16-M4: Only 'result' inside a leak object may hold an empty result-list []; status/verdict/outcome/overall NEVER accept arrays or empty objects!
                    if (string.Equals(nk, "result", StringComparison.Ordinal) && v.ValueKind == JsonValueKind.Array && v.GetArrayLength() == 0) { continue; }
                    if (v.ValueKind == JsonValueKind.Object) {
                        int propCountSt = 0;
                        foreach (var _ in v.EnumerateObject()) { propCountSt++; break; }
                        if (propCountSt == 0) {
                            throw new FormatException(prefix + " reported empty nested leak status object ('" + k + "'={}) in '" + logPath + "'.");
                        }
                        WalkTelemetryJsonElement(v, trackName, logPath, isLeakTrack, true, result, spanCharOffset, ref subOrder, ref seqPos);
                        continue;
                    }
                    throw new FormatException(prefix + " reported nonzero/non-empty or malformed nested leak status field ('" + k + "'=" + v.GetRawText() + ") in '" + logPath + "'.");
                }
                // R14-M2: Explicit numeric counter keys (count, bytes, live_count, live_bytes, retained_allocations, etc.) ALWAYS require strict integer 0 (NEVER an object/array/bool/string)!
                if (NestedLeakExplicitCounterKeyRx.IsMatch(nk)) {
                    if (v.ValueKind == JsonValueKind.Number) {
                        if (!string.Equals(v.GetRawText(), "0", StringComparison.Ordinal)) {
                            throw new FormatException(prefix + " reported nonzero nested structured JSON leak counter ('" + k + "'=" + v.GetRawText() + ") in '" + logPath + "'.");
                        }
                    } else {
                        throw new FormatException(prefix + " reported malformed or nonzero nested structured JSON leak counter ('" + k + "'=" + v.GetRawText() + ") in '" + logPath + "'.");
                    }
                    continue;
                }
                // Pure container keys (live, retained, dangling, memory, heap, leaks, etc. — WITHOUT numeric counter suffix) accept non-empty objects, empty arrays, or integer 0!
                if (NestedLeakPureContainerKeyRx.IsMatch(nk)) {
                    if (v.ValueKind == JsonValueKind.Object) {
                        int propCount = 0;
                        foreach (var _ in v.EnumerateObject()) { propCount++; break; }
                        if (propCount == 0) {
                            throw new FormatException(prefix + " reported malformed or nonzero nested structured JSON leak counter ('" + k + "'={}) in '" + logPath + "'.");
                        }
                        WalkTelemetryJsonElement(v, trackName, logPath, isLeakTrack, true, result, spanCharOffset, ref subOrder, ref seqPos);
                    } else if (v.ValueKind == JsonValueKind.Array) {
                        if (v.GetArrayLength() > 0) {
                            throw new FormatException(prefix + " reported non-empty nested structured JSON leak array ('" + k + "', count=" + v.GetArrayLength() + ") in '" + logPath + "'.");
                        }
                    } else if (v.ValueKind == JsonValueKind.Number) {
                        if (!string.Equals(v.GetRawText(), "0", StringComparison.Ordinal)) {
                            throw new FormatException(prefix + " reported nonzero nested structured JSON leak counter ('" + k + "'=" + v.GetRawText() + ") in '" + logPath + "'.");
                        }
                    } else {
                        throw new FormatException(prefix + " reported malformed or nonzero nested structured JSON leak counter ('" + k + "'=" + v.GetRawText() + ") in '" + logPath + "'.");
                    }
                    continue;
                }
                if (v.ValueKind == JsonValueKind.Number) {
                    if (!string.Equals(v.GetRawText(), "0", StringComparison.Ordinal)) {
                        throw new FormatException(prefix + " reported nonzero nested structured JSON leak counter ('" + k + "'=" + v.GetRawText() + ") in '" + logPath + "'.");
                    }
                } else if (v.ValueKind == JsonValueKind.Array) {
                    if (v.GetArrayLength() > 0) {
                        throw new FormatException(prefix + " reported non-empty nested structured JSON leak array ('" + k + "', count=" + v.GetArrayLength() + ") in '" + logPath + "'.");
                    }
                } else if (v.ValueKind == JsonValueKind.Object) {
                    WalkTelemetryJsonElement(v, trackName, logPath, isLeakTrack, true, result, spanCharOffset, ref subOrder, ref seqPos);
                } else if (v.ValueKind == JsonValueKind.False) {
                    if (NestedLeakCounterKeyRx.IsMatch(nk)) {
                        throw new FormatException(prefix + " reported malformed or nonzero nested structured JSON leak counter ('" + k + "'=false) in '" + logPath + "'.");
                    }
                    // ok ONLY for non-counter boolean flags like detected: false / present: false
                } else if (v.ValueKind == JsonValueKind.String) {
                    string svNested = (v.GetString() ?? "").Trim();
                    if (NestedLeakCounterKeyRx.IsMatch(nk) || NestedLeakSuspiciousStringRx.IsMatch(svNested)) {
                        throw new FormatException(prefix + " reported malformed or nonzero nested structured JSON leak field ('" + k + "'=" + v.GetRawText() + ") in '" + logPath + "'.");
                    }
                } else {
                    throw new FormatException(prefix + " reported malformed/truthy nested structured JSON leak value ('" + k + "'=" + v.GetRawText() + ") in '" + logPath + "'.");
                }
                continue;
            }

            if (PositiveBoolOrCountKeys.Contains(nk)) {
                if (v.ValueKind == JsonValueKind.True) {
                    // ok
                } else if (v.ValueKind == JsonValueKind.Number) {
                    if (nk == "passed" || nk == "pass") {
                        if (!IsStrictNonNegInt(v, out long pv) || pv <= 0) {
                            throw new FormatException(prefix + " reported non-passing/malformed structured pass count ('" + k + "'=" + v.GetRawText() + ") in '" + logPath + "'.");
                        }
                        if (objPassed.HasValue && objPassed.Value != pv) {
                            throw new FormatException(prefix + " reported conflicting structured pass counts (" + objPassed.Value + " vs '" + k + "'=" + pv + ") in '" + logPath + "'.");
                        }
                        if (!objPassed.HasValue) objPassedPos = seqPos++;
                        objPassed = pv;
                    } else if (!v.TryGetDouble(out double d) || double.IsNaN(d) || double.IsInfinity(d) || d <= 0.0) {
                        throw new FormatException(prefix + " reported non-passing structured telemetry ('" + k + "'=" + v.GetRawText() + ") in '" + logPath + "'.");
                    }
                } else {
                    throw new FormatException(prefix + " reported failure flag ('" + k + "'=" + v.GetRawText() + ") in '" + logPath + "'.");
                }
                continue;
            }
            if (PassedCountKeys.Contains(nk)) {
                if (!IsStrictNonNegInt(v, out long pv) || pv <= 0) {
                    throw new FormatException(prefix + " reported non-passing structured telemetry ('" + k + "'=" + v.GetRawText() + ") in '" + logPath + "'.");
                }
                if (objPassed.HasValue && objPassed.Value != pv) {
                    throw new FormatException(prefix + " reported conflicting structured pass counts (" + objPassed.Value + " vs '" + k + "'=" + pv + ") in '" + logPath + "'.");
                }
                if (!objPassed.HasValue) objPassedPos = seqPos++;
                objPassed = pv;
                continue;
            }
            if (ZeroLeakBoolKeys.Contains(nk)) {
                if (v.ValueKind != JsonValueKind.True) {
                    throw new FormatException(prefix + " reported non-true zero-leak flag ('" + k + "'=" + v.GetRawText() + ") in '" + logPath + "'.");
                }
                continue;
            }
            if (NegativeBoolKeys.Contains(nk)) {
                bool allowZeroNumTop = string.Equals(nk, "timeout", StringComparison.Ordinal) && v.ValueKind == JsonValueKind.Number && string.Equals(v.GetRawText(), "0", StringComparison.Ordinal);
                if (v.ValueKind == JsonValueKind.False || allowZeroNumTop) {
                    // ok
                } else {
                    throw new FormatException(prefix + " reported structured failure flag ('" + k + "'=" + v.GetRawText() + ") in '" + logPath + "'.");
                }
                continue;
            }
            // R11-B2: Symmetric failure/skip/error/timeout/crash/reject counter validation!
            if (FailureCounterKeys.Contains(nk) || FailureCounterKeyRx.IsMatch(nk)) {
                if (v.ValueKind == JsonValueKind.False) {
                    // ok
                } else if (v.ValueKind == JsonValueKind.Array) {
                    if (v.GetArrayLength() > 0) {
                        throw new FormatException(prefix + " reported non-empty error/failure list ('" + k + "', count=" + v.GetArrayLength() + ") in '" + logPath + "'.");
                    }
                } else if (v.ValueKind == JsonValueKind.Number && string.Equals(v.GetRawText(), "0", StringComparison.Ordinal)) {
                    // ok
                } else {
                    throw new FormatException(prefix + " reported explicit failure field (failure/skip '" + k + "'=" + v.GetRawText() + ") in '" + logPath + "'.");
                }
                continue;
            }
            // R10-B3, R11-B3 & R13-B2: Strict scalar validation AT counter key BEFORE any recursion across ALL tracks (including leak tracks & declared_total)!
            if (DeclaredTotalCountKeys.Contains(nk)) {
                if (IsStrictNonNegInt(v, out long tv) && tv > 0) {
                    if (objTotal.HasValue && objTotal.Value != tv) {
                        throw new FormatException(prefix + " reported conflicting structured total test counts (" + objTotal.Value + " vs '" + k + "'=" + tv + ") in '" + logPath + "'.");
                    }
                    if (!objTotal.HasValue) objTotalPos = seqPos++;
                    objTotal = tv;
                } else {
                    throw new FormatException(prefix + " reported zero/non-scalar/invalid declared total test count ('" + k + "'=" + v.GetRawText() + ") in '" + logPath + "'.");
                }
                continue;
            }
            if (ExecutedStrictCountKeys.Contains(nk)) {
                if (IsStrictNonNegInt(v, out long ev) && ev > 0) {
                    if (objExec.HasValue && objExec.Value != ev) {
                        throw new FormatException(prefix + " reported conflicting structured executed test counts (" + objExec.Value + " vs '" + k + "'=" + ev + ") in '" + logPath + "'.");
                    }
                    if (!objExec.HasValue) objExecPos = seqPos++;
                    objExec = ev;
                } else {
                    throw new FormatException(prefix + " reported non-passing/zero/invalid executed status or count (non-scalar/boolean/invalid '" + k + "'=" + v.GetRawText() + ") in '" + logPath + "'.");
                }
                continue;
            }
            if (ExecutedBoolOrCountKeys.Contains(nk)) {
                if (v.ValueKind == JsonValueKind.True) {
                    // ok (boolean status flag for executed/ran only)
                } else if (IsStrictNonNegInt(v, out long ev) && ev > 0) {
                    if (objExec.HasValue && objExec.Value != ev) {
                        throw new FormatException(prefix + " reported conflicting structured executed test counts (" + objExec.Value + " vs '" + k + "'=" + ev + ") in '" + logPath + "'.");
                    }
                    if (!objExec.HasValue) objExecPos = seqPos++;
                    objExec = ev;
                } else {
                    throw new FormatException(prefix + " reported non-passing/zero/invalid executed status or count (non-scalar/invalid '" + k + "'=" + v.GetRawText() + ") in '" + logPath + "'.");
                }
                continue;
            }
            if (StatusStringKeys.Contains(nk)) {
                if (v.ValueKind == JsonValueKind.String) {
                    if (!PassStatusRx.IsMatch(v.GetString() ?? "")) {
                        throw new FormatException(prefix + " reported explicit failure status ('" + k + "'=" + v.GetRawText() + ") in '" + logPath + "'.");
                    }
                } else if (v.ValueKind == JsonValueKind.True) {
                    // ok
                } else if (v.ValueKind == JsonValueKind.Object) {
                    int propCount = 0;
                    foreach (var _ in v.EnumerateObject()) { propCount++; break; }
                    if (propCount == 0) {
                        throw new FormatException(prefix + " reported empty structured status object ('" + k + "'={}) in '" + logPath + "'.");
                    }
                    WalkTelemetryJsonElement(v, trackName, logPath, isLeakTrack, insideLeakObj, result, spanCharOffset, ref subOrder, ref seqPos);
                } else {
                    throw new FormatException(prefix + " reported non-passing structured status ('" + k + "'=" + v.GetRawText() + ") in '" + logPath + "'.");
                }
                continue;
            }

            if (isLeakTrack) {
                if (BenignTotalAllocCountKeys.Contains(nk)) {
                    if (!IsStrictNonNegInt(v, out long lv)) {
                        throw new FormatException(prefix + " reported malformed lifetime allocation counter ('" + k + "'=" + v.GetRawText() + ") in '" + logPath + "'.");
                    }
                    if (objAllocCount.HasValue && objAllocCount.Value != lv) {
                        throw new FormatException(prefix + " reported conflicting structured JSON allocation counters (" + objAllocCount.Value + " vs '" + k + "'=" + lv + ") in '" + logPath + "'.");
                    }
                    if (!objAllocCount.HasValue) { objAllocCountPos = seqPos++; objAllocCountSub = subOrder++; }
                    objAllocCount = lv;
                    continue;
                }
                if (BenignFreedAllocCountKeys.Contains(nk)) {
                    if (!IsStrictNonNegInt(v, out long lv)) {
                        throw new FormatException(prefix + " reported malformed deallocation counter ('" + k + "'=" + v.GetRawText() + ") in '" + logPath + "'.");
                    }
                    if (objFreedCount.HasValue && objFreedCount.Value != lv) {
                        throw new FormatException(prefix + " reported conflicting structured JSON deallocation counters (" + objFreedCount.Value + " vs '" + k + "'=" + lv + ") in '" + logPath + "'.");
                    }
                    if (!objFreedCount.HasValue) { objFreedCountPos = seqPos++; objFreedCountSub = subOrder++; }
                    objFreedCount = lv;
                    continue;
                }
                if (BenignTotalBytesKeys.Contains(nk)) {
                    if (!IsStrictNonNegInt(v, out long lv)) {
                        throw new FormatException(prefix + " reported malformed total-bytes counter ('" + k + "'=" + v.GetRawText() + ") in '" + logPath + "'.");
                    }
                    if (objAllocBytes.HasValue && objAllocBytes.Value != lv) {
                        throw new FormatException(prefix + " reported conflicting structured JSON allocated-bytes counters (" + objAllocBytes.Value + " vs '" + k + "'=" + lv + ") in '" + logPath + "'.");
                    }
                    if (!objAllocBytes.HasValue) { objAllocBytesPos = seqPos++; objAllocBytesSub = subOrder++; }
                    objAllocBytes = lv;
                    continue;
                }
                if (BenignFreedBytesKeys.Contains(nk)) {
                    if (!IsStrictNonNegInt(v, out long lv)) {
                        throw new FormatException(prefix + " reported malformed freed-bytes counter ('" + k + "'=" + v.GetRawText() + ") in '" + logPath + "'.");
                    }
                    if (objFreedBytes.HasValue && objFreedBytes.Value != lv) {
                        throw new FormatException(prefix + " reported conflicting structured JSON freed-bytes counters (" + objFreedBytes.Value + " vs '" + k + "'=" + lv + ") in '" + logPath + "'.");
                    }
                    if (!objFreedBytes.HasValue) { objFreedBytesPos = seqPos++; objFreedBytesSub = subOrder++; }
                    objFreedBytes = lv;
                    continue;
                }
                if (BenignPeakKeys.Contains(nk)) {
                    if (!IsStrictNonNegInt(v, out _)) {
                        throw new FormatException(prefix + " reported malformed peak-memory counter ('" + k + "'=" + v.GetRawText() + ") in '" + logPath + "'.");
                    }
                    continue;
                }

                // R11-B5, R14-M2 & R15-M1: Propagate nested live/leak container context ONLY on pure containers; explicit numeric counter keys ALWAYS require strict integer 0 at EVERY depth (rejecting empty [] as well as objects/bools/strings)!
                bool isNestedLiveContainer = LiveQualifierRx.IsMatch(nk) && (v.ValueKind == JsonValueKind.Object || v.ValueKind == JsonValueKind.Array);
                bool isLeakOrLiveKey = isNestedLiveContainer || IsLiveOrLeakCounterKey(nk);
                if (isLeakOrLiveKey) {
                    if (NestedLeakExplicitCounterKeyRx.IsMatch(nk)) {
                        if (v.ValueKind == JsonValueKind.Array && v.GetArrayLength() > 0) {
                            throw new FormatException(prefix + " reported non-empty structured JSON leak array ('" + k + "', count=" + v.GetArrayLength() + ") in '" + logPath + "'.");
                        }
                        if (v.ValueKind != JsonValueKind.Number || !string.Equals(v.GetRawText(), "0", StringComparison.Ordinal)) {
                            throw new FormatException(prefix + " reported nonzero or malformed structured JSON leak counter ('" + k + "'=" + v.GetRawText() + ") in '" + logPath + "'.");
                        }
                    } else if (v.ValueKind == JsonValueKind.Array) {
                        if (v.GetArrayLength() > 0) {
                            throw new FormatException(prefix + " reported non-empty structured JSON leak array ('" + k + "', count=" + v.GetArrayLength() + ") in '" + logPath + "'.");
                        }
                    } else if (v.ValueKind == JsonValueKind.Object) {
                        int propCount = 0;
                        foreach (var _ in v.EnumerateObject()) { propCount++; break; }
                        if (propCount == 0) {
                            throw new FormatException(prefix + " reported nonzero or malformed structured JSON leak counter ('" + k + "'={}) in '" + logPath + "'.");
                        }
                        WalkTelemetryJsonElement(v, trackName, logPath, isLeakTrack, true, result, spanCharOffset, ref subOrder, ref seqPos);
                    } else if (v.ValueKind != JsonValueKind.Number || !string.Equals(v.GetRawText(), "0", StringComparison.Ordinal)) {
                        throw new FormatException(prefix + " reported nonzero or malformed structured JSON leak counter ('" + k + "'=" + v.GetRawText() + ") in '" + logPath + "'.");
                    }
                    continue;
                }
            }

            if (v.ValueKind == JsonValueKind.Object || v.ValueKind == JsonValueKind.Array) {
                WalkTelemetryJsonElement(v, trackName, logPath, isLeakTrack, insideLeakObj, result, spanCharOffset, ref subOrder, ref seqPos);
            }
        }

        // R10-B3: Order-independent pairwise agreement across declared total, executed, and passed counters!
        if (objTotal.HasValue && objExec.HasValue && objExec.Value != objTotal.Value) {
            throw new FormatException(prefix + " reported incomplete structured execution count (executed=" + objExec.Value + ", total=" + objTotal.Value + ") in '" + logPath + "'.");
        }
        if (objTotal.HasValue && objPassed.HasValue && objPassed.Value != objTotal.Value) {
            throw new FormatException(prefix + " reported incomplete structured pass count (passed=" + objPassed.Value + ", total=" + objTotal.Value + ") in '" + logPath + "'.");
        }
        if (objExec.HasValue && objPassed.HasValue && objPassed.Value != objExec.Value) {
            throw new FormatException(prefix + " reported incomplete structured pass vs executed count (passed=" + objPassed.Value + ", executed=" + objExec.Value + ") in '" + logPath + "'.");
        }
        // R13-B3: Emit with captured first-seen source positions so nested parent-before-child ordering is NEVER reversed!
        if (objTotal.HasValue) result.PosTotalCounts.Add(Tuple.Create(objTotalPos, objTotal.Value));
        if (objExec.HasValue) result.PosExecutedCounts.Add(Tuple.Create(objExecPos, objExec.Value));
        if (objPassed.HasValue) result.PosPassedCounts.Add(Tuple.Create(objPassedPos, objPassed.Value));

        if (isLeakTrack) {
            if (objAllocCount.HasValue && objFreedCount.HasValue && objAllocCount.Value != objFreedCount.Value) {
                throw new FormatException(prefix + " reported unbalanced structured JSON allocation/deallocation counts (allocated=" + objAllocCount.Value + ", freed=" + objFreedCount.Value + ") in '" + logPath + "'.");
            }
            if (objAllocBytes.HasValue && objFreedBytes.HasValue && objAllocBytes.Value != objFreedBytes.Value) {
                throw new FormatException(prefix + " reported unbalanced structured JSON allocated/freed bytes (allocated=" + objAllocBytes.Value + ", freed=" + objFreedBytes.Value + ") in '" + logPath + "'.");
            }
            if (objAllocCount.HasValue) {
                result.PosAllocCounts.Add(Tuple.Create(objAllocCountPos, objAllocCount.Value));
                result.TimedAllocCounts.Add(new TimedCountV17 { CharOffset = spanCharOffset, SubOrder = objAllocCountSub, Value = objAllocCount.Value });
            }
            if (objFreedCount.HasValue) {
                result.PosFreedCounts.Add(Tuple.Create(objFreedCountPos, objFreedCount.Value));
                result.TimedFreedCounts.Add(new TimedCountV17 { CharOffset = spanCharOffset, SubOrder = objFreedCountSub, Value = objFreedCount.Value });
            }
            if (objAllocBytes.HasValue) {
                result.PosAllocBytes.Add(Tuple.Create(objAllocBytesPos, objAllocBytes.Value));
                result.TimedAllocBytes.Add(new TimedCountV17 { CharOffset = spanCharOffset, SubOrder = objAllocBytesSub, Value = objAllocBytes.Value });
            }
            if (objFreedBytes.HasValue) {
                result.PosFreedBytes.Add(Tuple.Create(objFreedBytesPos, objFreedBytes.Value));
                result.TimedFreedBytes.Add(new TimedCountV17 { CharOffset = spanCharOffset, SubOrder = objFreedBytesSub, Value = objFreedBytes.Value });
            }
        }
    }

    private static void MaterializeBySourcePos(List<Tuple<int, long>> posList, List<long> target) {
        posList.Sort((a, b) => a.Item1.CompareTo(b.Item1));
        foreach (var item in posList) {
            target.Add(item.Item2);
        }
    }

    // R9-B3..B4, R10-B3..B5, R11-B4, R13-B3, R16-B5 & R16-M2: Decode EVERY complete multi-line JSON object AND array across the ENTIRE log stream (preserving bracketed numeric holdout names like 'HOLDOUT [123] PASS' intact while still masking genuine arrays!), emitting exact (CharOffset, SubOrder) stream provenance!
    public static StreamJsonInspectionResultV17 InspectStreamJson(string fullText, string trackName, string logPath) {
        var result = new StreamJsonInspectionResultV17();
        if (string.IsNullOrEmpty(fullText)) return result;
        string norm = fullText.Replace("\r\n", "\n").Replace("\r", "\n");
        bool isLeakTrack = trackName.StartsWith("leak_", StringComparison.OrdinalIgnoreCase);
        var opts = new JsonDocumentOptions { AllowTrailingCommas = false, CommentHandling = JsonCommentHandling.Disallow };
        char[] stripped = norm.ToCharArray();
        int seqPos = 0;
        for (int i = 0; i < norm.Length; i++) {
            char c = norm[i];
            if (c != '{' && c != '[') continue;
            int endIdx = TryFindBalancedJsonEnd(norm, i);
            if (endIdx < 0) continue;
            // R16-M2: Preserve bracketed holdout name tokens such as 'HOLDOUT [123] PASS (...)' intact (NEVER mask as JSON array, while still parsing 'HOLDOUT ["FAILED"] PASS' and standalone '[123]' as JSON arrays)!
            if (c == '[' && endIdx > i + 1) {
                int lineStart = (i > 0) ? (norm.LastIndexOf('\n', i - 1) + 1) : 0;
                string prefixOnLine = norm.Substring(lineStart, i - lineStart).Trim();
                if (string.Equals(prefixOnLine, "HOLDOUT", StringComparison.OrdinalIgnoreCase)) {
                    string innerToken = norm.Substring(i + 1, endIdx - i - 1);
                    if (HoldoutBracketNameInnerRx.IsMatch(innerToken)) {
                        i = endIdx;
                        continue;
                    }
                }
            }
            string span = norm.Substring(i, endIdx - i + 1);
            try {
                using var doc = JsonDocument.Parse(span, opts);
                if (doc.RootElement.ValueKind == JsonValueKind.Object || doc.RootElement.ValueKind == JsonValueKind.Array) {
                    int subOrder = 0;
                    WalkTelemetryJsonElement(doc.RootElement, trackName, logPath, isLeakTrack, false, result, i, ref subOrder, ref seqPos);
                    // R15-M3: Single stream partition — mask EVERY valid parsed JSON object AND array (including scalar arrays!) so escaped vs literal JSON strings have identical decoded semantics. When immediately preceded by '=' or ':', keep a non-whitespace sentinel at stripped[i] so assignments like live_allocs=[7] or live_allocs=[7] 0 STILL reject!
                    int leftIdx = i - 1;
                    while (leftIdx >= 0 && (norm[leftIdx] == ' ' || norm[leftIdx] == '\t')) leftIdx--;
                    bool assignedToKey = (leftIdx >= 0 && (norm[leftIdx] == '=' || norm[leftIdx] == ':'));
                    for (int k = i; k <= endIdx; k++) {
                        if (stripped[k] != '\n') stripped[k] = ' ';
                    }
                    if (assignedToKey) {
                        stripped[i] = '\u00A7';
                    }
                    i = endIdx;
                }
            } catch (JsonException) {
                // Non-JSON text (e.g. [PASS 01/66] or malformed outer braces); leave untouched for line/regex scanners
            }
        }
        MaterializeBySourcePos(result.PosTotalCounts, result.ObservedTotalCounts);
        MaterializeBySourcePos(result.PosExecutedCounts, result.ObservedExecutedCounts);
        MaterializeBySourcePos(result.PosPassedCounts, result.ObservedPassedCounts);
        MaterializeBySourcePos(result.PosAllocCounts, result.ObservedAllocCounts);
        MaterializeBySourcePos(result.PosFreedCounts, result.ObservedFreedCounts);
        MaterializeBySourcePos(result.PosAllocBytes, result.ObservedAllocBytes);
        MaterializeBySourcePos(result.PosFreedBytes, result.ObservedFreedBytes);
        result.StrippedText = new string(stripped);
        return result;
    }

    public static void AssertNoDuplicateKeys(string json) {
        if (string.IsNullOrWhiteSpace(json)) {
            throw new FormatException("JSON content is empty.");
        }
        byte[] utf8 = Encoding.UTF8.GetBytes(json);
        var opts = new JsonReaderOptions {
            AllowTrailingCommas = false,
            CommentHandling = JsonCommentHandling.Disallow
        };
        var reader = new Utf8JsonReader(utf8, opts);
        var objKeyStack = new Stack<HashSet<string>>();
        while (reader.Read()) {
            switch (reader.TokenType) {
                case JsonTokenType.StartObject:
                    // R6-B1 (R08, R14, R15): Reject BOTH exact AND case-colliding keys recursively before PowerShell conversion!
                    objKeyStack.Push(new HashSet<string>(StringComparer.OrdinalIgnoreCase));
                    break;
                case JsonTokenType.EndObject:
                    if (objKeyStack.Count > 0) objKeyStack.Pop();
                    break;
                case JsonTokenType.PropertyName:
                    string name = reader.GetString() ?? "";
                    if (objKeyStack.Count > 0 && !objKeyStack.Peek().Add(name)) {
                        throw new FormatException("Duplicate JSON key detected (exact or case-colliding): '" + name + "'.");
                    }
                    break;
            }
        }
    }

    public static void AssertRootIsArray(string json) {
        AssertNoDuplicateKeys(json);
        using var doc = JsonDocument.Parse(json);
        if (doc.RootElement.ValueKind != JsonValueKind.Array) {
            throw new FormatException("JSON root must be an array (got " + doc.RootElement.ValueKind + ").");
        }
    }

    public static string ExtractPropertyRawJson(string json, string propertyName) {
        AssertNoDuplicateKeys(json);
        using var doc = JsonDocument.Parse(json);
        if (doc.RootElement.ValueKind != JsonValueKind.Object) {
            throw new FormatException("JSON root must be an object.");
        }
        if (!doc.RootElement.TryGetProperty(propertyName, out JsonElement prop)) {
            throw new FormatException("JSON missing required property '" + propertyName + "'.");
        }
        return prop.GetRawText();
    }

    public static string GetRawStringProperty(string json, string propertyName) {
        AssertNoDuplicateKeys(json);
        using var doc = JsonDocument.Parse(json);
        if (doc.RootElement.ValueKind != JsonValueKind.Object || !doc.RootElement.TryGetProperty(propertyName, out JsonElement prop)) {
            return "";
        }
        return prop.ValueKind == JsonValueKind.String ? (prop.GetString() ?? "") : prop.GetRawText();
    }

    public static long AssertExactIntAtPath(string json, string[] path) {
        AssertNoDuplicateKeys(json);
        using var doc = JsonDocument.Parse(json);
        JsonElement cur = doc.RootElement;
        foreach (string seg in path) {
            if (cur.ValueKind != JsonValueKind.Object || !cur.TryGetProperty(seg, out JsonElement next)) {
                throw new FormatException("Missing required integer property '" + string.Join(".", path) + "'.");
            }
            cur = next;
        }
        if (cur.ValueKind != JsonValueKind.Number) {
            throw new FormatException("Property '" + string.Join(".", path) + "' must be a strict JSON integer (got " + cur.ValueKind + ").");
        }
        string raw = cur.GetRawText();
        if (raw.IndexOf('.') >= 0 || raw.IndexOf('e') >= 0 || raw.IndexOf('E') >= 0) {
            throw new FormatException("Property '" + string.Join(".", path) + "' must be an exact integer without fractional/exponent part (got '" + raw + "').");
        }
        if (!cur.TryGetInt64(out long val)) {
            throw new FormatException("Property '" + string.Join(".", path) + "' is out of Int64 range (got '" + raw + "').");
        }
        return val;
    }

    public static string BuildReviewWrapperJson(
        string rawRel,
        string rawSha256,
        string t3TaskId,
        string t3ThreadId,
        string t3RunId,
        string recordedAtUtc,
        string exactDecisionRawJson) {
        AssertNoDuplicateKeys(exactDecisionRawJson);
        using var decDoc = JsonDocument.Parse(exactDecisionRawJson);
        if (decDoc.RootElement.ValueKind != JsonValueKind.Object) {
            throw new FormatException("Decision JSON must be an object.");
        }
        using var ms = new MemoryStream();
        using (var w = new Utf8JsonWriter(ms, new JsonWriterOptions { Indented = true })) {
            w.WriteStartObject();
            w.WriteString("schema_version", "2.0.0");
            w.WriteString("raw_response_file", rawRel);
            w.WriteString("raw_response_sha256", rawSha256);
            w.WritePropertyName("provenance");
            w.WriteStartObject();
            w.WriteString("t3_task_id", t3TaskId);
            w.WriteString("t3_child_thread_id", t3ThreadId);
            w.WriteString("t3_child_run_id", t3RunId);
            w.WriteString("recorded_at_utc", recordedAtUtc);
            w.WriteEndObject();
            w.WritePropertyName("decision");
            decDoc.RootElement.WriteTo(w);
            w.WriteEndObject();
        }
        return Encoding.UTF8.GetString(ms.ToArray()) + "\n";
    }

    public static bool CanonicalEqual(string jsonA, string jsonB) {
        AssertNoDuplicateKeys(jsonA);
        AssertNoDuplicateKeys(jsonB);
        using var docA = JsonDocument.Parse(jsonA);
        using var docB = JsonDocument.Parse(jsonB);
        return ElementsEqual(docA.RootElement, docB.RootElement);
    }

    private static bool ElementsEqual(JsonElement a, JsonElement b) {
        if (a.ValueKind != b.ValueKind) return false;
        switch (a.ValueKind) {
            case JsonValueKind.Object: {
                var mapA = new Dictionary<string, JsonElement>(StringComparer.Ordinal);
                foreach (var p in a.EnumerateObject()) mapA[p.Name] = p.Value;
                int countB = 0;
                foreach (var p in b.EnumerateObject()) {
                    countB++;
                    if (!mapA.TryGetValue(p.Name, out JsonElement va)) return false;
                    if (!ElementsEqual(va, p.Value)) return false;
                }
                return countB == mapA.Count;
            }
            case JsonValueKind.Array: {
                int len = a.GetArrayLength();
                if (len != b.GetArrayLength()) return false;
                for (int i = 0; i < len; i++) {
                    if (!ElementsEqual(a[i], b[i])) return false;
                }
                return true;
            }
            case JsonValueKind.String:
                return string.Equals(a.GetString(), b.GetString(), StringComparison.Ordinal);
            case JsonValueKind.Number:
                if (a.TryGetDecimal(out decimal da) && b.TryGetDecimal(out decimal db)) return da == db;
                return Math.Abs(a.GetDouble() - b.GetDouble()) == 0.0;
            case JsonValueKind.True:
            case JsonValueKind.False:
            case JsonValueKind.Null:
                return true;
            default:
                return string.Equals(a.GetRawText(), b.GetRawText(), StringComparison.Ordinal);
        }
    }

    // R4-B2: Zero-coercion strict JSON parser (strings ALWAYS stay System.String — ZERO DateTime mangling!)
    public static object ParseStrictToObject(string json) {
        AssertNoDuplicateKeys(json);
        using var doc = JsonDocument.Parse(json);
        return ConvertElement(doc.RootElement);
    }

    private static object ConvertElement(JsonElement el) {
        switch (el.ValueKind) {
            case JsonValueKind.Object: {
                var od = new OrderedDictionary();
                foreach (var p in el.EnumerateObject()) {
                    od[p.Name] = ConvertElement(p.Value);
                }
                return od;
            }
            case JsonValueKind.Array: {
                int len = el.GetArrayLength();
                var arr = new object[len];
                for (int i = 0; i < len; i++) {
                    arr[i] = ConvertElement(el[i]);
                }
                return arr;
            }
            case JsonValueKind.String:
                return el.GetString() ?? "";
            case JsonValueKind.Number: {
                string raw = el.GetRawText();
                if (raw.IndexOf('.') < 0 && raw.IndexOf('e') < 0 && raw.IndexOf('E') < 0 && el.TryGetInt64(out long lv)) {
                    return lv;
                }
                return el.GetDouble();
            }
            case JsonValueKind.True:
                return true;
            case JsonValueKind.False:
                return false;
            case JsonValueKind.Null:
            case JsonValueKind.Undefined:
                return null;
            default:
                return el.GetRawText();
        }
    }
}
'@
}

$CanonicalAxes = @(
    'compiler_rigor',
    'soundness_safety',
    'generalization_performance',
    'architecture_maintainability',
    'verification_bootstrap',
    'claim_honesty_spec'
)

$AllowedPhases = @(
    'phase-1-neon-design',
    'phase-1-neon-design-revision',
    'phase-3-neon-implementation',
    'phase-5-neon-rework',
    'phase-6-ready-for-promotion',
    'promoted-awaiting-user-merge',
    'escalated-to-user',
    'promotion-failed-restored',
    'promotion-restore-corrupt',
    'closed',
    'aborted'
)

$RequiredRunKeys = @(
    'bootstrap_dry_run',
    'soundness_audit',
    'adversarial_tests',
    'differential_opt_check',
    'leak_jit',
    'leak_pe64',
    'leak_aetherscope'
)

function Test-HasProp {
    param($Obj, [string]$Name)
    if ($null -eq $Obj) { return $false }
    if ($Obj -is [string] -or $Obj -is [ValueType] -or $Obj -is [System.Array]) { return $false }
    if ($Obj -is [System.Collections.IDictionary]) {
        foreach ($k in $Obj.Keys) {
            if ([string]::Equals([string]$k, $Name, [System.StringComparison]::Ordinal)) { return $true }
        }
        return $false
    }
    $prop = $Obj.PSObject.Properties[$Name]
    if ($null -eq $prop) { return $false }
    return [string]::Equals($prop.Name, $Name, [System.StringComparison]::Ordinal)
}

function Assert-ExactClosedKeyset {
    param($Obj, [string[]]$AllowedKeys, [string]$Label)
    if ($null -eq $Obj -or $Obj -is [string] -or $Obj -is [ValueType] -or $Obj -is [System.Array]) {
        throw "Malformed ${Label}: expected JSON object."
    }
    $allowedSet = New-Object 'System.Collections.Generic.HashSet[string]' ([System.StringComparer]::Ordinal)
    foreach ($ak in $AllowedKeys) { $null = $allowedSet.Add($ak) }
    $actualKeys = New-Object 'System.Collections.Generic.HashSet[string]' ([System.StringComparer]::Ordinal)
    if ($Obj -is [System.Collections.IDictionary]) {
        foreach ($k in $Obj.Keys) {
            $ks = [string]$k
            if (-not $allowedSet.Contains($ks)) {
                throw "Malformed ${Label}: unexpected/forbidden property '$ks'."
            }
            $null = $actualKeys.Add($ks)
        }
    } else {
        foreach ($p in $Obj.PSObject.Properties) {
            if (-not $allowedSet.Contains($p.Name)) {
                throw "Malformed ${Label}: unexpected/forbidden property '$($p.Name)'."
            }
            $null = $actualKeys.Add($p.Name)
        }
    }
    foreach ($ak in $AllowedKeys) {
        if (-not $actualKeys.Contains($ak)) {
            throw "Malformed ${Label}: missing required property '$ak'."
        }
    }
}

# R4-B2: Zero-coercion strict typed comparison helpers (blocks $true -eq 'codex', $false evidence, etc.!)
function Test-ExactString {
    param($Val, [string]$Expected)
    if ($null -eq $Val -or -not ($Val -is [string])) { return $false }
    return [string]::Equals($Val, $Expected, [System.StringComparison]::Ordinal)
}

function Test-NonEmptyString {
    param($Val)
    if ($null -eq $Val -or -not ($Val -is [string])) { return $false }
    return (-not [string]::IsNullOrWhiteSpace($Val))
}

function Test-StringIn {
    param($Val, [string[]]$Allowed)
    if ($null -eq $Val -or -not ($Val -is [string])) { return $false }
    foreach ($a in $Allowed) {
        if ([string]::Equals($Val, $a, [System.StringComparison]::Ordinal)) { return $true }
    }
    return $false
}

function Test-HexString {
    param($Val, [int]$Len)
    if ($null -eq $Val -or -not ($Val -is [string])) { return $false }
    if ($Val.Length -ne $Len) { return $false }
    return ($Val -match "^[0-9a-fA-F]{$Len}$")
}

function Test-StrictInt {
    param($Val)
    if ($null -eq $Val -or $Val -is [bool] -or $Val -is [string]) { return $false }
    return ($Val -is [int] -or $Val -is [long] -or $Val -is [Int32] -or $Val -is [Int64])
}

# R5-B1 (Q01): Strict flat array of non-empty strings (rejects nested arrays [["t1"]], booleans, numbers, nulls!)
function Test-FlatNonEmptyStringArray {
    param($Val)
    if ($null -eq $Val -or -not ($Val -is [System.Array])) { return $false }
    foreach ($item in $Val) {
        if (-not (Test-NonEmptyString $item)) { return $false }
    }
    return $true
}

# R5-M1 (Q11a/b) & R7-B4: Strict element-by-element string array equality (blocks LF-joined collapse!)
function Test-ExactStringArray {
    param($Actual, [string[]]$Expected)
    if ($null -eq $Actual -or -not ($Actual -is [System.Array])) { return $false }
    $actArr = @($Actual)
    $expArr = @($Expected)
    if ($actArr.Count -ne $expArr.Count) { return $false }
    for ($i = 0; $i -lt $actArr.Count; $i++) {
        if (-not (Test-ExactString $actArr[$i] $expArr[$i])) { return $false }
    }
    return $true
}

# R7-B4 & R8-M4: Untyped params prevent 1-element JSON array coercion; platform-appropriate Ordinal normalized path + directory identity check!
function Test-SameNormalizedPath {
    param(
        $PathA,
        $PathB,
        [switch]$VerifyExistingDirIdentity
    )
    if (-not (Test-NonEmptyString $PathA) -or -not (Test-NonEmptyString $PathB)) { return $false }
    $na = Normalize-PathKey $PathA
    $nb = Normalize-PathKey $PathB
    if (-not [string]::Equals($na, $nb, [System.StringComparison]::Ordinal)) {
        return $false
    }
    if ($VerifyExistingDirIdentity) {
        $fa = [System.IO.Path]::GetFullPath($PathA).TrimEnd('\', '/')
        $fb = [System.IO.Path]::GetFullPath($PathB).TrimEnd('\', '/')
        if ((Test-Path -LiteralPath $fa -PathType Container) -and (Test-Path -LiteralPath $fb -PathType Container)) {
            $pa = Normalize-PathKey ([AetherFlywheelGuardV17]::GetFinalPhysicalPath($fa))
            $pb = Normalize-PathKey ([AetherFlywheelGuardV17]::GetFinalPhysicalPath($fb))
            if (-not [string]::Equals($pa, $pb, [System.StringComparison]::Ordinal)) { return $false }
            $ia = [AetherFlywheelGuardV17]::GetWindowsFileIdentity($fa)
            $ib = [AetherFlywheelGuardV17]::GetWindowsFileIdentity($fb)
            if (-not [string]::Equals($ia, $ib, [System.StringComparison]::Ordinal)) { return $false }
        }
    }
    return $true
}

# R5-M1 (Q11a/b), R7-B4 & R8-M2: Verify EVERY existing ancestor & target (including dangling reparse points!) physically stay inside $BaseRoot using Ordinal path comparison with ZERO symlinks/junctions!
function Assert-PhysicalPathInsideRoot {
    param([string]$BaseRoot, [string]$TargetPath, [string]$Label = 'path')
    if ([string]::IsNullOrWhiteSpace($BaseRoot) -or [string]::IsNullOrWhiteSpace($TargetPath)) {
        throw "Empty physical containment check for $Label."
    }
    $fullBase = [System.IO.Path]::GetFullPath($BaseRoot).TrimEnd('\', '/')
    $fullTarget = [System.IO.Path]::GetFullPath($TargetPath).TrimEnd('\', '/')
    if (-not (Test-Path -LiteralPath $fullBase -PathType Container)) {
        throw "Base root directory missing for $Label : $fullBase"
    }
    if ([AetherFlywheelGuardV17]::IsReparsePoint($fullBase)) {
        throw "Security violation ($Label): base root '$fullBase' is a symlink/junction reparse point."
    }
    $normBase = Normalize-PathKey $fullBase
    $normTarget = Normalize-PathKey $fullTarget
    $sep = [System.IO.Path]::DirectorySeparatorChar
    $sameLogical = [string]::Equals($normTarget, $normBase, [System.StringComparison]::Ordinal)
    if (-not $sameLogical -and -not $normTarget.StartsWith($normBase + $sep, [System.StringComparison]::Ordinal)) {
        throw "Security violation ($Label): path '$fullTarget' escapes base root '$fullBase'."
    }
    $physBase = Normalize-PathKey ([AetherFlywheelGuardV17]::GetFinalPhysicalPath($fullBase))
    if ($sameLogical) { return }

    $rel = $fullTarget.Substring($fullBase.Length).TrimStart('\', '/')
    $parts = $rel -split '[\\/]+'
    $cur = $fullBase
    foreach ($seg in $parts) {
        if ([string]::IsNullOrEmpty($seg)) { continue }
        $cur = Join-Path $cur $seg
        if ([AetherFlywheelGuardV17]::PathEntryExistsNoFollow($cur)) {
            if ([AetherFlywheelGuardV17]::IsReparsePoint($cur)) {
                throw "Security violation ($Label): path component '$cur' is a symlink/junction reparse point."
            }
            $physCur = Normalize-PathKey ([AetherFlywheelGuardV17]::GetFinalPhysicalPath($cur))
            if (-not [string]::Equals($physCur, $physBase, [System.StringComparison]::Ordinal) -and -not $physCur.StartsWith($physBase + $sep, [System.StringComparison]::Ordinal)) {
                throw "Security violation ($Label): physical target '$physCur' of '$cur' escapes physical root '$physBase'."
            }
        }
    }
}

function Convert-StrictJsonNode {
    param($Node)
    if ($null -eq $Node) { return $null }
    if ($Node -is [System.Collections.Specialized.OrderedDictionary]) {
        $od = [ordered]@{}
        foreach ($key in $Node.Keys) {
            $od[$key] = Convert-StrictJsonNode -Node $Node[$key]
        }
        return [pscustomobject]$od
    }
    if ($Node -is [System.Array]) {
        $arr = New-Object object[] $Node.Length
        for ($i = 0; $i -lt $Node.Length; $i++) {
            $arr[$i] = Convert-StrictJsonNode -Node $Node[$i]
        }
        return ,$arr
    }
    return $Node
}

function Test-StrictIntZero {
    param($Val)
    if ($null -eq $Val) { return $false }
    if ($Val -is [bool] -or $Val -is [string]) { return $false }
    if ($Val -is [int] -or $Val -is [long] -or $Val -is [Int32] -or $Val -is [Int64]) {
        return ($Val -eq 0)
    }
    return $false
}

function Test-StrictPositiveFiniteNumber {
    param($Val)
    if ($null -eq $Val -or $Val -is [bool] -or $Val -is [string]) { return $false }
    if ($Val -is [int] -or $Val -is [long] -or $Val -is [double] -or $Val -is [decimal]) {
        $d = [double]$Val
        if ([double]::IsNaN($d) -or [double]::IsInfinity($d)) { return $false }
        return ($d -gt 0.0)
    }
    return $false
}

function Assert-NoNegativeNumbersRecursive {
    param($Obj, [string]$PathLabel)
    if ($null -eq $Obj) { return }
    if ($Obj -is [bool] -or $Obj -is [string]) { return }
    if ($Obj -is [int] -or $Obj -is [long] -or $Obj -is [double] -or $Obj -is [decimal]) {
        $d = [double]$Obj
        if ([double]::IsNaN($d) -or [double]::IsInfinity($d) -or $d -lt 0.0) {
            throw "Invalid negative/non-finite numeric metric at '$PathLabel': $Obj"
        }
        return
    }
    if ($Obj -is [System.Array]) {
        for ($i = 0; $i -lt $Obj.Length; $i++) {
            Assert-NoNegativeNumbersRecursive -Obj $Obj[$i] -PathLabel "$PathLabel[$i]"
        }
        return
    }
    if ($Obj -is [pscustomobject]) {
        foreach ($p in $Obj.PSObject.Properties) {
            Assert-NoNegativeNumbersRecursive -Obj $p.Value -PathLabel "$PathLabel.$($p.Name)"
        }
    }
}

# R8-M4 & R9-M3: Strictly reject non-string/array values AND partial/time-only/zone-less timestamps (blocks 1-element arrays & "23:59:59" date inference!)
function Parse-UtcTimestamp {
    param($Val)
    if ($null -eq $Val) { throw "Missing required timestamp." }
    if ($Val -is [DateTimeOffset]) { return $Val.UtcDateTime }
    if ($Val -is [DateTime]) {
        if ($Val.Kind -eq [DateTimeKind]::Unspecified) {
            return [DateTime]::SpecifyKind($Val, [DateTimeKind]::Utc)
        }
        return $Val.ToUniversalTime()
    }
    if (-not ($Val -is [string])) {
        throw "Malformed timestamp: expected strict ISO-8601 string (got $($Val.GetType().FullName))."
    }
    if ([string]::IsNullOrWhiteSpace($Val)) { throw "Empty required timestamp." }
    if ($Val -notmatch '^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(?:\.\d{1,9})?(?:Z|[+-]\d{2}:\d{2})$') {
        throw "Malformed timestamp '$Val': expected full ISO-8601 timestamp with explicit UTC 'Z' or numeric offset (e.g. 2026-01-01T00:00:00Z)."
    }
    return [DateTimeOffset]::Parse($Val, [System.Globalization.CultureInfo]::InvariantCulture, [System.Globalization.DateTimeStyles]::RoundtripKind).UtcDateTime
}

function Normalize-PathKey {
    param([string]$PathValue)
    if ([string]::IsNullOrWhiteSpace($PathValue)) { return '' }
    $full = [System.IO.Path]::GetFullPath($PathValue).TrimEnd('\', '/')
    if ($IsWindows -or $env:OS -eq 'Windows_NT') {
        return $full.ToLowerInvariant()
    }
    return $full
}

# R3-M3: All Git invocations disable optional index locks (`GIT_OPTIONAL_LOCKS=0`) so
# status/diff/dry-run NEVER mutate `.git/index`!
function Invoke-GitRawBytes {
    param([string]$Root, [string[]]$GitArgs)
    $psi = New-Object System.Diagnostics.ProcessStartInfo
    $psi.FileName = 'git'
    $psi.UseShellExecute = $false
    $psi.RedirectStandardOutput = $true
    $psi.RedirectStandardError = $true
    $psi.Environment['GIT_OPTIONAL_LOCKS'] = '0'
    $psi.ArgumentList.Add('-C')
    $psi.ArgumentList.Add($Root)
    foreach ($a in $GitArgs) { $psi.ArgumentList.Add($a) }
    $proc = [System.Diagnostics.Process]::Start($psi)
    $errTask = $proc.StandardError.ReadToEndAsync()
    $ms = New-Object System.IO.MemoryStream
    $proc.StandardOutput.BaseStream.CopyTo($ms)
    $proc.WaitForExit()
    $errText = $errTask.GetAwaiter().GetResult()
    if ($proc.ExitCode -ne 0) {
        throw "Git command failed in '$Root' (git $($GitArgs -join ' ')): $($errText.Trim())"
    }
    return ,($ms.ToArray())
}

function Invoke-GitStrict {
    param([string]$Root, [string[]]$GitArgs)
    $bytes = Invoke-GitRawBytes -Root $Root -GitArgs $GitArgs
    return ([System.Text.Encoding]::UTF8.GetString($bytes)).TrimEnd("`r", "`n")
}

function Resolve-CheckoutRoot {
    param([string]$RequestedPath)
    if (-not [string]::IsNullOrWhiteSpace($RequestedPath)) {
        if (-not (Test-Path -LiteralPath $RequestedPath)) {
            throw "Inaccessible -RepoPath: '$RequestedPath'"
        }
        $resolved = (Resolve-Path -LiteralPath $RequestedPath).Path
        $top = Invoke-GitStrict -Root $resolved -GitArgs @('rev-parse', '--show-toplevel')
        return (Resolve-Path -LiteralPath $top.Trim()).Path
    }
    $fallback = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..\..\..\..')).Path
    $top = Invoke-GitStrict -Root $fallback -GitArgs @('rev-parse', '--show-toplevel')
    return (Resolve-Path -LiteralPath $top.Trim()).Path
}

function Get-BytesSha256 {
    param([byte[]]$Bytes)
    $sha = [System.Security.Cryptography.SHA256]::Create()
    try {
        $hash = $sha.ComputeHash($Bytes)
        return ([System.BitConverter]::ToString($hash) -replace '-', '').ToUpperInvariant()
    } finally {
        $sha.Dispose()
    }
}

function Get-FileSha256Strict {
    param([string]$FilePath)
    if (-not (Test-Path -LiteralPath $FilePath -PathType Leaf)) {
        throw "Required file missing for SHA-256: $FilePath"
    }
    $bytes = [System.IO.File]::ReadAllBytes($FilePath)
    return Get-BytesSha256 -Bytes $bytes
}

function Decode-Utf8PreservingBom {
    param([byte[]]$Bytes)
    $text = [System.Text.Encoding]::UTF8.GetString($Bytes)
    if ($text.Length -gt 0 -and [int]$text[0] -eq 0xFEFF) {
        return $text.Substring(1)
    }
    return $text
}

function Parse-JsonStrict {
    param([string]$JsonText, [string]$Label = 'JSON')
    try {
        $rawNode = [AetherFlywheelGuardV17]::ParseStrictToObject($JsonText)
        $conv = Convert-StrictJsonNode -Node $rawNode
        if ($conv -is [System.Array]) { return ,$conv }
        return $conv
    } catch {
        throw "Strict JSON validation failed for $Label : $($_.Exception.Message)"
    }
}

function Write-BytesAtomic {
    param([string]$Path, [byte[]]$Bytes)
    if (Test-Path -LiteralPath $Path -PathType Container) {
        throw "Cannot write file '$Path': destination is a directory."
    }
    $parent = Split-Path -Path $Path -Parent
    if (-not (Test-Path -LiteralPath $parent)) {
        New-Item -ItemType Directory -Path $parent -Force | Out-Null
    }
    $tmp = "$Path.tmp.$PID.$([guid]::NewGuid().ToString('N'))"
    try {
        [System.IO.File]::WriteAllBytes($tmp, $Bytes)
        if (Test-Path -LiteralPath $Path -PathType Leaf) {
            $item = Get-Item -LiteralPath $Path
            if ($item.IsReadOnly) { $item.IsReadOnly = $false }
        }
        [System.IO.File]::Move($tmp, $Path, $true)
    } catch {
        if (Test-Path -LiteralPath $tmp) { Remove-Item -LiteralPath $tmp -Force -ErrorAction SilentlyContinue }
        throw
    }
}

function Write-TextAtomic {
    param([string]$Path, [string]$Content)
    $utf8NoBom = New-Object System.Text.UTF8Encoding($false)
    Write-BytesAtomic -Path $Path -Bytes ($utf8NoBom.GetBytes($Content))
}

# R3-m1: Use -InputObject so 1-element arrays serialize as JSON arrays [...], NEVER unwrapped objects!
function Write-JsonAtomic {
    param([string]$Path, $Obj)
    $json = ConvertTo-Json -InputObject $Obj -Depth 25
    Write-TextAtomic -Path $Path -Content ($json + "`n")
}

# R3-M1: Transactional before-image capture & rollback for multi-file mutations
function Capture-BeforeImages {
    param([string[]]$Paths)
    $map = @{}
    foreach ($p in $Paths) {
        if (Test-Path -LiteralPath $p -PathType Leaf) {
            $it = Get-Item -LiteralPath $p
            $map[$p] = [pscustomobject]@{
                Existed    = $true
                Bytes      = [System.IO.File]::ReadAllBytes($p)
                IsReadOnly = $it.IsReadOnly
            }
        } else {
            $map[$p] = [pscustomobject]@{
                Existed    = $false
                Bytes      = $null
                IsReadOnly = $false
            }
        }
    }
    return $map
}

function Restore-TransactionState {
    param($BeforeImages, [System.Collections.Generic.List[string]]$CreatedNewFiles)
    if ($null -ne $CreatedNewFiles) {
        foreach ($nf in $CreatedNewFiles) {
            try {
                if (Test-Path -LiteralPath $nf -PathType Leaf) {
                    $it = Get-Item -LiteralPath $nf
                    if ($it.IsReadOnly) { $it.IsReadOnly = $false }
                    Remove-Item -LiteralPath $nf -Force -ErrorAction SilentlyContinue
                }
            } catch {}
        }
    }
    if ($null -ne $BeforeImages) {
        foreach ($p in $BeforeImages.Keys) {
            $snap = $BeforeImages[$p]
            try {
                if ($snap.Existed) {
                    $needWrite = $true
                    if (Test-Path -LiteralPath $p -PathType Leaf) {
                        try {
                            $curBytes = [System.IO.File]::ReadAllBytes($p)
                            if ($curBytes.Length -eq $snap.Bytes.Length -and (Get-BytesSha256 -Bytes $curBytes) -eq (Get-BytesSha256 -Bytes $snap.Bytes)) {
                                $needWrite = $false
                            }
                        } catch {}
                    }
                    if ($needWrite) {
                        Write-BytesAtomic -Path $p -Bytes $snap.Bytes
                    }
                    if ($snap.IsReadOnly) { (Get-Item -LiteralPath $p).IsReadOnly = $true }
                } elseif (Test-Path -LiteralPath $p -PathType Leaf) {
                    $it = Get-Item -LiteralPath $p
                    if ($it.IsReadOnly) { $it.IsReadOnly = $false }
                    Remove-Item -LiteralPath $p -Force -ErrorAction SilentlyContinue
                }
            } catch {}
        }
    }
}

# R8-M2, R10-M1 & R11-B6: Crash-released OS exclusive lock with handle-level link-count (NumberOfLinks == 1) & file-type validation BEFORE any truncation or write!
function Test-FlywheelLockActivelyHeld {
    param([string]$Root, [string]$LockFile)
    if (Test-Path -LiteralPath $LockFile -PathType Container) {
        throw "Corrupt flywheel lock path: '$LockFile' is a directory."
    }
    if (-not (Test-Path -LiteralPath $LockFile -PathType Leaf)) {
        return $false
    }
    $probe = $null
    try {
        # Non-mutating exclusive read probe: succeeds immediately when no live process owns the OS handle!
        $probe = [System.IO.File]::Open($LockFile, [System.IO.FileMode]::Open, [System.IO.FileAccess]::Read, [System.IO.FileShare]::None)
        if (-not [string]::IsNullOrWhiteSpace($Root)) {
            [AetherFlywheelGuardV17]::AssertExclusiveLockHandleSafe($probe.SafeFileHandle, $LockFile, $Root)
        }
        return $false
    } catch [System.IO.FileNotFoundException] {
        return $false
    } catch {
        if ($_.Exception.Message -like '*Security violation:*' -or ($null -ne $_.Exception.InnerException -and $_.Exception.InnerException.Message -like '*Security violation:*')) {
            throw
        }
        return $true
    } finally {
        if ($null -ne $probe) { try { $probe.Dispose() } catch {} }
    }
}

function Enter-FlywheelLock {
    param([string]$Root, [string]$LockFile)
    $parent = Split-Path -Path $LockFile -Parent
    Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $parent -Label 'flywheel lock directory'
    Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $LockFile -Label '.flywheel.lock'
    if (Test-Path -LiteralPath $LockFile -PathType Container) {
        throw "Corrupt flywheel lock path: '$LockFile' is a directory."
    }
    if (-not (Test-Path -LiteralPath $parent)) {
        New-Item -ItemType Directory -Path $parent -Force | Out-Null
        Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $parent -Label 'flywheel lock directory'
    }
    $fs = $null
    try {
        $fs = [System.IO.File]::Open($LockFile, [System.IO.FileMode]::OpenOrCreate, [System.IO.FileAccess]::ReadWrite, [System.IO.FileShare]::None)
    } catch {
        throw "Concurrent flywheel operation detected: exclusive lock '$LockFile' is already held."
    }
    try {
        # R11-B6: Validate NumberOfLinks == 1, file attributes, and physical path on the OPEN handle BEFORE truncating or writing!
        [AetherFlywheelGuardV17]::AssertExclusiveLockHandleSafe($fs.SafeFileHandle, $LockFile, $Root)
        $fs.SetLength(0)
        $info = [System.Text.Encoding]::UTF8.GetBytes("pid=$PID time=$((Get-Date).ToUniversalTime().ToString('o'))`n")
        $fs.Write($info, 0, $info.Length)
        $fs.Flush()
        return $fs
    } catch {
        if ($null -ne $fs) { try { $fs.Dispose() } catch {} }
        throw
    }
}

# R3-M3: Only delete lock file when THIS process actually owns $LockStream!
function Exit-FlywheelLock {
    param($LockStream, [string]$LockFile)
    if ($null -ne $LockStream) {
        try { $LockStream.Dispose() } catch {}
        if (-not [string]::IsNullOrWhiteSpace($LockFile) -and (Test-Path -LiteralPath $LockFile -PathType Leaf)) {
            Remove-Item -LiteralPath $LockFile -Force -ErrorAction SilentlyContinue
        }
    }
}

function Assert-UnlockedForDryRun {
    param([string]$Root, [string]$LockFile)
    Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath (Split-Path -Path $LockFile -Parent) -Label 'flywheel lock directory'
    Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $LockFile -Label '.flywheel.lock'
    if (Test-FlywheelLockActivelyHeld -Root $Root -LockFile $LockFile) {
        throw "Concurrent flywheel operation detected: exclusive lock '$LockFile' is already held."
    }
}

# R8-M2, R8-M4 & R8-B5: Enforce physical containment BEFORE reading STATE.json and strict scalar types on EVERY active_cycle field!
function Read-StateStrict {
    param([string]$Root, [string]$Path)
    Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $Path -Label 'STATE.json'
    if (-not (Test-Path -LiteralPath $Path -PathType Leaf)) {
        throw "State ledger missing: $Path"
    }
    $raw = Get-Content -LiteralPath $Path -Raw -Encoding UTF8
    if ([string]::IsNullOrWhiteSpace($raw)) {
        throw "State ledger is empty: $Path"
    }
    $state = Parse-JsonStrict -JsonText $raw -Label $Path
    foreach ($req in @('schema_version', 'project', 'workflow', 'agents', 'baseline', 'active_cycle', 'completed_cycles')) {
        if (-not (Test-HasProp $state $req)) {
            throw "Malformed STATE.json: missing required property '$req'"
        }
    }
    if (-not (Test-ExactString $state.schema_version '2.0.0')) {
        throw "Malformed STATE.json: schema_version must be '2.0.0' (got '$($state.schema_version)')."
    }
    if (-not (Test-ExactString $state.project 'Aether') -or -not (Test-ExactString $state.workflow 'neon-astra-flywheel')) {
        throw "Malformed STATE.json: invalid project/workflow identity ('$($state.project)' / '$($state.workflow)')."
    }
    if (-not (Test-HasProp $state.agents 'architect_implementer') -or -not (Test-HasProp $state.agents 'reviewer_gatekeeper')) {
        throw "Malformed STATE.json: missing agent bindings."
    }
    $arch = $state.agents.architect_implementer
    $rev = $state.agents.reviewer_gatekeeper
    if (-not (Test-HasProp $arch 'providerInstanceId') -or -not (Test-ExactString $arch.providerInstanceId 'antigravity') -or
        -not (Test-HasProp $arch 'model') -or -not (Test-ExactString $arch.model 'gemini-4-neon') -or
        -not (Test-HasProp $arch 'options') -or -not (Test-HasProp $arch.options 'thought_level') -or -not (Test-ExactString $arch.options.thought_level 'xhigh')) {
        throw "Malformed STATE.json: architect_implementer must be antigravity/gemini-4-neon (thought_level=xhigh)."
    }
    if (-not (Test-HasProp $rev 'providerInstanceId') -or -not (Test-ExactString $rev.providerInstanceId 'codex') -or
        -not (Test-HasProp $rev 'model') -or -not (Test-ExactString $rev.model 'gpt-6.3-astra') -or
        -not (Test-HasProp $rev 'options') -or -not (Test-HasProp $rev.options 'reasoningEffort') -or -not (Test-ExactString $rev.options.reasoningEffort 'xhigh')) {
        throw "Malformed STATE.json: reviewer_gatekeeper must be codex/gpt-6.3-astra (reasoningEffort=xhigh)."
    }
    if (-not (Test-HasProp $state.baseline 'promoted_version') -or -not (Test-NonEmptyString $state.baseline.promoted_version) -or
        -not (Test-HasProp $state.baseline 'promoted_commit') -or -not (Test-NonEmptyString $state.baseline.promoted_commit)) {
        throw "Malformed STATE.json: missing baseline metadata."
    }
    if ($null -eq $state.completed_cycles -or -not ($state.completed_cycles -is [System.Array])) {
        throw "Malformed STATE.json: completed_cycles must be an array."
    }
    if ($null -ne $state.active_cycle) {
        $ac = $state.active_cycle
        foreach ($ap in @('id', 'gen', 'version', 'title', 'checkout_root', 'base_sha', 'prior_binary_sha256', 'branch', 'phase', 'gate_a_round', 'gate_a_verdict', 'gate_b_round', 'gate_b_verdict', 'created_at_utc')) {
            if (-not (Test-HasProp $ac $ap)) {
                throw "Malformed STATE.json active_cycle: missing '$ap'."
            }
        }
        foreach ($sf in @('id', 'version', 'title', 'checkout_root', 'branch', 'phase', 'gate_a_verdict', 'gate_b_verdict', 'created_at_utc')) {
            if (-not (Test-NonEmptyString $ac.$sf)) {
                throw "Malformed STATE.json active_cycle: '$sf' must be a strict non-empty string."
            }
        }
        if (-not (Test-StringIn $ac.phase $AllowedPhases)) {
            throw "Malformed STATE.json active_cycle: unknown phase '$($ac.phase)'."
        }
        if (-not (Test-StringIn $ac.gate_a_verdict @('PENDING', 'APPROVE', 'REVISE', 'REJECT'))) {
            throw "Malformed STATE.json active_cycle: invalid gate_a_verdict '$($ac.gate_a_verdict)'."
        }
        if (-not (Test-StringIn $ac.gate_b_verdict @('PENDING', 'APPROVE', 'CHANGES_REQUESTED', 'REJECT'))) {
            throw "Malformed STATE.json active_cycle: invalid gate_b_verdict '$($ac.gate_b_verdict)'."
        }
        if (-not (Test-HexString $ac.base_sha 40)) {
            throw "Malformed STATE.json active_cycle: base_sha must be strict 40-hex."
        }
        if (-not (Test-HexString $ac.prior_binary_sha256 64)) {
            throw "Malformed STATE.json active_cycle: prior_binary_sha256 must be strict 64-hex."
        }
        $null = Parse-UtcTimestamp $ac.created_at_utc
        if (-not (Test-StrictInt $ac.gate_a_round) -or -not (Test-StrictInt $ac.gate_b_round) -or -not (Test-StrictInt $ac.gen)) {
            throw "Malformed STATE.json active_cycle: gen/gate_a_round/gate_b_round must be strict integers."
        }
    }
    return $state
}

# R4-B1: Enforce canonical physical cycle directory inside <Root>\docs\flywheel\cycles\<cycle_id> (blocks alternate/archived dirs & symlinks!)
function Resolve-CyclePath {
    param([string]$Root, [string]$DirArg)
    if ([string]::IsNullOrWhiteSpace($DirArg)) {
        throw "Parameter -CycleDir is required."
    }
    $candidate = if ([System.IO.Path]::IsPathRooted($DirArg)) { $DirArg } else { Join-Path $Root $DirArg }
    if (-not (Test-Path -LiteralPath $candidate -PathType Container)) {
        throw "Cycle directory not found: $candidate"
    }
    $resolved = (Resolve-Path -LiteralPath $candidate).Path

    $docsDir = Join-Path $Root 'docs'
    $fwDir = Join-Path $docsDir 'flywheel'
    $cyclesDir = Join-Path $fwDir 'cycles'
    Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $resolved -Label 'cycle directory'
    foreach ($anc in @($docsDir, $fwDir, $cyclesDir, $resolved)) {
        if (-not (Test-Path -LiteralPath $anc -PathType Container)) {
            throw "Canonical flywheel directory missing: $anc"
        }
        if ([AetherFlywheelGuardV17]::IsReparsePoint($anc)) {
            throw "Security violation: flywheel path '$anc' is a symlink/junction reparse point."
        }
    }

    if (-not (Test-SameNormalizedPath -PathA (Split-Path -Path $resolved -Parent) -PathB $cyclesDir -VerifyExistingDirIdentity)) {
        throw "Unauthorized alternate cycle directory '$resolved': must be a canonical direct child of '$cyclesDir'."
    }
    $leaf = Split-Path -Path $resolved -Leaf
    if ($leaf -eq '_TEMPLATE' -or $leaf -notmatch '^gen-\d+-v\d+\.\d+\.\d+$') {
        throw "Invalid canonical cycle directory name '$leaf' (expected gen-<N>-v<X.Y.Z>)."
    }
    $canonPath = Join-Path $cyclesDir $leaf
    $idResolved = [AetherFlywheelGuardV17]::GetWindowsFileIdentity($resolved)
    $idCanon = [AetherFlywheelGuardV17]::GetWindowsFileIdentity($canonPath)
    if ($idResolved -ne $idCanon) {
        throw "Cycle directory physical identity mismatch between '$resolved' and canonical '$canonPath'."
    }
    return $resolved
}

function Read-CycleStrict {
    param([string]$CheckoutRoot, [string]$ResolvedCycleDir)
    $metaPath = Join-Path $ResolvedCycleDir 'cycle.json'
    Assert-PhysicalPathInsideRoot -BaseRoot $CheckoutRoot -TargetPath $metaPath -Label 'cycle.json'
    if (-not (Test-Path -LiteralPath $metaPath -PathType Leaf)) {
        throw "Missing cycle.json in '$ResolvedCycleDir'. Initialize cycles with 'flywheel_cycle.ps1 init'."
    }
    $raw = Get-Content -LiteralPath $metaPath -Raw -Encoding UTF8
    $c = Parse-JsonStrict -JsonText $raw -Label $metaPath
    foreach ($req in @('schema_version', 'id', 'gen', 'version', 'title', 'base_sha', 'prior_binary_sha256', 'checkout_root', 'branch', 'phase', 'gate_a_round', 'gate_a_verdict', 'gate_b_round', 'gate_b_verdict', 'gate_a_max_rounds', 'gate_b_max_rounds', 'created_at_utc')) {
        if (-not (Test-HasProp $c $req)) {
            throw "Malformed cycle.json: missing '$req'."
        }
    }
    if (-not (Test-ExactString $c.schema_version '2.0.0')) {
        throw "Malformed cycle.json: schema_version must be '2.0.0'."
    }
    if (-not (Test-NonEmptyString $c.id) -or -not (Test-NonEmptyString $c.version) -or -not (Test-NonEmptyString $c.title) -or
        -not (Test-NonEmptyString $c.checkout_root) -or -not (Test-NonEmptyString $c.branch) -or
        -not (Test-NonEmptyString $c.gate_a_verdict) -or -not (Test-NonEmptyString $c.gate_b_verdict) -or
        -not (Test-NonEmptyString $c.created_at_utc)) {
        throw "Malformed cycle.json: required string field has non-string or empty value."
    }
    $null = Parse-UtcTimestamp $c.created_at_utc
    $leaf = Split-Path -Path $ResolvedCycleDir -Leaf
    if (-not (Test-ExactString $c.id $leaf)) {
        throw "Cycle directory mismatch: folder '$leaf' != cycle.json id '$($c.id)'."
    }
    if (-not (Test-StringIn $c.phase $AllowedPhases)) {
        throw "Malformed cycle.json: unknown phase '$($c.phase)'."
    }
    if (-not (Test-StringIn $c.gate_a_verdict @('PENDING', 'APPROVE', 'REVISE', 'REJECT'))) {
        throw "Malformed cycle.json: invalid gate_a_verdict '$($c.gate_a_verdict)'."
    }
    if (-not (Test-StringIn $c.gate_b_verdict @('PENDING', 'APPROVE', 'CHANGES_REQUESTED', 'REJECT'))) {
        throw "Malformed cycle.json: invalid gate_b_verdict '$($c.gate_b_verdict)'."
    }
    if (-not (Test-HexString $c.base_sha 40)) {
        throw "Malformed cycle.json: base_sha must be a 40-hex commit SHA (got '$($c.base_sha)')."
    }
    if (-not (Test-HexString $c.prior_binary_sha256 64)) {
        throw "Malformed cycle.json: prior_binary_sha256 must be a strict 64-hex SHA-256."
    }
    $genI = [AetherFlywheelGuardV17]::AssertExactIntAtPath($raw, @('gen'))
    $gaR = [AetherFlywheelGuardV17]::AssertExactIntAtPath($raw, @('gate_a_round'))
    $gbR = [AetherFlywheelGuardV17]::AssertExactIntAtPath($raw, @('gate_b_round'))
    $gaM = [AetherFlywheelGuardV17]::AssertExactIntAtPath($raw, @('gate_a_max_rounds'))
    $gbM = [AetherFlywheelGuardV17]::AssertExactIntAtPath($raw, @('gate_b_max_rounds'))
    if ($genI -lt 1 -or $gaR -lt 0 -or $gbR -lt 0 -or $gaM -lt 1 -or $gbM -lt 1) {
        throw "Malformed cycle.json: invalid gen, round counts, or round limits."
    }
    $expectedId = "gen-$genI-$($c.version)"
    if (-not (Test-ExactString $c.id $expectedId)) {
        throw "Malformed cycle.json: id '$($c.id)' != expected '$expectedId'."
    }
    # R5-B5 (Q09): Enforce canonical dedicated branch `flywheel/<cycle_id>` on EVERY command (not just init!)
    $expectedBranch = "flywheel/$expectedId"
    if (-not (Test-ExactString $c.branch $expectedBranch)) {
        throw "Dedicated branch contract violated in cycle.json: branch '$($c.branch)' must equal '$expectedBranch'."
    }
    return $c
}

# R4-B1 (P29) & R8-M2: Strictly validate every recovery entry schema, containment, types, counter bounds & monotonic order!
function Read-RecoveryLogStrict {
    param([string]$CheckoutRoot, [string]$ResolvedCycleDir)
    $recLogPath = Join-Path $ResolvedCycleDir 'recovery-log.json'
    Assert-PhysicalPathInsideRoot -BaseRoot $CheckoutRoot -TargetPath $recLogPath -Label 'recovery-log.json'
    if (-not (Test-Path -LiteralPath $recLogPath -PathType Leaf)) {
        return @()
    }
    $raw = Get-Content -LiteralPath $recLogPath -Raw -Encoding UTF8
    [AetherFlywheelGuardV17]::AssertRootIsArray($raw)
    $parsed = Parse-JsonStrict -JsonText $raw -Label $recLogPath
    if (-not ($parsed -is [System.Array])) {
        throw "Malformed recovery-log.json: root must be a JSON array."
    }
    $prevGa = -1
    $prevGb = -1
    $prevTs = [datetime]::MinValue
    $idx = 0
    foreach ($entry in $parsed) {
        foreach ($rp in @('timestamp_utc', 'from_phase', 'to_phase', 'recovery_action', 'gate_a_round_at_recovery', 'gate_b_round_at_recovery', 'user_approval_note')) {
            if (-not (Test-HasProp $entry $rp)) {
                throw "Malformed recovery-log.json entry [$idx]: missing required property '$rp'."
            }
        }
        if (-not (Test-NonEmptyString $entry.timestamp_utc) -or -not (Test-NonEmptyString $entry.user_approval_note)) {
            throw "Malformed recovery-log.json entry [$idx]: timestamp_utc and user_approval_note must be non-empty strings."
        }
        if (-not (Test-StringIn $entry.from_phase @('escalated-to-user', 'promotion-failed-restored'))) {
            throw "Malformed recovery-log.json entry [$idx]: invalid from_phase '$($entry.from_phase)'."
        }
        if (-not (Test-StringIn $entry.recovery_action @('abort', 'reopen-design', 'reopen-rework'))) {
            throw "Malformed recovery-log.json entry [$idx]: invalid recovery_action '$($entry.recovery_action)'."
        }
        $expectedTo = switch -CaseSensitive ($entry.recovery_action) {
            'abort'         { 'aborted' }
            'reopen-design' { 'phase-1-neon-design-revision' }
            'reopen-rework' { 'phase-5-neon-rework' }
            default         { throw "Malformed recovery-log.json entry [$idx]: unhandled recovery_action '$($entry.recovery_action)'." }
        }
        if (-not (Test-ExactString $entry.to_phase $expectedTo)) {
            throw "Malformed recovery-log.json entry [$idx]: to_phase '$($entry.to_phase)' disagrees with recovery_action '$($entry.recovery_action)' (expected '$expectedTo')."
        }
        if (-not (Test-StrictInt $entry.gate_a_round_at_recovery) -or -not (Test-StrictInt $entry.gate_b_round_at_recovery)) {
            throw "Malformed recovery-log.json entry [$idx]: recovery round counters must be strict integers."
        }
        $rGa = [long]$entry.gate_a_round_at_recovery
        $rGb = [long]$entry.gate_b_round_at_recovery
        if ($rGa -lt 0 -or $rGb -lt 0) {
            throw "Malformed recovery-log.json entry [$idx]: negative recovery round counter (gate_a=$rGa, gate_b=$rGb)."
        }
        if ($rGa -lt $prevGa -or $rGb -lt $prevGb) {
            throw "Malformed recovery-log.json entry [$idx]: non-monotonic recovery round counters."
        }
        $ts = Parse-UtcTimestamp $entry.timestamp_utc
        if ($idx -gt 0 -and $ts -lt $prevTs) {
            throw "Malformed recovery-log.json entry [$idx]: non-monotonic recovery timestamp."
        }
        $prevGa = $rGa; $prevGb = $rGb; $prevTs = $ts
        $idx++
    }
    return $parsed
}

# R6-B7 (R04), R6-B8 (R13), R8-B5, R8-M2 & R8-M4: Independently durable cycle-root promotion-attempts.json ledger (outside promotion/!)
function Read-PromotionAttemptsStrict {
    param([string]$CheckoutRoot, [string]$ResolvedCycleDir, $Cycle)
    $attPath = Join-Path $ResolvedCycleDir 'promotion-attempts.json'
    Assert-PhysicalPathInsideRoot -BaseRoot $CheckoutRoot -TargetPath $attPath -Label 'promotion-attempts.json'
    if (Test-Path -LiteralPath $attPath -PathType Container) {
        throw "Corrupt promotion-attempts.json path: '$attPath' is a directory."
    }
    if (-not (Test-Path -LiteralPath $attPath -PathType Leaf)) {
        return @()
    }
    $raw = Get-Content -LiteralPath $attPath -Raw -Encoding UTF8
    [AetherFlywheelGuardV17]::AssertRootIsArray($raw)
    $parsed = Parse-JsonStrict -JsonText $raw -Label $attPath
    if (-not ($parsed -is [System.Array])) {
        throw "Malformed promotion-attempts.json: root must be a JSON array."
    }
    $prevGb = 0
    $prevTs = [datetime]::MinValue
    $idx = 0
    foreach ($att in $parsed) {
        if (-not (Test-HasProp $att 'outcome') -or -not (Test-NonEmptyString $att.outcome)) {
            throw "Malformed promotion-attempts.json entry [$idx]: missing string outcome."
        }
        # R7-M4: Exact case-sensitive enum validation BEFORE dispatch (rejects 'in_progress' / non-canonical casing!)
        if (-not (Test-StringIn $att.outcome @('IN_PROGRESS', 'PROMOTED', 'FAILED_RESTORED', 'FAILED_RESTORED_RECEIPT_UNPERSISTED', 'FAILED_RESTORE_CORRUPT'))) {
            throw "Malformed promotion-attempts.json entry [$idx]: invalid/non-canonical outcome '$($att.outcome)'."
        }
        $allowedKeys = switch -CaseSensitive ($att.outcome) {
            'IN_PROGRESS' {
                @('schema_version', 'attempt_id', 'cycle_id', 'gate_b_round', 'gate_b_record_sha256', 'candidate_sha', 'attempted_sha256', 'prior_sha256', 'started_at_utc', 'outcome')
            }
            'PROMOTED' {
                @('schema_version', 'attempt_id', 'cycle_id', 'gate_b_round', 'gate_b_record_sha256', 'candidate_sha', 'attempted_sha256', 'prior_sha256', 'started_at_utc', 'finished_at_utc', 'outcome')
            }
            'FAILED_RESTORED' {
                @('schema_version', 'attempt_id', 'cycle_id', 'gate_b_round', 'gate_b_record_sha256', 'candidate_sha', 'attempted_sha256', 'prior_sha256', 'started_at_utc', 'finished_at_utc', 'outcome', 'restored_verified', 'restored_sha256', 'failure_reason', 'post_audit_exit')
            }
            'FAILED_RESTORED_RECEIPT_UNPERSISTED' {
                @('schema_version', 'attempt_id', 'cycle_id', 'gate_b_round', 'gate_b_record_sha256', 'candidate_sha', 'attempted_sha256', 'prior_sha256', 'started_at_utc', 'finished_at_utc', 'outcome', 'restored_verified', 'restored_sha256', 'failure_reason', 'post_audit_exit')
            }
            'FAILED_RESTORE_CORRUPT' {
                @('schema_version', 'attempt_id', 'cycle_id', 'gate_b_round', 'gate_b_record_sha256', 'candidate_sha', 'attempted_sha256', 'prior_sha256', 'started_at_utc', 'finished_at_utc', 'outcome', 'restored_verified', 'restored_sha256', 'failure_reason', 'post_audit_exit')
            }
            default {
                throw "Malformed promotion-attempts.json entry [$idx]: unknown outcome '$($att.outcome)'."
            }
        }
        Assert-ExactClosedKeyset -Obj $att -AllowedKeys $allowedKeys -Label "promotion-attempts.json[$idx]($($att.outcome))"
        if (-not (Test-ExactString $att.schema_version '2.0.0')) {
            throw "Malformed promotion-attempts.json entry [$idx]: schema_version must be '2.0.0'."
        }
        if (-not (Test-StrictInt $att.attempt_id) -or [long]$att.attempt_id -ne ($idx + 1)) {
            throw "Malformed promotion-attempts.json entry [$idx]: attempt_id must equal $($idx + 1)."
        }
        if (-not (Test-ExactString $att.cycle_id $Cycle.id)) {
            throw "Malformed promotion-attempts.json entry [$idx]: cycle_id '$($att.cycle_id)' != '$($Cycle.id)'."
        }
        if (-not (Test-StrictInt $att.gate_b_round) -or [long]$att.gate_b_round -le $prevGb) {
            throw "Malformed promotion-attempts.json entry [$idx]: gate_b_round must be a strictly increasing positive integer."
        }
        if (-not (Test-HexString $att.gate_b_record_sha256 64) -or -not (Test-HexString $att.candidate_sha 40) -or -not (Test-HexString $att.attempted_sha256 64) -or -not (Test-HexString $att.prior_sha256 64)) {
            throw "Malformed promotion-attempts.json entry [$idx]: invalid hash field."
        }
        if ($att.prior_sha256.ToUpperInvariant() -ne $Cycle.prior_binary_sha256.ToUpperInvariant()) {
            throw "Malformed promotion-attempts.json entry [$idx]: prior_sha256 '$($att.prior_sha256)' != frozen cycle prior_binary_sha256 '$($Cycle.prior_binary_sha256)'."
        }
        if (-not (Test-NonEmptyString $att.started_at_utc)) {
            throw "Malformed promotion-attempts.json entry [$idx]: started_at_utc must be a strict non-empty string."
        }
        $st = Parse-UtcTimestamp $att.started_at_utc
        if ($idx -gt 0 -and $st -lt $prevTs) {
            throw "Malformed promotion-attempts.json entry [$idx]: non-monotonic started_at_utc."
        }
        if (Test-HasProp $att 'finished_at_utc') {
            if (-not (Test-NonEmptyString $att.finished_at_utc)) {
                throw "Malformed promotion-attempts.json entry [$idx]: finished_at_utc must be a strict non-empty string."
            }
            $ft = Parse-UtcTimestamp $att.finished_at_utc
            if ($ft -lt $st) {
                throw "Malformed promotion-attempts.json entry [$idx]: finished_at_utc predates started_at_utc."
            }
        }
        if (Test-StringIn $att.outcome @('FAILED_RESTORED', 'FAILED_RESTORED_RECEIPT_UNPERSISTED')) {
            if (-not ($att.restored_verified -is [bool]) -or (-not $att.restored_verified)) {
                throw "Malformed promotion-attempts.json entry [$idx]: restored_verified must be true for $($att.outcome)."
            }
            if (-not (Test-HexString $att.restored_sha256 64) -or $att.restored_sha256.ToUpperInvariant() -ne $att.prior_sha256.ToUpperInvariant()) {
                throw "Malformed promotion-attempts.json entry [$idx]: restored_sha256 != prior_sha256."
            }
            if (-not (Test-NonEmptyString $att.failure_reason) -or -not (Test-StrictInt $att.post_audit_exit)) {
                throw "Malformed promotion-attempts.json entry [$idx]: invalid failure_reason or post_audit_exit."
            }
        } elseif (Test-ExactString $att.outcome 'FAILED_RESTORE_CORRUPT') {
            if (-not ($att.restored_verified -is [bool]) -or $att.restored_verified) {
                throw "Malformed promotion-attempts.json entry [$idx]: restored_verified must be false for FAILED_RESTORE_CORRUPT."
            }
            if (-not (Test-NonEmptyString $att.restored_sha256) -or -not (Test-NonEmptyString $att.failure_reason) -or -not (Test-StrictInt $att.post_audit_exit)) {
                throw "Malformed promotion-attempts.json entry [$idx]: invalid failure fields."
            }
        }
        $prevGb = [long]$att.gate_b_round
        $prevTs = $st
        $idx++
    }
    return $parsed
}

function Assert-CrossLedgerConsistency {
    param($State, $Cycle, [string]$CheckoutRoot, [switch]$CheckLiveBranch)
    if ($null -eq $State.active_cycle) {
        throw "Ledger mismatch: STATE.json has no active_cycle (expected '$($Cycle.id)')."
    }
    $ac = $State.active_cycle
    if (-not (Test-ExactString $ac.id $Cycle.id)) {
        throw "Cross-cycle mismatch: STATE.json active_cycle '$($ac.id)' != cycle.json '$($Cycle.id)'."
    }
    if (-not (Test-SameNormalizedPath -PathA $Cycle.checkout_root -PathB $CheckoutRoot -VerifyExistingDirIdentity)) {
        throw "Checkout mismatch: cycle.json checkout_root '$($Cycle.checkout_root)' != '$CheckoutRoot'."
    }
    if (-not (Test-SameNormalizedPath -PathA $ac.checkout_root -PathB $Cycle.checkout_root -VerifyExistingDirIdentity)) {
        throw "Ledger mismatch: STATE.json checkout_root != cycle.json checkout_root."
    }
    $expectedBranch = "flywheel/$($Cycle.id)"
    if (-not (Test-ExactString $Cycle.branch $expectedBranch) -or -not (Test-ExactString $ac.branch $expectedBranch)) {
        throw "Dedicated branch contract violated: both ledgers must bind branch '$expectedBranch' (STATE='$($ac.branch)', cycle='$($Cycle.branch)')."
    }
    # R6-B4 (R05) & R8-M4: Strict typed equality across EVERY ledger field & live Git ref (NO string interpolation — blocks 1-element arrays & soft hyphen U+00AD!)
    foreach ($ifld in @('gen', 'gate_a_round', 'gate_b_round')) {
        if (-not (Test-StrictInt $ac.$ifld) -or -not (Test-StrictInt $Cycle.$ifld)) {
            throw "Ledger type mismatch on '$ifld': both ledgers must hold strict integers."
        }
        if ([long]$ac.$ifld -ne [long]$Cycle.$ifld) {
            throw "Ledger mismatch on '$ifld': STATE.json=$($ac.$ifld) != cycle.json=$($Cycle.$ifld)."
        }
    }
    foreach ($sfld in @('version', 'title', 'base_sha', 'prior_binary_sha256', 'branch', 'phase', 'gate_a_verdict', 'gate_b_verdict', 'created_at_utc')) {
        if (-not (Test-NonEmptyString $ac.$sfld) -or -not (Test-NonEmptyString $Cycle.$sfld)) {
            throw "Ledger type mismatch on '$sfld': both ledgers must hold strict non-empty strings."
        }
        if (-not (Test-ExactString $ac.$sfld $Cycle.$sfld)) {
            throw "Ledger mismatch on '$sfld': STATE.json='$($ac.$sfld)' != cycle.json='$($Cycle.$sfld)'."
        }
    }
    if ($CheckLiveBranch) {
        $liveBranch = Invoke-GitStrict -Root $CheckoutRoot -GitArgs @('rev-parse', '--abbrev-ref', 'HEAD')
        if ([string]::IsNullOrWhiteSpace($liveBranch) -or (Test-ExactString $liveBranch 'HEAD') -or -not (Test-ExactString $liveBranch $expectedBranch)) {
            throw "Branch mismatch: live checkout branch '$liveBranch' != required dedicated branch '$expectedBranch'."
        }
    }
}

function Get-PorcelainEntriesZ {
    param([string]$Root)
    $bytes = Invoke-GitRawBytes -Root $Root -GitArgs @('status', '--porcelain=v1', '-z', '--untracked-files=all')
    if ($bytes.Length -eq 0) { return @() }
    $tokens = New-Object System.Collections.Generic.List[string]
    $start = 0
    for ($i = 0; $i -lt $bytes.Length; $i++) {
        if ($bytes[$i] -eq 0) {
            $len = $i - $start
            $tokens.Add([System.Text.Encoding]::UTF8.GetString($bytes, $start, $len))
            $start = $i + 1
        }
    }
    $entries = New-Object System.Collections.Generic.List[object]
    $idx = 0
    while ($idx -lt $tokens.Count) {
        $tok = $tokens[$idx]
        if ([string]::IsNullOrEmpty($tok) -or $tok.Length -lt 4) { $idx++; continue }
        $xy = $tok.Substring(0, 2)
        $p1 = ($tok.Substring(3)) -replace '\\', '/'
        $paths = New-Object System.Collections.Generic.List[string]
        $paths.Add($p1)
        if ($xy[0] -eq 'R' -or $xy[0] -eq 'C' -or $xy[1] -eq 'R' -or $xy[1] -eq 'C') {
            $idx++
            if ($idx -lt $tokens.Count) {
                $p2 = ($tokens[$idx]) -replace '\\', '/'
                $paths.Add($p2)
            }
        }
        $entries.Add([pscustomobject]@{
            XY    = $xy
            Paths = @($paths.ToArray())
            Raw   = "$xy $($paths -join ' <- ')"
        })
        $idx++
    }
    return $entries.ToArray()
}

# R4-B5 (P03): Reject hidden Git index flags (--assume-unchanged / --skip-worktree) that blind porcelain status!
function Assert-NoHiddenGitIndexFlags {
    param([string]$Root)
    $bytes = Invoke-GitRawBytes -Root $Root -GitArgs @('ls-files', '-v', '-z')
    if ($bytes.Length -eq 0) { return }
    $start = 0
    for ($i = 0; $i -lt $bytes.Length; $i++) {
        if ($bytes[$i] -eq 0) {
            $len = $i - $start
            if ($len -ge 3) {
                $entry = [System.Text.Encoding]::UTF8.GetString($bytes, $start, $len)
                $tag = $entry[0]
                $rel = $entry.Substring(2)
                if ([char]::IsLower($tag)) {
                    throw "Hidden Git index flag (--assume-unchanged, tag='$tag') detected on tracked file '$rel'."
                }
                if ($tag -eq [char]'S') {
                    throw "Hidden Git index flag (--skip-worktree, tag='$tag') detected on tracked file '$rel'."
                }
            }
            $start = $i + 1
        }
    }
}

# R8-B5: Validate committed & optionally live bin/aether.exe as valid PE64 matching frozen prior_binary_sha256!
function Assert-PriorBinaryPreserved {
    param(
        [string]$CheckoutRoot,
        [string]$CommitSha,
        [string]$ExpectedPriorSha = '',
        [switch]$CheckLiveTarget
    )
    $treeEntry = Invoke-GitStrict -Root $CheckoutRoot -GitArgs @('ls-tree', $CommitSha, '--', 'bin/aether.exe')
    if ([string]::IsNullOrWhiteSpace($treeEntry) -or $treeEntry -notmatch '^(100644|100755)\s+blob\s+[0-9a-f]{40}\s+bin/aether\.exe$') {
        throw "Prior target binary 'bin/aether.exe' is missing or not a regular committed blob at commit $CommitSha."
    }
    $blobBytes = Invoke-GitRawBytes -Root $CheckoutRoot -GitArgs @('show', "${CommitSha}:bin/aether.exe")
    [AetherFlywheelGuardV17]::AssertValidPe64Bytes($blobBytes, "${CommitSha}:bin/aether.exe")
    $blobSha = Get-BytesSha256 -Bytes $blobBytes
    if (-not [string]::IsNullOrEmpty($ExpectedPriorSha) -and $blobSha -ne $ExpectedPriorSha.ToUpperInvariant()) {
        throw "Prior binary violation: committed '${CommitSha}:bin/aether.exe' SHA-256 ($blobSha) != frozen prior_binary_sha256 ($($ExpectedPriorSha.ToUpperInvariant())). Candidate commits must preserve the known-good prior binary until promotion."
    }
    if ($CheckLiveTarget) {
        $liveBin = Join-Path $CheckoutRoot 'bin\aether.exe'
        Assert-PhysicalPathInsideRoot -BaseRoot $CheckoutRoot -TargetPath $liveBin -Label 'bin/aether.exe'
        if (-not (Test-Path -LiteralPath $liveBin -PathType Leaf)) {
            throw "Live target binary missing: $liveBin"
        }
        [AetherFlywheelGuardV17]::AssertValidPe64($liveBin)
        $liveSha = Get-FileSha256Strict -FilePath $liveBin
        if ($liveSha -ne $blobSha) {
            throw "Prior binary violation: live bin/aether.exe ($liveSha) != committed valid prior binary ($blobSha)."
        }
    }
    return $blobSha
}

# R8-M3: Verify tracked Git index entry for bin/aether.exe still matches committed candidate mode & blob OID!
function Assert-TargetBinaryIndexIntact {
    param([string]$Root, [string]$CandidateSha)
    $treeLine = Invoke-GitStrict -Root $Root -GitArgs @('ls-tree', $CandidateSha, '--', 'bin/aether.exe')
    if ([string]::IsNullOrWhiteSpace($treeLine) -or $treeLine -notmatch '^(100644|100755)\s+blob\s+([0-9a-f]{40})\s+bin/aether\.exe$') {
        throw "Target binary 'bin/aether.exe' is not a regular committed blob at candidate $CandidateSha."
    }
    $expectedMode = $Matches[1]
    $expectedOid = $Matches[2].ToLowerInvariant()
    $stageLine = Invoke-GitStrict -Root $Root -GitArgs @('ls-files', '--stage', '--', 'bin/aether.exe')
    if ([string]::IsNullOrWhiteSpace($stageLine) -or $stageLine -notmatch '^(100644|100755)\s+([0-9a-f]{40})\s+0\s+bin/aether\.exe$') {
        throw "Git index violation for 'bin/aether.exe': expected tracked stage-0 entry matching candidate $CandidateSha, got '$stageLine'."
    }
    $idxMode = $Matches[1]
    $idxOid = $Matches[2].ToLowerInvariant()
    if ($idxMode -ne $expectedMode -or $idxOid -ne $expectedOid) {
        throw "Git index drift for 'bin/aether.exe': index ($idxMode $idxOid) != committed candidate ($expectedMode $expectedOid)."
    }
}

function Get-NonCycleDirtyFiles {
    param([string]$Root, [string]$CycleId, [switch]$AllowPromotedTargetBinary)
    Assert-NoHiddenGitIndexFlags -Root $Root
    $entries = @(Get-PorcelainEntriesZ -Root $Root)
    if ($entries.Count -eq 0) { return @() }
    $allowedPrefix = "docs/flywheel/cycles/$CycleId/"
    $allowedFile2 = 'docs/flywheel/STATE.json'
    $allowedFile3 = 'docs/flywheel/.flywheel.lock'
    $dirty = New-Object System.Collections.Generic.List[string]
    foreach ($ent in $entries) {
        $allAllowed = $true
        foreach ($rel in $ent.Paths) {
            $ok = $rel.StartsWith($allowedPrefix, [System.StringComparison]::OrdinalIgnoreCase) -or
                  $rel.Equals($allowedFile2, [System.StringComparison]::OrdinalIgnoreCase) -or
                  $rel.Equals($allowedFile3, [System.StringComparison]::OrdinalIgnoreCase)
            # R8-M3: Only exempt working-tree-only replacement (' M') of bin/aether.exe — NEVER staged deletion ('D '), staged edits, or renames!
            if (-not $ok -and $AllowPromotedTargetBinary -and $ent.Paths.Count -eq 1 -and $ent.XY -ceq ' M' -and $rel.Equals('bin/aether.exe', [System.StringComparison]::OrdinalIgnoreCase)) {
                $ok = $true
            }
            if (-not $ok) { $allAllowed = $false; break }
        }
        if (-not $allAllowed) {
            $dirty.Add($ent.Raw)
        }
    }
    return $dirty.ToArray()
}

# R6-M3 (R12): Enforce full physical containment from checkout root for ALL in-repo/in-cycle artifacts (external path allowed ONLY for explicitly opted-in bootstrap binaries!)
function Resolve-ArtifactPathStrict {
    param(
        [string]$Root,
        [string]$ResolvedCycleDir,
        [string]$RelOrAbs,
        [string]$Label = 'artifact',
        [switch]$AllowExternalPath
    )
    if ([string]::IsNullOrWhiteSpace($RelOrAbs)) {
        throw "Empty artifact path ($Label)."
    }
    $cand = if ([System.IO.Path]::IsPathRooted($RelOrAbs)) {
        $RelOrAbs
    } else {
        $inCycle = Join-Path $ResolvedCycleDir $RelOrAbs
        if (Test-Path -LiteralPath $inCycle -PathType Leaf) { $inCycle } else { Join-Path $Root $RelOrAbs }
    }
    if (-not $AllowExternalPath) {
        Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $cand -Label $Label
    }
    if (-not (Test-Path -LiteralPath $cand -PathType Leaf)) {
        throw "Missing required artifact ($Label): '$RelOrAbs' (resolved: '$cand')."
    }
    $resolved = (Resolve-Path -LiteralPath $cand).Path
    if (-not $AllowExternalPath) {
        Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $resolved -Label $Label
    }
    return $resolved
}

# R7-B1..B3, R8-B2..B3, R9-B2..B3, R10-B2 & R11-B2: Unified per-track & bracketed negative verdict grammar + normalized exit-code separators run on EVERY non-empty line & structured JSON string of EVERY verification, audit, and leak log!
$script:NegVerdictTokenRx = '(?:FAIL(?:ED|URE|URES)?|ERROR(?:S|ED)?|MISMATCH(?:ES|ED)?|ABORT(?:ED)?|CRASH(?:ED|ES)?|PANIC(?:KED|S)?|FATAL|SKIP(?:PED)?|TIMEOUT(?:S)?|TIMED[\s_-]+OUT|NOT\s+OK|NOT\s+PASS(?:ED)?|REJECT(?:ED)?|VIOLATED|BAD|CORRUPT(?:ED)?|INCOMPLETE|BROKEN|UNVERIFIED)'
$script:NegCounterNounRx = '(?:FAIL(?:ED|URE|URES|S)?|ERROR(?:S|ED)?|MISMATCH(?:ES|ED)?|SKIP(?:PED|S)?|TIMEOUT(?:S)?|TIMED[\s_-]+OUT|CRASH(?:ED|ES)?|ABORT(?:ED|S)?|PANIC(?:KED|S)?|REJECT(?:ED|S)?)'
# R15-B4: Support parenthesized plurals such as TEST(S), CHECK(S), CASE(S), WORKLOAD(S) in count-first and keyword-first negative counters!
$script:NegCounterScopeRx = '(?:TEST(?:S|\(S\))?|CHECK(?:S|\(S\))?|CASE(?:S|\(S\))?|RUN(?:S|\(S\))?|SUITE(?:S|\(S\))?|WORKLOAD(?:S|\(S\))?|STEP(?:S|\(S\))?|ASSERTION(?:S|\(S\))?|ITEM(?:S|\(S\))?)'
$script:TrackQualRx = '(?:\s+(?:DRY[\s-]+RUN|OPT(?:IMIZATION)?|PARITY|CHECK|SUITE|TEST(?:S)?|RUN|WORKLOAD(?:S)?|AUDIT)){0,3}'
$script:UnambiguousTrackLabelRx = "(?:BOOTSTRAP$($script:TrackQualRx)|FIXED[\s-]+POINT|SOUNDNESS(?:\s+AUDIT)?|ADVERSARIAL$($script:TrackQualRx)|DIFF(?:ERENTIAL)?$($script:TrackQualRx)|HOLDOUT$($script:TrackQualRx)|LEAK\s+AUDIT|MEMORY\s+AUDIT)"
$script:AnchoredTrackLabelRx = "(?:BOOTSTRAP$($script:TrackQualRx)|FIXED[\s-]+POINT|SOUNDNESS(?:\s+AUDIT)?|AUDIT$($script:TrackQualRx)|ADVERSARIAL$($script:TrackQualRx)|DIFF(?:ERENTIAL)?$($script:TrackQualRx)|HOLDOUT$($script:TrackQualRx)|LEAK(?:\s+AUDIT)?|MEMORY(?:\s+AUDIT)?|STAGE[\s_-]*[23]|CHECKSUM|HASH|SHA-?256|DIGEST|PARITY|TEST(?:S)?|CHECK(?:S)?|VERIFY|VERIFICATION|SUITE|RUN|BUILD|RESULT|STATUS|VERDICT|OUTCOME|OVERALL|FINAL|SUMMARY)"
# R11-M2: Balanced-bracket or punctuation-safe unbracketed named holdout token + mandatory real separator!
$script:HoldoutNameGroupRx = '(?:\[([A-Za-z0-9_.:/-]+)\]|([A-Za-z0-9_./-]+(?::[A-Za-z0-9_./-]+)*))'
$script:HoldoutSepRx = '(?:\s*[:=]\s*|\s+-\s+|\s+)'

# R14-B3, R15-B3 & R16-B3: Single authoritative printed pass/fail verdict tokenizer shared across failure recognition, holdout parsing, and count reconciliation (handles compact 1/55PASSED, scoped 1/55 TESTS PASSED / 1 of 55 tests passed / 1/55 PASSING, short 1 PASS, 0 FAIL, spaced comma 1 PASSED , 00 FAILED, expanded keyed CHECKS_PASSED=1 / complete-value PASSED: 55/55.5, malformed signed/empty PASSED:, and padded zeros identically!)
function Get-ParsedPrintedPassFailVerdicts {
    param([string]$TrimmedLine)
    $items = New-Object System.Collections.Generic.List[object]
    if ([string]::IsNullOrEmpty($TrimmedLine)) { return ,$items }
    $fracSpans = New-Object System.Collections.Generic.List[object]
    $scRx = $script:NegCounterScopeRx
    # 1. Fraction pass/fail verdicts (e.g. 55/55 PASSED, 0 FAILED; 1/55 TESTS PASSED, 0 FAILED; 1 of 55 tests passed, 0 failed; 1/55 PASSING; 1/55PASSED, 0 FAILED; signed/decimal malformed fractions)
    foreach ($fm in [regex]::Matches($TrimmedLine, "(?i)(?<![A-Za-z0-9_])([+-]?\d+(?:\.\d+)?)\s*(?:/|\bof\b)\s*([+-]?\d+(?:\.\d+)?)\s*(?:$scRx\s+)?PASS(?:ED|ING)?(?:\s*[,;]\s*([+-]?\d+(?:\.\d+)?)\s*(?:$scRx\s+)?FAIL(?:ED)?)?\b")) {
        $fracSpans.Add([pscustomobject]@{ Start = $fm.Index; End = ($fm.Index + $fm.Length) })
        $pRaw = $fm.Groups[1].Value; $tRaw = $fm.Groups[2].Value
        $fRaw = if ($fm.Groups[3].Success -and -not [string]::IsNullOrEmpty($fm.Groups[3].Value)) { $fm.Groups[3].Value } else { '0' }
        if ($pRaw -notmatch '^\d+$' -or $tRaw -notmatch '^\d+$' -or $fRaw -notmatch '^\d+$') {
            $items.Add([pscustomobject]@{ Kind = 'malformed'; Passed = 0; Total = 0; Failed = 1 })
        } else {
            $items.Add([pscustomobject]@{ Kind = 'frac'; Passed = [int]$pRaw; Total = [int]$tRaw; Failed = [int]$fRaw })
        }
    }
    # 2. Pair pass/fail verdicts (e.g. 1 PASS, 0 FAIL; 1 PASSED , 00 FAILED; 1 PASSED, 0/55 FAILED; 55PASSED, 0 FAILED; 1 TESTS PASSED, 0 FAILED) outside fraction spans!
    foreach ($pm in [regex]::Matches($TrimmedLine, "(?i)(?<![A-Za-z0-9_/])([+-]?\d+(?:\.\d+)?)\s*(?:$scRx\s+)?PASS(?:ED|ING)?\s*[,;/]\s*([+-]?\d+(?:\.\d+)?)(?:\s*(?:/|\bof\b)\s*([+-]?\d+(?:\.\d+)?))?\s*(?:$scRx\s+)?FAIL(?:ED)?\b")) {
        $inFrac = $false
        foreach ($sp in $fracSpans) {
            if ($pm.Index -ge $sp.Start -and $pm.Index -lt $sp.End) { $inFrac = $true; break }
        }
        if ($inFrac) { continue }
        $pRaw2 = $pm.Groups[1].Value; $fRaw2 = $pm.Groups[2].Value
        $fDen2 = if ($pm.Groups[3].Success -and -not [string]::IsNullOrEmpty($pm.Groups[3].Value)) { $pm.Groups[3].Value } else { '' }
        if ($pRaw2 -notmatch '^\d+$' -or $fRaw2 -notmatch '^\d+$' -or (-not [string]::IsNullOrEmpty($fDen2) -and $fDen2 -notmatch '^0*[1-9]\d*$')) {
            $items.Add([pscustomobject]@{ Kind = 'malformed'; Passed = 0; Total = 0; Failed = 1 })
        } elseif (-not [string]::IsNullOrEmpty($fDen2)) {
            $items.Add([pscustomobject]@{ Kind = 'frac'; Passed = [int]$pRaw2; Total = [int]$fDen2; Failed = [int]$fRaw2 })
        } else {
            $pCnt2 = [int]$pRaw2
            $items.Add([pscustomobject]@{ Kind = 'pair'; Passed = $pCnt2; Total = $pCnt2; Failed = [int]$fRaw2 })
        }
    }
    # 3. Keyed PASSED / PASSED_COUNT / TESTS_PASSED / CHECKS_PASSED declarations — captures the ENTIRE value token so PASSED: 55/55.5 is ALWAYS rejected as malformed!
    foreach ($km in [regex]::Matches($TrimmedLine, '(?i)(?<![A-Za-z0-9_])(?:(?:TESTS?|CHECKS?|CASES?|RUNS?|SUITES?|WORKLOADS?)_PASSED|PASSED_(?:TESTS?|CHECKS?|CASES?|RUNS?|SUITES?|WORKLOADS?)|PASS(?:ED)?_COUNT|PASSED)[""'']?\s*(?::|=(?!=))(?:[ \t]*("[^"]*"|''[^'']*''|\d+[ \t]*(?:/|\bof\b)[ \t]*[^\s,;)\]}]+|[^\s,;)\]}]+)|[ \t]*(?:$|[,;)\]}]))')) {
        $valRaw = if ($km.Groups[1].Success) { $km.Groups[1].Value.Trim() } else { '' }
        if ($valRaw -match '^(?i)true$') {
            continue
        } elseif ($valRaw -match '^(?i)(\d+)\s*(?:/|\bof\b)\s*(\d+)$') {
            $items.Add([pscustomobject]@{ Kind = 'frac'; Passed = [int]$Matches[1]; Total = [int]$Matches[2]; Failed = 0 })
        } elseif ($valRaw -match '^(\d+)$') {
            $pCntK = [int]$Matches[1]
            $items.Add([pscustomobject]@{ Kind = 'keyed'; Passed = $pCntK; Total = $pCntK; Failed = 0 })
        } else {
            $items.Add([pscustomobject]@{ Kind = 'malformed'; Passed = 0; Total = 0; Failed = 1 })
        }
    }
    # 4. Standalone terminal-label N PASSED (e.g. FINAL RESULT: 1 PASSED, FINAL RESULT: 1 TEST PASS) outside fraction/pair spans (never matching [GATE 1 PASSED]!)
    foreach ($sm in [regex]::Matches($TrimmedLine, "(?i)(?:(?:FINAL\s+RESULT|SUMMARY|RESULT|OVERALL|TOTAL|VERDICT)\s*[:=]\s*|\(\s*)([+-]?\d+(?:\.\d+)?)\s*(?:$scRx\s+)?PASS(?:ED|ING)?\b")) {
        $numIdx = $sm.Groups[1].Index
        $inExisting = $false
        foreach ($sp in $fracSpans) {
            if ($numIdx -ge $sp.Start -and $numIdx -lt $sp.End) { $inExisting = $true; break }
        }
        if ($inExisting) { continue }
        # Skip if immediately followed by a pair separator + FAIL/FAILED (already handled by #2)
        $afterPos = $sm.Index + $sm.Length
        $tailSub = if ($afterPos -lt $TrimmedLine.Length) { $TrimmedLine.Substring($afterPos) } else { '' }
        if ($tailSub -match "(?i)^\s*[,;/]\s*[+-]?\d+(?:\.\d+)?\s*(?:$scRx\s+)?FAIL(?:ED)?\b") { continue }
        $pRawS = $sm.Groups[1].Value
        if ($pRawS -notmatch '^\d+$') {
            $items.Add([pscustomobject]@{ Kind = 'malformed'; Passed = 0; Total = 0; Failed = 1 })
        } else {
            $pCntS = [int]$pRawS
            $items.Add([pscustomobject]@{ Kind = 'standalone'; Passed = $pCntS; Total = $pCntS; Failed = 0 })
        }
    }
    return ,$items
}

function Assert-LineNoExplicitFailure {
    param([string]$TrimmedLine, [string]$TrackName, [string]$LogPath)
    if ([string]::IsNullOrEmpty($TrimmedLine)) { return }
    $throwFail = {
        param([string]$Detail = '')
        if ($TrackName -like 'leak_*') {
            throw "Leak track '$TrackName' reported failure or leak-detector error in '$LogPath': $TrimmedLine"
        }
        if ([string]::IsNullOrEmpty($Detail)) {
            throw "Verification track '$TrackName' log ($LogPath) reported explicit failure despite exit 0: $TrimmedLine"
        }
        throw "Verification track '$TrackName' log ($LogPath) reported explicit failure despite exit 0 ($Detail): $TrimmedLine"
    }

    # Step 1 (R9-B3, R14-B3, R15-B3 & R16 Clarification): Bracketed negative tokens (e.g. [FAILED], [TIMEOUT], [TIMEOUT: 0]) are ALWAYS treated as explicit failure tags (never zero counters), checked BEFORE any counter scrubbing, alongside ALL parsed pass/fail verdicts!
    if ($TrimmedLine -match "(?i)\[\s*$($script:NegVerdictTokenRx)\b") {
        & $throwFail
    }
    foreach ($v in (Get-ParsedPrintedPassFailVerdicts -TrimmedLine $TrimmedLine)) {
        if ($v.Kind -ceq 'malformed' -or $v.Failed -ne 0 -or $v.Passed -le 0 -or ($v.Kind -ceq 'frac' -and $v.Passed -ne $v.Total)) {
            $reason = if ($v.Kind -ceq 'malformed') { 'malformed pass/fail verdict' } elseif ($v.Kind -ceq 'frac') { 'incomplete/failed pass summary' } else { 'failed summary' }
            & $throwFail $reason
        }
    }

    # Reject ambiguous count-preceded keyed negative counters such as '1 FAILED: 0' or '1/55 FAILED: 0' BEFORE scrubbing!
    if ($TrimmedLine -match "(?i)(?<![A-Za-z0-9_./])[+-]?(?:0x[0-9a-f]+|\d+(?:\.\d+)?)(?:\s*(?:/|\bof\b)\s*[+-]?(?:0x[0-9a-f]+|\d+(?:\.\d+)?))?\s+(?:$($script:NegCounterScopeRx)\s+)?$($script:NegCounterNounRx)\s*(?::|=(?!=))") {
        & $throwFail 'ambiguous count-preceded failure field'
    }

    # Step 2 (R15-B4, R15-M2 & R16-B2): Consume EVERY keyword-first negative counter, complete exit-code declaration, fractional negative counter (N/M FAILED, N of M FAILED, N/M TESTS TIMED OUT), and single count-first negative counter BEFORE bare-token checks!
    $scrubChars = $TrimmedLine.ToCharArray()
    $kwNegRx = "(?i)(?<![A-Za-z0-9_])(?:(?:$($script:NegCounterScopeRx)|NUM|TOTAL)[\s_-]+)?$($script:NegCounterNounRx)(?:[\s_-]+(?:COUNT|NUM|TOTAL|$($script:NegCounterScopeRx)))?[""']?\s*(?::|=(?!=))(?:[ \t]*(""[^""]*""|'[^']*'|[^\s,;)\]}]+)|[ \t]*(?:$|[,;)\]}]))"
    foreach ($km in [regex]::Matches($TrimmedLine, $kwNegRx)) {
        $kv = if ($km.Groups[1].Success) { $km.Groups[1].Value.Trim() } else { '' }
        if ($kv -notmatch '^(?i)(?:0+|false)$') {
            & $throwFail
        }
        for ($si = $km.Index; $si -lt ($km.Index + $km.Length); $si++) {
            $scrubChars[$si] = ' '
        }
    }
    $afterKw = New-Object System.String (,$scrubChars)

    # Step 2a-exit (R16-B2): Validate COMPLETE value after every recognized exit-code declaration (rejecting +1, -1, 1, +0, -0, 0x1, quoted/empty/malformed; accepting ONLY unsigned 0/00)!
    $exitCodeRx = '(?i)(?<![A-Za-z0-9_])(?:EXIT[""'']?\s*(?::|=(?!=))|(?:EXIT[\s_-]+(?:CODE|STATUS)|RETURN[\s_-]+CODE)[""'']?\s*(?::|=(?!=)|\s+-\s+|\s+)|EXITED\s+WITH\s+(?:EXIT\s+)?(?:CODE|STATUS)\s*(?::|=(?!=)|\s+-\s+|\s+))(?:[ \t]*("[^"]*"|''[^'']*''|[^\s,;)\]}]+)|[ \t]*(?:$|[,;)\]}]))'
    foreach ($em in [regex]::Matches($afterKw, $exitCodeRx)) {
        $ev = if ($em.Groups[1].Success) { $em.Groups[1].Value.Trim() } else { '' }
        if ($ev -notmatch '^0+$') {
            & $throwFail 'nonzero or malformed exit code'
        }
        for ($si = $em.Index; $si -lt ($em.Index + $em.Length); $si++) {
            $scrubChars[$si] = ' '
        }
    }
    $afterExit = New-Object System.String (,$scrubChars)

    # Step 2b-frac (R16-B2): Fractional negative counters (e.g. 1/55 FAILED, 1/55 TESTS TIMED OUT, 1 of 55 FAILED, 0/55 FAILED) BEFORE single count-first counters!
    $fracNegRx = "(?i)(?<![A-Za-z0-9_./])([+-]?(?:0x[0-9a-f]+|\d+(?:\.\d+)?))\s*(?:/|\bof\b)\s*([+-]?(?:0x[0-9a-f]+|\d+(?:\.\d+)?))\s*(?:$($script:NegCounterScopeRx)\s+)?$($script:NegCounterNounRx)(?:\s+$($script:NegCounterScopeRx))?\b"
    foreach ($fmNeg in [regex]::Matches($afterExit, $fracNegRx)) {
        $numNeg = $fmNeg.Groups[1].Value.Trim()
        $denNeg = $fmNeg.Groups[2].Value.Trim()
        if ($numNeg -notmatch '^0+$' -or $denNeg -notmatch '^0*[1-9]\d*$') {
            & $throwFail 'nonzero or malformed failure fraction'
        }
        for ($si = $fmNeg.Index; $si -lt ($fmNeg.Index + $fmNeg.Length); $si++) {
            $scrubChars[$si] = ' '
        }
    }
    $afterFrac = New-Object System.String (,$scrubChars)

    # Step 2b-single: Single count-first negative counters (e.g. 0 SKIPPED, 1 FAILED, 1 FAILED TEST(S), 1 TEST(S) FAILED)
    $cntNegRx = "(?i)(?<![A-Za-z0-9_./])([+-]?(?:0x[0-9a-f]+|\d+(?:\.\d+)?))\s*(?:$($script:NegCounterScopeRx)\s+)?$($script:NegCounterNounRx)(?:\s+$($script:NegCounterScopeRx))?\b"
    foreach ($cm in [regex]::Matches($afterFrac, $cntNegRx)) {
        $cv = $cm.Groups[1].Value.Trim()
        if ($cv -notmatch '^0+$') {
            & $throwFail
        }
        for ($si = $cm.Index; $si -lt ($cm.Index + $cm.Length); $si++) {
            $scrubChars[$si] = ' '
        }
    }
    $scrubbed = (New-Object System.String (,$scrubChars)).Trim()
    if ([string]::IsNullOrEmpty($scrubbed)) { return }

    # Step 3: Run remaining structural negative checks on the unconsumed remainder (non-zero/malformed counters already rejected; validated zero counters scrubbed)!
    if ($scrubbed -match '(?i)(?<![A-Za-z0-9_/])0+\s*/\s*\d+\s*PASS(?:ED)?\b' -or
        $scrubbed -match '(?i)(?<![A-Za-z0-9_/])0+\s*PASSED\b' -or
        $scrubbed -match "(?i)^(?:===+\s*|\[\s*)?$($script:AnchoredTrackLabelRx)(?:\s*\])?[""']?\s*(?:[:=\-]\s*|\s+)[""']?$($script:NegVerdictTokenRx)(?:\b|[:\-(\s.,;]|$)" -or
        $scrubbed -match "(?i)^\[\s*(?:HOLDOUT|WORKLOAD|KERNEL|SUITE|TRACK)\s+[A-Za-z0-9_.:/-]+\s*\]\s*(?:[:=\-]\s*|\s+)$($script:NegVerdictTokenRx)(?:\b|[:\-(\s.,;]|$)" -or
        $scrubbed -match "(?i)\b$($script:UnambiguousTrackLabelRx)(?:\s*\])?[""']?\s*(?:[:=\-]\s*|\s+)[""']?$($script:NegVerdictTokenRx)(?:\b|[:\-(\s.,;]|$)" -or
        $scrubbed -match "(?i)\b(?:RESULT|STATUS|VERDICT|OUTCOME|OVERALL|FINAL|AUDIT|TEST|CHECK|VERIFY|SUITE|RUN|BUILD|BOOTSTRAP|HOLDOUT|DIFF(?:ERENTIAL)?|ADVERSARIAL|SUMMARY)[""']?\s*(?:[:=]|-)\s*[""']?(?:$($script:NegVerdictTokenRx)|FALSE|NO)(?:\b|[:\-(\s.,;]|$)" -or
        $scrubbed -match "(?i)\b(?:AUDIT|TEST|CHECK|VERIFY|HOLDOUT|DIFF(?:ERENTIAL)?|BOOTSTRAP|FIXED[\s-]+POINT|LEAK\s+AUDIT|MEMORY\s+AUDIT|CHECKSUM|HASH|SHA-?256|DIGEST|PARITY|RESULT|STATUS|VERDICT|OUTCOME|OVERALL|FINAL)\s+(?:FAIL(?:ED|URE)?|MISMATCH(?:ED)?|VIOLATED|ABORT(?:ED)?|ERROR|REJECT(?:ED)?|SKIP(?:PED)?|TIMEOUT|TIMED[\s_-]+OUT|CRASH(?:ED)?|PANIC(?:KED)?)(?:\b|[:\-(\s.,;]|$)" -or
        $scrubbed -match "(?i)^\s*HOLDOUT\s+.+?\s+$($script:NegVerdictTokenRx)(?:\s*[:\-(\s.,;].*|\.?)$" -or
        $scrubbed -match "(?i)\b(?:HOLDOUT|WORKLOAD|KERNEL|SUITE|TRACK)\s+\[?[A-Za-z0-9_.:/-]+\]?\s*(?:[:=\-]\s*|\s+)$($script:NegVerdictTokenRx)(?:\b|[:\-(\s.,;]|$)" -or
        $scrubbed -match '(?i)"(?:ok|pass|passed|success)"\s*:\s*false\b' -or
        $scrubbed -match '(?i)\b(?:COMPARISON\s+SKIPPED|TEST(?:S|\(S\))?\s+SKIPPED|CHECK(?:S|\(S\))?\s+SKIPPED|NOT\s+RUN|NOT\s+EXECUTED|SKIPPED)\b' -or
        $scrubbed -match "(?i)(?:^|[,;|]\s*)$($script:NegVerdictTokenRx)(?:\b|[:\-(\s.,;]|$)" -or
        $scrubbed -match '(?i)^\s*EXCEPTION\b' -or
        $scrubbed -match '(?i)\b(?:EXIT(?:[\s_-]+(?:CODE|STATUS))?|RETURN[\s_-]+CODE)\s*(?:[:=]|-)\s*[+-]?0*[1-9]\d*\b' -or
        $scrubbed -match '(?i)\b(?:EXIT[\s_-]+(?:CODE|STATUS)|RETURN[\s_-]+CODE)\s+[+-]?0*[1-9]\d*\b' -or
        $scrubbed -match '(?i)\bEXITED\s+WITH\s+(?:EXIT\s+)?(?:CODE|STATUS)\s+[+-]?0*[1-9]\d*\b' -or
        $scrubbed -match '(?i)(?:Stage-2\s*!=\s*Stage-3|fixed[\s-]+point\s+violated)') {
        & $throwFail
    }
}

function Assert-JsonStringsNoExplicitFailure {
    param($ExtractedStrings, [string]$TrackName, [string]$LogPath)
    if ($null -eq $ExtractedStrings) { return }
    foreach ($s in $ExtractedStrings) {
        if ([string]::IsNullOrWhiteSpace($s)) { continue }
        $sNorm = ($s -replace "`r`n", "`n") -replace "`r", "`n"
        foreach ($sln in ($sNorm -split "`n")) {
            $st = $sln.Trim()
            if ([string]::IsNullOrEmpty($st)) { continue }
            Assert-LineNoExplicitFailure -TrimmedLine $st -TrackName $TrackName -LogPath $LogPath
        }
    }
}

# R10-B3, R11-B3 & R11-M1: Reconcile ALL observed structured counts AND printed counts (works even when no numeric summary exists, e.g. fixture AUDIT OK!)
function Assert-ObservedJsonCountsAgreeWithSummary {
    param($JsonRes, [int]$SummaryTotal, [string]$TrackName, [string]$LogPath)
    if ($null -eq $JsonRes) { return }
    $expected = if ($SummaryTotal -gt 0) { [long]$SummaryTotal } else { [long]-1 }
    foreach ($pair in @(
        @{ Kind = 'total'; List = $JsonRes.ObservedTotalCounts },
        @{ Kind = 'executed'; List = $JsonRes.ObservedExecutedCounts },
        @{ Kind = 'passed'; List = $JsonRes.ObservedPassedCounts }
    )) {
        foreach ($c in $pair.List) {
            if ($expected -lt 0) {
                $expected = [long]$c
            } elseif ([long]$c -ne $expected) {
                throw "Verification track '$TrackName' log ($LogPath) reported contradictory structured $($pair.Kind) count ($c) vs expected/peer count ($expected)."
            }
        }
    }
}

# R13-B5: Shared helpers scoping canonical track summary headers and extracting printed pass/summary counts (N/N PASSED and N PASSED, 0 FAILED) from non-JSON prose/summary lines!
function Get-CanonicalSummaryTrackFamily {
    param([string]$TrimmedLine)
    if ([string]::IsNullOrEmpty($TrimmedLine)) { return $null }
    if ($TrimmedLine -match '^(?i)===+\s*AUDIT\s+SUMMARY\s*:\s*\d+\s*/\s*\d+\s+PASSED,\s*\d+\s+FAILED\s*===+$') { return 'soundness_audit' }
    if ($TrimmedLine -match '^(?i)===+\s*BOOTSTRAP(?:\s+DRY[\s-]+RUN)?\s+SUMMARY\s*:\s*\d+\s*(?:/\s*\d+\s*)?PASSED,\s*\d+\s+FAILED\s*===+$') { return 'bootstrap_dry_run' }
    if ($TrimmedLine -match '^(?i)===+\s*ADVERSARIAL(?:\s+(?:SUITE|TESTS?))?\s+SUMMARY\s*:\s*\d+\s*(?:/\s*\d+\s*)?PASSED,\s*\d+\s+FAILED\s*===+$') { return 'adversarial_tests' }
    if ($TrimmedLine -match '^(?i)===+\s*DIFFERENTIAL(?:\s+(?:OPT(?:IMIZATION)?|PARITY|CHECK|SUITE))?\s+SUMMARY\s*:\s*\d+\s*(?:/\s*\d+\s*)?PASSED,\s*\d+\s+FAILED\s*===+$') { return 'differential_opt_check' }
    if ($TrimmedLine -match '^(?i)===+\s*HOLDOUT(?:\s+(?:SUITE|WORKLOADS?|TESTS?))?\s+SUMMARY\s*:\s*\d+\s*(?:/\s*\d+\s*)?PASSED,\s*\d+\s+FAILED\s*===+$') { return 'holdout' }
    if ($TrimmedLine -match '^(?i)===+\s*LEAK(?:\s+(?:AUDIT|CHECK|SUITE|TESTS?))?\s+SUMMARY\s*:\s*\d+\s*(?:/\s*\d+\s*)?PASSED,\s*\d+\s+FAILED\s*===+$') { return 'leak' }
    return $null
}

function Get-TrackFamilyKey {
    param([string]$TrackName)
    if ($TrackName.StartsWith('holdout:', [System.StringComparison]::Ordinal)) { return 'holdout' }
    if ($TrackName -like 'leak_*') { return 'leak' }
    return $TrackName
}

function Extract-LinePrintedPassCounts {
    param([string]$TrimmedLine)
    $list = New-Object System.Collections.Generic.List[int]
    if ([string]::IsNullOrEmpty($TrimmedLine)) { return ,$list }
    foreach ($v in (Get-ParsedPrintedPassFailVerdicts -TrimmedLine $TrimmedLine)) {
        if ($v.Failed -eq 0 -and $v.Passed -gt 0 -and ($v.Kind -ne 'frac' -or $v.Passed -eq $v.Total)) {
            $list.Add($v.Passed)
        }
    }
    return ,$list
}

# R13-B4 & R15-B5: Unified live-memory qualifier & unit vocabulary shared across plain-text leak scanners (1-to-1 parity with C# LiveQualifierRx & MemUnitRx)!
$script:LiveQualTextRx = '(?:live|active|unfreed|outstanding|remaining|in[\s_.-]?use|retained|dangling)'
$script:MemUnitTextRx = '(?:alloc(?:s|ation|ations|ated)?|bytes?|size|total|num|blocks?|objects?|chunks?|count|mem(?:ory)?|heap|nodes?|items?)'

# R3-B3, R4-B3 (P11), R5-B2 (Q02), R6-B3 (R10), R7-B3, R8-B4, R9-B4, R9-M4, R9-m2, R10-B4..B5, R12-Leak, R13-B4 & R13-M1..M2: Intact-line positive verdict matching + structured JSON validation & string scanning + non-JSON prose/plain-text checks!
function Assert-ZeroLeakLog {
    param([string]$TrackName, [string]$LogPath, [switch]$RequireTrackMarker)
    if (-not (Test-Path -LiteralPath $LogPath -PathType Leaf)) {
        throw "Leak track '$TrackName' log missing: $LogPath"
    }
    $fi = Get-Item -LiteralPath $LogPath
    if ($fi.Length -le 0) {
        throw "Leak track '$TrackName' log is empty: $LogPath"
    }
    $rawText = Get-Content -LiteralPath $LogPath -Raw -Encoding UTF8
    $normRaw = ($rawText -replace "`r`n", "`n") -replace "`r", "`n"
    # R9-B4, R9-m2 & R10-B4..B5: Inspect complete multi-line JSON objects/arrays across the FULL stream FIRST!
    $jsonRes = [AetherFlywheelGuardV17]::InspectStreamJson($normRaw, $TrackName, $LogPath)
    Assert-JsonStringsNoExplicitFailure -ExtractedStrings $jsonRes.ExtractedStrings -TrackName $TrackName -LogPath $LogPath

    $shortTrack = if ($TrackName -match '^leak_(.+)$') { $Matches[1] } else { $TrackName }
    $escTrack = [regex]::Escape($TrackName)
    $escShort = [regex]::Escape($shortTrack)
    $passCount = 0
    $trackPassCount = 0
    $leakPrintedCounts = New-Object System.Collections.Generic.List[int]

    # R10-B4: Match positive [LEAK AUDIT PASS] verdicts EXCLUSIVELY on INTACT ORIGINAL lines (NEVER on JSON-stripped lines!)
    foreach ($rawLine in ($normRaw -split "`n")) {
        $rt = $rawLine.Trim()
        if ([string]::IsNullOrEmpty($rt)) { continue }
        if ($rt -match "(?i)^\[LEAK\s+AUDIT\s+PASS(?:\s*[:\-]\s*|\s+)(?:$escTrack|$escShort)\]\s+0\s+leaked\s+allocations\.?$" -or
            $rt -match "(?i)^(?:$escTrack|$escShort)\s*[:\-]\s*\[LEAK\s+AUDIT\s+PASS\]\s+0\s+leaked\s+allocations\.?$") {
            $passCount++
            $trackPassCount++
            continue
        }
        if ($rt -match '(?i)^\[LEAK\s+AUDIT\s+PASS(?:\s*[:\-]\s*|\s+)[A-Za-z0-9_.-]+\]\s+0\s+leaked\s+allocations\.?$' -or
            $rt -match '(?i)^[A-Za-z0-9_.-]+\s*[:\-]\s*\[LEAK\s+AUDIT\s+PASS\]\s+0\s+leaked\s+allocations\.?$') {
            continue
        }
        if ($rt -match '(?i)^\[LEAK\s+AUDIT\s+PASS\]\s+0\s+leaked\s+allocations\.?$') {
            $passCount++
            continue
        }
    }

    # Combine non-JSON StrippedText lines AND decoded JSON string lines with EXACT (CharOffset, SubOrder, LineIdx, CharInLine) stream provenance for negative checks, count reconciliation, and unified position-ordered lifetime/leak scanning (never crediting JSON strings as positive passes!)
    $plainCheckEntries = New-Object System.Collections.Generic.List[object]
    $sLinesArr = $jsonRes.StrippedText -split "`n"
    $curCharOff = 0
    foreach ($sLine in $sLinesArr) {
        $plainCheckEntries.Add([pscustomobject]@{ CharOffset = $curCharOff; SubOrder = 0; LineIdx = 0; Text = $sLine })
        $curCharOff += $sLine.Length + 1
    }
    foreach ($jSpan in $jsonRes.ExtractedStringSpans) {
        if ([string]::IsNullOrWhiteSpace($jSpan.Text)) { continue }
        $jsNorm = ($jSpan.Text -replace "`r`n", "`n") -replace "`r", "`n"
        $subIdx = 0
        foreach ($jsLn in ($jsNorm -split "`n")) {
            $plainCheckEntries.Add([pscustomobject]@{ CharOffset = $jSpan.CharOffset; SubOrder = $jSpan.SubOrder; LineIdx = $subIdx; Text = $jsLn })
            $subIdx++
        }
    }

    # R13-M1, R13-B5, R14-B3 & R14-C1: Run negative checks & printed summary count extraction on BOTH non-JSON StrippedText AND decoded JSON strings!
    $foreignLeakSummaries = @{}
    foreach ($entry in $plainCheckEntries) {
        $st = $entry.Text.Trim()
        if ([string]::IsNullOrEmpty($st)) { continue }
        if ($st -match '(?i)^\[LEAK\s+AUDIT\s+PASS(?:(?:\s*[:\-]\s*|\s+)[A-Za-z0-9_.-]+)?\]\s+0\s+leaked\s+allocations\.?$' -or
            $st -match '(?i)^[A-Za-z0-9_.-]+\s*[:\-]\s*\[LEAK\s+AUDIT\s+PASS\]\s+0\s+leaked\s+allocations\.?$') {
            continue
        }
        Assert-LineNoExplicitFailure -TrimmedLine $st -TrackName $TrackName -LogPath $LogPath
        $sumFam = Get-CanonicalSummaryTrackFamily -TrimmedLine $st
        foreach ($pc in (Extract-LinePrintedPassCounts -TrimmedLine $st)) {
            if ($null -ne $sumFam -and $sumFam -cne 'leak') {
                if ($foreignLeakSummaries.ContainsKey($sumFam) -and $foreignLeakSummaries[$sumFam] -ne $pc) {
                    throw "Leak track '$TrackName' log ($LogPath) reported conflicting printed '$sumFam' summary counts ($($foreignLeakSummaries[$sumFam]) vs $pc)."
                }
                $foreignLeakSummaries[$sumFam] = $pc
            } else {
                $leakPrintedCounts.Add($pc)
            }
        }
    }

    # R12-Leak & R13-B3: Reconcile printed leak summary counts and structured test counts (total/executed/passed)!
    $unifiedLeakCount = 0
    foreach ($lc in $leakPrintedCounts) {
        if ($unifiedLeakCount -eq 0) { $unifiedLeakCount = $lc }
        elseif ($lc -ne $unifiedLeakCount) {
            throw "Leak track '$TrackName' log ($LogPath) reported conflicting printed pass/summary counts ($unifiedLeakCount vs $lc)."
        }
    }
    Assert-ObservedJsonCountsAgreeWithSummary -JsonRes $jsonRes -SummaryTotal $unifiedLeakCount -TrackName $TrackName -LogPath $LogPath

    # R14-B5, R15-B5, R15-M1, R15-M4, R16-B4, R16-B5 & R16-M1: Zero-skip assignment-boundary plain-text scanner (NO 4-word cap, NEVER skips assignments after unrecognized logging prefixes like 'JIT:', 'PE64:', 'AetherScope:', 'memory:') + ONE unified (CharOffset, SubOrder) position-ordered lifetime stream across plain text, decoded JSON strings, and JSON objects!
    $fallbackLeakRx = "(?i)(?:leak(?:ed|s|[a-z0-9_.-]*)?|$($script:LiveQualTextRx)(?:[\s_.-]+[a-z0-9]+){0,2}[\s_.-]+$($script:MemUnitTextRx)|$($script:LiveQualTextRx)[\s_.-]*$($script:MemUnitTextRx)|$($script:MemUnitTextRx)[\s_.-]*(?:$($script:LiveQualTextRx)|leaked))"
    $allAllocCounts = New-Object System.Collections.Generic.List[object]
    $allFreedCounts = New-Object System.Collections.Generic.List[object]
    $allAllocBytes = New-Object System.Collections.Generic.List[object]
    $allFreedBytes = New-Object System.Collections.Generic.List[object]
    foreach ($tc in $jsonRes.TimedAllocCounts) { $allAllocCounts.Add([pscustomobject]@{ CharOffset = $tc.CharOffset; SubOrder = $tc.SubOrder; LineIdx = 0; CharInLine = 0; Value = $tc.Value }) }
    foreach ($tc in $jsonRes.TimedFreedCounts) { $allFreedCounts.Add([pscustomobject]@{ CharOffset = $tc.CharOffset; SubOrder = $tc.SubOrder; LineIdx = 0; CharInLine = 0; Value = $tc.Value }) }
    foreach ($tc in $jsonRes.TimedAllocBytes)  { $allAllocBytes.Add([pscustomobject]@{ CharOffset = $tc.CharOffset; SubOrder = $tc.SubOrder; LineIdx = 0; CharInLine = 0; Value = $tc.Value }) }
    foreach ($tc in $jsonRes.TimedFreedBytes)  { $allFreedBytes.Add([pscustomobject]@{ CharOffset = $tc.CharOffset; SubOrder = $tc.SubOrder; LineIdx = 0; CharInLine = 0; Value = $tc.Value }) }

    foreach ($entry in $plainCheckEntries) {
        $rawLineText = $entry.Text
        $trimmed = $rawLineText.Trim()
        if ([string]::IsNullOrEmpty($trimmed)) { continue }
        if ($trimmed -match '(?i)^\[LEAK\s+AUDIT\s+PASS(?:(?:\s*[:\-]\s*|\s+)[A-Za-z0-9_.-]+)?\]\s+0\s+leaked\s+allocations\.?$' -or
            $trimmed -match '(?i)^[A-Za-z0-9_.-]+\s*[:\-]\s*\[LEAK\s+AUDIT\s+PASS\]\s+0\s+leaked\s+allocations\.?$') {
            continue
        }
        # R13-M2 & R14-C1: Exempt already-validated & reconciled canonical passing LEAK SUMMARY lines (plain OR decoded JSON string!) from the unstructured memory-counter digit fallback!
        if ($trimmed -match '^(?i)===+\s*LEAK(?:\s+(?:AUDIT|CHECK|SUITE|TESTS?))?\s+SUMMARY\s*:\s*(\d+)\s*(?:/\s*(\d+)\s*)?PASSED,\s*(\d+)\s+FAILED\s*===+$') {
            $lpSum = [int]$Matches[1]
            $ltSumOk = ([string]::IsNullOrEmpty($Matches[2]) -or $lpSum -eq [int]$Matches[2])
            $lfSumOk = ([int]$Matches[3] -eq 0)
            if ($lpSum -gt 0 -and $ltSumOk -and $lfSumOk) { continue }
        }
        # Reject ANY sanitizer or leak-detector verdict (incl. LeakSanitizer/ASan/Valgrind/plural memory leaks!)
        if ($trimmed -match '(?i)(\b(?:LeakSanitizer|AddressSanitizer|MemorySanitizer|UBSan|Valgrind|CRT\s+MEMORY\s+LEAK)\b|\bdetected\s+(?:memory\s+)?leaks?\b|\bmemory\s+leaks?\b|\bleaks?\s+detected\b|\bFAILURE\b|\bPANIC\b|\bHEAP\s+CORRUPT)') {
            throw "Leak track '$TrackName' reported failure or leak-detector error in '$LogPath': $trimmed"
        }

        $unconsumedChars = $trimmed.ToCharArray()
        $tLen = $trimmed.Length
        $lineAllocCnt = $null; $lineAllocCntOrd = 0
        $lineFreedCnt = $null; $lineFreedCntOrd = 0
        $lineAllocB = $null; $lineAllocBOrd = 0
        $lineFreedB = $null; $lineFreedBOrd = 0

        # Collect every unquoted ':' or single '=' assignment boundary in ascending index order!
        $sepPositions = New-Object System.Collections.Generic.List[int]
        $inQ = [char]0
        $escQ = $false
        for ($ci = 0; $ci -lt $tLen; $ci++) {
            $ch = $trimmed[$ci]
            if ($inQ -ne [char]0) {
                if ($escQ) { $escQ = $false }
                elseif ($ch -eq '\') { $escQ = $true }
                elseif ($ch -eq $inQ) { $inQ = [char]0 }
                continue
            }
            if ($ch -eq '"' -or $ch -eq "'") {
                $inQ = $ch
                continue
            }
            if ($ch -eq ':') {
                $sepPositions.Add($ci)
            } elseif ($ch -eq '=') {
                $prevC = if ($ci -gt 0) { $trimmed[$ci - 1] } else { [char]0 }
                $nextC = if ($ci + 1 -lt $tLen) { $trimmed[$ci + 1] } else { [char]0 }
                if ($prevC -ne '=' -and $prevC -ne '!' -and $prevC -ne '<' -and $prevC -ne '>' -and $nextC -ne '=') {
                    $sepPositions.Add($ci)
                }
            }
        }

        $lastConsumedEnd = 0
        foreach ($sepIdx in $sepPositions) {
            if ($sepIdx -lt $lastConsumedEnd) { continue }
            # Walk left from separator across optional whitespace and optional quote, then collect ALL contiguous identifier words (NO 4-word cap!)
            $kEnd = $sepIdx - 1
            while ($kEnd -ge $lastConsumedEnd -and ($trimmed[$kEnd] -eq ' ' -or $trimmed[$kEnd] -eq "`t")) { $kEnd-- }
            if ($kEnd -ge $lastConsumedEnd -and ($trimmed[$kEnd] -eq '"' -or $trimmed[$kEnd] -eq "'")) { $kEnd-- }
            if ($kEnd -lt $lastConsumedEnd) { continue }

            $wordStarts = New-Object System.Collections.Generic.List[int]
            $scanP = $kEnd
            while ($scanP -ge $lastConsumedEnd) {
                $wEnd = $scanP
                while ($scanP -ge $lastConsumedEnd) {
                    $wc = $trimmed[$scanP]
                    $isIdChar = ($wc -ge 'A' -and $wc -le 'Z') -or ($wc -ge 'a' -and $wc -le 'z') -or ($wc -ge '0' -and $wc -le '9') -or $wc -eq '_' -or $wc -eq '.' -or $wc -eq '-'
                    if (-not $isIdChar) { break }
                    $scanP--
                }
                $wStart = $scanP + 1
                if ($wStart -gt $wEnd) { break }
                $firstChar = $trimmed[$wStart]
                if (-not (($firstChar -ge 'A' -and $firstChar -le 'Z') -or ($firstChar -ge 'a' -and $firstChar -le 'z'))) { break }
                $wordStarts.Add($wStart)
                # Continue left only across spaces/tabs!
                $wsCount = 0
                while ($scanP -ge $lastConsumedEnd -and ($trimmed[$scanP] -eq ' ' -or $trimmed[$scanP] -eq "`t")) {
                    $scanP--; $wsCount++
                }
                if ($wsCount -eq 0) { break }
            }
            $wCount = $wordStarts.Count
            if ($wCount -le 0) { continue }

            $chosenCls = ''
            $chosenKey = ''
            $chosenStartOffset = -1
            # Pass 1: Shortest-to-longest suffix checking IsLiveOrLeakCounterKey (so e.g. 'live user native heap allocations=7' is ALWAYS live_or_leak, never benign 'allocations'!)
            for ($wi = 0; $wi -lt $wCount; $wi++) {
                $ws = $wordStarts[$wi]
                $candKey = $trimmed.Substring($ws, $kEnd - $ws + 1)
                if ([AetherFlywheelGuardV17]::IsLiveOrLeakCounterKey($candKey)) {
                    $chosenCls = 'live_or_leak'
                    $chosenKey = $candKey
                    $chosenStartOffset = $ws
                    break
                }
            }
            # Pass 2: Longest-to-shortest benign lifetime/peak key if no live_or_leak suffix matched!
            if ([string]::IsNullOrEmpty($chosenCls)) {
                for ($wi = $wCount - 1; $wi -ge 0; $wi--) {
                    $ws = $wordStarts[$wi]
                    $candKey = $trimmed.Substring($ws, $kEnd - $ws + 1)
                    $cls = [AetherFlywheelGuardV17]::ClassifyLeakPlainKey($candKey)
                    if (-not [string]::IsNullOrEmpty($cls) -and $cls -cne 'live_or_leak') {
                        $chosenCls = $cls
                        $chosenKey = $candKey
                        $chosenStartOffset = $ws
                        break
                    }
                }
            }
            # CRITICAL (R16-B4): Unrecognized prefix keys (e.g. 'JIT:', 'PE64:', 'AetherScope:', 'memory:') DO NOT advance $lastConsumedEnd — scanning continues immediately at the next separator!
            if ([string]::IsNullOrEmpty($chosenCls)) { continue }

            # Walk right from separator to capture complete value (quoted string OR unquoted token extending across grouped ',\d' numerals like '0,512')!
            $vPos = $sepIdx + 1
            while ($vPos -lt $tLen -and ($trimmed[$vPos] -eq ' ' -or $trimmed[$vPos] -eq "`t")) { $vPos++ }
            $vStart = $vPos
            $vEnd = $vPos
            if ($vPos -lt $tLen) {
                $fc = $trimmed[$vPos]
                if ($fc -eq '"' -or $fc -eq "'") {
                    $qChar = $fc
                    $vPos++
                    $qEsc = $false
                    while ($vPos -lt $tLen) {
                        $qc = $trimmed[$vPos]
                        if ($qEsc) { $qEsc = $false }
                        elseif ($qc -eq '\') { $qEsc = $true }
                        elseif ($qc -eq $qChar) { $vPos++; break }
                        $vPos++
                    }
                    $vEnd = $vPos
                } else {
                    while ($vPos -lt $tLen) {
                        $vc = $trimmed[$vPos]
                        if ($vc -eq ' ' -or $vc -eq "`t" -or $vc -eq ';' -or $vc -eq ')' -or $vc -eq ']' -or $vc -eq '}') { break }
                        if ($vc -eq ',') {
                            if ($vPos + 1 -lt $tLen -and $trimmed[$vPos + 1] -ge '0' -and $trimmed[$vPos + 1] -le '9') {
                                $vPos++; continue
                            }
                            break
                        }
                        $vPos++
                    }
                    $vEnd = $vPos
                }
            }
            $kvVal = $trimmed.Substring($vStart, $vEnd - $vStart)
            if ($chosenCls -ceq 'live_or_leak') {
                if ([string]::IsNullOrEmpty($kvVal) -or $kvVal -notmatch '^0$') {
                    throw "Leak track '$TrackName' reported nonzero or malformed leak count (empty/hex/boolean/quoted/ambiguous '$chosenKey=$kvVal') in '$LogPath': $trimmed"
                }
                # Guard against ambiguous trailing bare numeric token after zero live counter (e.g. 'live_bytes=0 512' or 'live_bytes=0, 512')!
                $afterTail = if ($vEnd -lt $tLen) { $trimmed.Substring($vEnd) } else { '' }
                if ($afterTail -match '^(?:,[ \t]*|[ \t]+)([+-]?(?:0x[0-9a-fA-F]+|\d+(?:\.\d+)?))(?![ \t]*(?:/|\bof\b|[A-Za-z0-9_]*[ \t]*(?:PASS(?:ED|ING)?|FAIL(?:ED)?|SKIP(?:PED)?|ERROR|TIMEOUT)))') {
                    throw "Leak track '$TrackName' reported ambiguous trailing numeric token after zero leak counter ('$chosenKey=0 $($Matches[1])') in '$LogPath': $trimmed"
                }
            } else {
                if ([string]::IsNullOrEmpty($kvVal) -or $kvVal -notmatch '^(?:0|[1-9]\d*)$') {
                    throw "Leak track '$TrackName' reported malformed plain-text lifetime/peak counter ('$chosenKey=$kvVal') in '$LogPath': $trimmed"
                }
                $lv = [long]$kvVal
                switch -CaseSensitive ($chosenCls) {
                    'alloc_count' {
                        if ($null -ne $lineAllocCnt -and $lineAllocCnt -ne $lv) {
                            throw "Leak track '$TrackName' reported conflicting plain-text allocation counters ($lineAllocCnt vs '$chosenKey=$lv') in '$LogPath': $trimmed"
                        }
                        if ($null -eq $lineAllocCnt) { $lineAllocCntOrd = $chosenStartOffset }
                        $lineAllocCnt = $lv
                    }
                    'freed_count' {
                        if ($null -ne $lineFreedCnt -and $lineFreedCnt -ne $lv) {
                            throw "Leak track '$TrackName' reported conflicting plain-text deallocation counters ($lineFreedCnt vs '$chosenKey=$lv') in '$LogPath': $trimmed"
                        }
                        if ($null -eq $lineFreedCnt) { $lineFreedCntOrd = $chosenStartOffset }
                        $lineFreedCnt = $lv
                    }
                    'alloc_bytes' {
                        if ($null -ne $lineAllocB -and $lineAllocB -ne $lv) {
                            throw "Leak track '$TrackName' reported conflicting plain-text allocated-bytes counters ($lineAllocB vs '$chosenKey=$lv') in '$LogPath': $trimmed"
                        }
                        if ($null -eq $lineAllocB) { $lineAllocBOrd = $chosenStartOffset }
                        $lineAllocB = $lv
                    }
                    'freed_bytes' {
                        if ($null -ne $lineFreedB -and $lineFreedB -ne $lv) {
                            throw "Leak track '$TrackName' reported conflicting plain-text freed-bytes counters ($lineFreedB vs '$chosenKey=$lv') in '$LogPath': $trimmed"
                        }
                        if ($null -eq $lineFreedB) { $lineFreedBOrd = $chosenStartOffset }
                        $lineFreedB = $lv
                    }
                }
            }
            for ($ui = $chosenStartOffset; $ui -lt $vEnd; $ui++) {
                $unconsumedChars[$ui] = ' '
            }
            $lastConsumedEnd = $vEnd
        }

        if ($null -ne $lineAllocCnt -and $null -ne $lineFreedCnt -and $lineAllocCnt -ne $lineFreedCnt) {
            throw "Leak track '$TrackName' reported unbalanced plain-text allocation/deallocation counts (allocated=$lineAllocCnt, freed=$lineFreedCnt) in '$LogPath': $trimmed"
        }
        if ($null -ne $lineAllocB -and $null -ne $lineFreedB -and $lineAllocB -ne $lineFreedB) {
            throw "Leak track '$TrackName' reported unbalanced plain-text allocated/freed bytes (allocated=$lineAllocB, freed=$lineFreedB) in '$LogPath': $trimmed"
        }
        if ($null -ne $lineAllocCnt) { $allAllocCounts.Add([pscustomobject]@{ CharOffset = $entry.CharOffset; SubOrder = $entry.SubOrder; LineIdx = $entry.LineIdx; CharInLine = $lineAllocCntOrd; Value = [long]$lineAllocCnt }) }
        if ($null -ne $lineFreedCnt) { $allFreedCounts.Add([pscustomobject]@{ CharOffset = $entry.CharOffset; SubOrder = $entry.SubOrder; LineIdx = $entry.LineIdx; CharInLine = $lineFreedCntOrd; Value = [long]$lineFreedCnt }) }
        if ($null -ne $lineAllocB)   { $allAllocBytes.Add([pscustomobject]@{ CharOffset = $entry.CharOffset; SubOrder = $entry.SubOrder; LineIdx = $entry.LineIdx; CharInLine = $lineAllocBOrd; Value = [long]$lineAllocB }) }
        if ($null -ne $lineFreedB)   { $allFreedBytes.Add([pscustomobject]@{ CharOffset = $entry.CharOffset; SubOrder = $entry.SubOrder; LineIdx = $entry.LineIdx; CharInLine = $lineFreedBOrd; Value = [long]$lineFreedB }) }

        # Run unstructured fallback ONLY on unconsumed prose (already-validated zero live counters & balanced lifetime counters scrubbed!)
        $unconsumed = (New-Object System.String (,$unconsumedChars)).Trim()
        if (-not [string]::IsNullOrEmpty($unconsumed) -and $unconsumed -match $fallbackLeakRx) {
            if ($unconsumed -match '(?i)(?:\b0x[0-9a-f]+\b|\b0*[1-9]\d*\b|\b0{2,}\b|-\d+|\d+\.\d+|\btrue\b|\byes\b|!=|\bfail|\berror|\bdetected|[:=]\s*$)') {
                throw "Leak track '$TrackName' reported nonzero or malformed leak count (hex/boolean/ambiguous) in '$LogPath': $trimmed"
            }
            if ($unconsumed -match '(?i)leaked') {
                throw "Leak track '$TrackName' contains non-canonical leak statement in '$LogPath' (only exact '[LEAK AUDIT PASS] 0 leaked allocations' allowed): $trimmed"
            }
        }
    }

    # R16-B5 & R16-M1: Unified position-ordered lifetime balance across JSON objects, plain-text assignments, and decoded JSON messages!
    if ($allAllocCounts.Count -gt 0 -and $allFreedCounts.Count -gt 0) {
        $ak = (@($allAllocCounts | Sort-Object CharOffset, SubOrder, LineIdx, CharInLine | ForEach-Object { $_.Value }) -join ',')
        $fk = (@($allFreedCounts | Sort-Object CharOffset, SubOrder, LineIdx, CharInLine | ForEach-Object { $_.Value }) -join ',')
        if ($ak -ne $fk) {
            $jsonOnlyCnt = ($allAllocCounts.Count -eq $jsonRes.TimedAllocCounts.Count) -and ($allFreedCounts.Count -eq $jsonRes.TimedFreedCounts.Count)
            $plainOnlyCnt = ($jsonRes.TimedAllocCounts.Count -eq 0) -and ($jsonRes.TimedFreedCounts.Count -eq 0)
            if ($jsonOnlyCnt) {
                throw "Leak track '$TrackName' log ($LogPath) reported stream-wide unbalanced structured JSON allocation/deallocation counts (allocated=[$ak], freed=[$fk])."
            } elseif ($plainOnlyCnt) {
                throw "Leak track '$TrackName' log ($LogPath) reported stream-wide unbalanced plain-text allocation/deallocation counts (allocated=[$ak], freed=[$fk])."
            } else {
                throw "Leak track '$TrackName' log ($LogPath) reported cross-format unbalanced allocation/deallocation counts (allocated=[$ak], freed=[$fk])."
            }
        }
    }
    if ($allAllocBytes.Count -gt 0 -and $allFreedBytes.Count -gt 0) {
        $abk = (@($allAllocBytes | Sort-Object CharOffset, SubOrder, LineIdx, CharInLine | ForEach-Object { $_.Value }) -join ',')
        $fbk = (@($allFreedBytes | Sort-Object CharOffset, SubOrder, LineIdx, CharInLine | ForEach-Object { $_.Value }) -join ',')
        if ($abk -ne $fbk) {
            $jsonOnlyBytes = ($allAllocBytes.Count -eq $jsonRes.TimedAllocBytes.Count) -and ($allFreedBytes.Count -eq $jsonRes.TimedFreedBytes.Count)
            $plainOnlyBytes = ($jsonRes.TimedAllocBytes.Count -eq 0) -and ($jsonRes.TimedFreedBytes.Count -eq 0)
            if ($jsonOnlyBytes) {
                throw "Leak track '$TrackName' log ($LogPath) reported stream-wide unbalanced structured JSON allocated/freed bytes (allocated=[$abk], freed=[$fbk])."
            } elseif ($plainOnlyBytes) {
                throw "Leak track '$TrackName' log ($LogPath) reported stream-wide unbalanced plain-text allocated/freed bytes (allocated=[$abk], freed=[$fbk])."
            } else {
                throw "Leak track '$TrackName' log ($LogPath) reported cross-format unbalanced allocated/freed bytes (allocated=[$abk], freed=[$fbk])."
            }
        }
    }
    if ($RequireTrackMarker -and $trackPassCount -lt 1) {
        throw "Shared leak log '$LogPath' does not contain an explicit track-qualified '[LEAK AUDIT PASS: $TrackName] 0 leaked allocations' verdict for '$TrackName' (cannot reuse one undifferentiated leak log across multiple leak tracks)."
    }
    if ($passCount -lt 1) {
        throw "Leak track '$TrackName' log '$LogPath' does not contain an explicit '[LEAK AUDIT PASS] 0 leaked allocations' verdict line."
    }
}

# R5-B2 (Q17) & R6-B1 (R14): Case-insensitive key matching recursively validates ALL status/failure flags across benchmark JSON!
function Assert-BenchmarkNoFailureFlagsRecursive {
    param($Obj, [string]$PathLabel)
    if ($null -eq $Obj -or $Obj -is [string] -or $Obj -is [ValueType]) { return }
    if ($Obj -is [System.Array]) {
        for ($i = 0; $i -lt $Obj.Length; $i++) {
            Assert-BenchmarkNoFailureFlagsRecursive -Obj $Obj[$i] -PathLabel "$PathLabel[$i]"
        }
        return
    }
    if ($Obj -is [pscustomobject]) {
        foreach ($p in $Obj.PSObject.Properties) {
            $k = $p.Name
            $kLow = $k.ToLowerInvariant()
            $v = $p.Value
            if ($kLow -eq 'ok' -or $kLow -eq 'parity_ok' -or $kLow -eq 'pass' -or $kLow -eq 'passed' -or $kLow -eq 'success') {
                if (-not ($v -is [bool]) -or (-not $v)) {
                    throw "Benchmark '$PathLabel.$k' reported ok=false or invalid non-boolean value ('$v')."
                }
            } elseif ($kLow -eq 'fail' -or $kLow -eq 'failed' -or $kLow -eq 'failure' -or $kLow -eq 'failures' -or $kLow -eq 'fail_count' -or $kLow -eq 'exit_code' -or $kLow -eq 'exitcode') {
                if (-not (Test-StrictIntZero $v)) {
                    throw "Benchmark '$PathLabel.$k' reported nonzero or non-integer failure field ('$v')."
                }
            } elseif ($kLow -eq 'error' -or $kLow -eq 'errors' -or $kLow -eq 'error_count') {
                if ($v -is [System.Array]) {
                    if ($v.Length -gt 0) { throw "Benchmark '$PathLabel.$k' is non-empty ($($v.Length) errors)." }
                } elseif (-not (Test-StrictIntZero $v)) {
                    throw "Benchmark '$PathLabel.$k' reported nonzero or invalid value ('$v')."
                }
            } elseif ($kLow -eq 'status' -or $kLow -eq 'verdict') {
                if (-not (Test-NonEmptyString $v) -or ($v -notmatch '^(?i)(ok|pass|passed|success)$')) {
                    throw "Benchmark '$PathLabel.$k' reported non-passing status ('$v')."
                }
            } else {
                Assert-BenchmarkNoFailureFlagsRecursive -Obj $v -PathLabel "$PathLabel.$k"
            }
        }
    }
}

# R5-B3 (Q03), R5-M7 (Q14), R6-B2 (R01), R7-B2, R9-B3 & R10-B3..B4: Stream-level JSON telemetry + JSON string scanning + intact-line anchored verdict + summary cross-check!
function Assert-PostAuditLogPassed {
    param([string]$AuditText, [string]$Label = 'post-promotion-audit.log')
    if ([string]::IsNullOrWhiteSpace($AuditText)) {
        throw "Audit log ($Label) produced empty output (non-empty audit log required)."
    }
    $normAudit = ($AuditText -replace "`r`n", "`n") -replace "`r", "`n"
    $jsonRes = [AetherFlywheelGuardV17]::InspectStreamJson($normAudit, 'soundness_audit', $Label)
    Assert-JsonStringsNoExplicitFailure -ExtractedStrings $jsonRes.ExtractedStrings -TrackName 'soundness_audit' -LogPath $Label

    # R13-M1, R13-B5, R14-B3..B4 & R14-C1: Run negative checks & printed final-result count collection on BOTH non-JSON StrippedText AND decoded JSON strings FIRST (decoded strings participate in contradiction/reconciliation, NEVER as positive verdicts)!
    $auditCheckLines = New-Object System.Collections.Generic.List[string]
    foreach ($sLine in ($jsonRes.StrippedText -split "`n")) { $auditCheckLines.Add($sLine) }
    foreach ($jStr in $jsonRes.ExtractedStrings) {
        if ([string]::IsNullOrWhiteSpace($jStr)) { continue }
        $jsNorm = ($jStr -replace "`r`n", "`n") -replace "`r", "`n"
        foreach ($jsLn in ($jsNorm -split "`n")) { $auditCheckLines.Add($jsLn) }
    }
    $auditPrintedCounts = New-Object System.Collections.Generic.List[int]
    $foreignAuditSummaries = @{}
    foreach ($sLine in $auditCheckLines) {
        $st = $sLine.Trim()
        if ([string]::IsNullOrEmpty($st)) { continue }
        Assert-LineNoExplicitFailure -TrimmedLine $st -TrackName 'soundness_audit' -LogPath $Label
        $sumFam = Get-CanonicalSummaryTrackFamily -TrimmedLine $st
        foreach ($pc in (Extract-LinePrintedPassCounts -TrimmedLine $st)) {
            if ($null -ne $sumFam -and $sumFam -cne 'soundness_audit') {
                if ($foreignAuditSummaries.ContainsKey($sumFam) -and $foreignAuditSummaries[$sumFam] -ne $pc) {
                    throw "Post-promotion audit log ($Label) reported conflicting printed '$sumFam' summary counts ($($foreignAuditSummaries[$sumFam]) vs $pc)."
                }
                $foreignAuditSummaries[$sumFam] = $pc
            } else {
                $auditPrintedCounts.Add($pc)
            }
        }
    }

    # R10-B4 & R15-M3: Match positive verdicts EXCLUSIVELY on INTACT ORIGINAL lines, while checking malformed non-canonical AUDIT SUMMARY lines on non-JSON StrippedText so escaped vs literal JSON messages reconcile identically without falsely triggering on valid JSON strings!
    $lines = $normAudit -split "`n"
    $strippedLines = $jsonRes.StrippedText -split "`n"
    $structuredSummary = $null
    $hasFixtureOk = $false
    for ($li = 0; $li -lt $lines.Length; $li++) {
        $t = $lines[$li].Trim()
        $st = if ($li -lt $strippedLines.Length) { $strippedLines[$li].Trim() } else { '' }
        if ([string]::IsNullOrEmpty($t)) { continue }
        if ($t -match '^(?i)===\s*AUDIT\s+SUMMARY:\s*(\d+)\s*/\s*(\d+)\s+PASSED,\s*(\d+)\s+FAILED\s*===$') {
            $pCnt = [int]$Matches[1]
            $totCnt = [int]$Matches[2]
            $fCnt = [int]$Matches[3]
            if ($fCnt -ne 0 -or $pCnt -le 0 -or $pCnt -ne $totCnt) {
                throw "Post-promotion audit summary ($Label) did not pass completely: $t"
            }
            $candSum = "$pCnt/$totCnt"
            if ($null -ne $structuredSummary -and -not (Test-ExactString $structuredSummary $candSum)) {
                throw "Post-promotion audit log ($Label) contains conflicting AUDIT SUMMARY verdicts ('$structuredSummary' vs '$candSum')."
            }
            $structuredSummary = $candSum
        } elseif ($t -match '^(?i)AUDIT\s+OK\.?$') {
            $hasFixtureOk = $true
        } elseif ($st -match '(?i)AUDIT\s+SUMMARY') {
            throw "Post-promotion audit log ($Label) contains non-canonical, prefixed, or quoted AUDIT SUMMARY line: $t"
        }
    }
    $unifiedAuditCount = 0
    foreach ($ac in $auditPrintedCounts) {
        if ($unifiedAuditCount -eq 0) {
            $unifiedAuditCount = $ac
        } elseif ($ac -ne $unifiedAuditCount) {
            throw "Post-promotion audit log ($Label) reported conflicting printed pass/final-result counts ($unifiedAuditCount vs $ac)."
        }
    }
    if ($null -ne $structuredSummary -and $hasFixtureOk) {
        throw "Post-promotion audit log ($Label) contains ambiguous mixed verdict formats (both structured summary and fixture AUDIT OK)."
    }
    if ($null -ne $structuredSummary) {
        # R10-B3, R11-B3 & R13-B5: Cross-check structured telemetry & all printed final-result counts against AUDIT SUMMARY!
        Assert-ObservedJsonCountsAgreeWithSummary -JsonRes $jsonRes -SummaryTotal $unifiedAuditCount -TrackName 'soundness_audit' -LogPath $Label
        return $structuredSummary
    }
    if ($hasFixtureOk) {
        # R11-B3 & R13-B5: Reconcile split structured telemetry AND any printed final-result counts even on fixture AUDIT OK!
        Assert-ObservedJsonCountsAgreeWithSummary -JsonRes $jsonRes -SummaryTotal $unifiedAuditCount -TrackName 'soundness_audit' -LogPath $Label
        return 'VERIFIED (exit=0, fixture AUDIT OK)'
    }
    throw "Post-promotion audit log ($Label) missing required positive terminal verdict ('=== AUDIT SUMMARY: N/N PASSED, 0 FAILED ===' or 'AUDIT OK')."
}

# R6-M1 (R14), R7-B1..B3, R8-B2..B3, R9-B2..B4, R9-M4..M5, R10-B2..B4, R10-M3..M4, R11-M1..M3 & R11-m1: Intact-line positive verdicts, order-independent per-scope count reconciliation, balanced-bracket holdout grammar, and strict single-declaration complete-field bootstrap parsing!
function Assert-VerificationTrackLogPassed {
    param(
        [string]$TrackName,
        [string]$LogPath,
        [switch]$RequireExplicitNamedPass,
        [string]$ExpectedStage2Sha = '',
        [string]$ExpectedStage3Sha = '',
        [long]$ExpectedStage2Size = -1,
        [long]$ExpectedStage3Size = -1
    )
    if (-not (Test-Path -LiteralPath $LogPath -PathType Leaf)) {
        throw "Verification track '$TrackName' log missing: $LogPath"
    }
    $fi = Get-Item -LiteralPath $LogPath
    if ($fi.Length -le 0) {
        throw "Verification track '$TrackName' log is empty: $LogPath"
    }
    if ($TrackName -like 'leak_*') {
        Assert-ZeroLeakLog -TrackName $TrackName -LogPath $LogPath -RequireTrackMarker:$RequireExplicitNamedPass
        return
    }
    $text = Get-Content -LiteralPath $LogPath -Raw -Encoding UTF8
    if ($TrackName -ceq 'soundness_audit') {
        $null = Assert-PostAuditLogPassed -AuditText $text -Label $LogPath
        return
    }
    $normText = ($text -replace "`r`n", "`n") -replace "`r", "`n"
    # R9-B3, R10-B3..B4 & R11-B3..B4: Decode and validate ALL structured JSON objects & arrays (including scalar-only arrays!) across the FULL stream FIRST!
    $jsonRes = [AetherFlywheelGuardV17]::InspectStreamJson($normText, $TrackName, $LogPath)
    Assert-JsonStringsNoExplicitFailure -ExtractedStrings $jsonRes.ExtractedStrings -TrackName $TrackName -LogPath $LogPath

    # R10-B4: Match positive verdicts & explicit failures EXCLUSIVELY on INTACT ORIGINAL lines (NEVER JSON-stripped text!)
    $lines = $normText -split "`n"
    $hasPositive = $false
    $recordedSummary = $null
    $trackCounts = New-Object System.Collections.Generic.List[int]
    $isHoldout = $TrackName.StartsWith('holdout:', [System.StringComparison]::Ordinal)
    $holdoutName = if ($isHoldout) { $TrackName.Substring(8) } else { '' }
    if (-not $isHoldout -and -not (Test-StringIn $TrackName @('bootstrap_dry_run', 'adversarial_tests', 'differential_opt_check'))) {
        throw "Unknown verification track '$TrackName'."
    }
    # R10-M3, R11-M1, R14-B2 & R16-B6: Strict Ordinal workload identity + exact stream-ordered tracking across intact AND decoded named holdouts (credit stays strictly intact-only!)
    $namedHoldoutsPassed = New-Object 'System.Collections.Generic.HashSet[string]' ([System.StringComparer]::Ordinal)
    $namedHoldoutFirstSeenOrder = New-Object System.Collections.Generic.List[string]
    $allNamedHoldoutEvents = New-Object System.Collections.Generic.List[object]
    $namedHoldoutCounts = New-Object 'System.Collections.Generic.Dictionary[string,System.Collections.Generic.List[int]]' ([System.StringComparer]::Ordinal)
    $hasGenericHoldoutPass = $false
    $declaredS2Sha = ''
    $declaredS3Sha = ''
    $declaredS2Size = [long]-1
    $declaredS3Size = [long]-1
    $seenS2Sha = $false
    $seenS3Sha = $false
    $seenS2Size = $false
    $seenS3Size = $false

    # R13-M1, R13-B5, R14-B3..B4, R14-B6, R14-C1 & R16-B6: Inspect BOTH non-JSON StrippedText AND decoded JSON strings with exact (CharOffset, SubOrder, LineIdx) stream provenance (NEVER crediting JSON strings as positive verdicts)!
    $inspectEntries = New-Object System.Collections.Generic.List[object]
    $curTrackCharOff = 0
    foreach ($sLine in ($jsonRes.StrippedText -split "`n")) {
        $inspectEntries.Add([pscustomobject]@{ CharOffset = $curTrackCharOff; SubOrder = 0; LineIdx = 0; Text = $sLine })
        $curTrackCharOff += $sLine.Length + 1
    }
    foreach ($jSpan in $jsonRes.ExtractedStringSpans) {
        if ([string]::IsNullOrWhiteSpace($jSpan.Text)) { continue }
        $jsNorm = ($jSpan.Text -replace "`r`n", "`n") -replace "`r", "`n"
        $subIdx = 0
        foreach ($jsLn in ($jsNorm -split "`n")) {
            $inspectEntries.Add([pscustomobject]@{ CharOffset = $jSpan.CharOffset; SubOrder = $jSpan.SubOrder; LineIdx = $subIdx; Text = $jsLn })
            $subIdx++
        }
    }

    $curTrackFamily = Get-TrackFamilyKey -TrackName $TrackName
    $foreignTrackSummaries = @{}
    foreach ($iEntry in $inspectEntries) {
        $st = $iEntry.Text.Trim()
        if ([string]::IsNullOrEmpty($st)) { continue }
        Assert-LineNoExplicitFailure -TrimmedLine $st -TrackName $TrackName -LogPath $LogPath
        # R15-B2 & R16-B6: Classify generic holdout suite syntax (including colon/equals/dash separators like 'HOLDOUT SUITE: PASS (...)') BEFORE named holdout syntax!
        $isGenericHoldoutLine = ($isHoldout -and ($st -match "^(?i)HOLDOUT\s+(?:(?:SUITE|WORKLOAD|CHECK|TESTS?)$($script:HoldoutSepRx))?(?:PASS(?:ED)?|OK)(?:\s*\((?:0\s+mismatches|.*)\))?\.?$"))
        $isNamedHoldoutLine = $false
        if ($isHoldout -and (-not $isGenericHoldoutLine) -and ($st -match "^(?i)HOLDOUT\s+$($script:HoldoutNameGroupRx)$($script:HoldoutSepRx)(?:PASS(?:ED)?|OK)(?:\s*\((?:0\s+mismatches|.*)\))?\.?$")) {
            $isNamedHoldoutLine = $true
            $namedFromInspect = if (-not [string]::IsNullOrEmpty($Matches[1])) { $Matches[1] } else { $Matches[2] }
            $allNamedHoldoutEvents.Add([pscustomobject]@{ CharOffset = $iEntry.CharOffset; SubOrder = $iEntry.SubOrder; LineIdx = $iEntry.LineIdx; Name = $namedFromInspect })
            foreach ($hv in (Extract-LinePrintedPassCounts -TrimmedLine $st)) {
                if (-not $namedHoldoutCounts.ContainsKey($namedFromInspect)) {
                    $namedHoldoutCounts[$namedFromInspect] = New-Object System.Collections.Generic.List[int]
                }
                $namedHoldoutCounts[$namedFromInspect].Add($hv)
            }
        }
        if (-not $isNamedHoldoutLine) {
            $sumFam = Get-CanonicalSummaryTrackFamily -TrimmedLine $st
            foreach ($pc in (Extract-LinePrintedPassCounts -TrimmedLine $st)) {
                if ($null -ne $sumFam -and $sumFam -cne $curTrackFamily) {
                    if ($foreignTrackSummaries.ContainsKey($sumFam) -and $foreignTrackSummaries[$sumFam] -ne $pc) {
                        throw "Verification track '$TrackName' log ($LogPath) reported conflicting printed '$sumFam' summary counts ($($foreignTrackSummaries[$sumFam]) vs $pc)."
                    }
                    $foreignTrackSummaries[$sumFam] = $pc
                } else {
                    $trackCounts.Add($pc)
                }
            }
        }
        if ($TrackName -ceq 'bootstrap_dry_run') {
            # R9-M5 & R14-B6: Reject live promotion banner on BOTH non-JSON text AND decoded JSON strings (spelling-invariant)!
            if ($st -match '(?i)\[\s*PROMOTED\s*\]' -or $st -match '(?i)\bPROMOTED\b.*(?:bin[\\/]aether\.exe|Flywheel\s+generation\s+advanced)') {
                throw "Verification track 'bootstrap_dry_run' log ($LogPath) reported live promotion ([PROMOTED]) instead of a dry-run bootstrap: $st"
            }
            # R13-M3 & R14-B6: Reject ANY malformed Stage-2/3 size or SHA-256 declaration missing ':'/'=' separator on BOTH non-JSON text AND decoded JSON strings!
            if ($st -match '(?i)\bStage[\s_-]*(2|3)\s+(?:size|SHA-?256)\b(?!\s*[:=])') {
                throw "Bootstrap log ($LogPath) contains malformed Stage-$($Matches[1]) size/SHA-256 declaration missing ':'/'=' separator: $st"
            }
            # R9-M5, R10-M4, R11-M3, R11-m1, R13-M3 & R14-B6: Complete-field SHA-256 declaration parsing across non-JSON text + decoded JSON strings (counted once per stage/field)!
            $shaDecls = [regex]::Matches($st, '(?i)\bStage[\s_-]*(2|3)\s+SHA-?256\s*[:=][ \t]*(.*?)(?=(?:[ \t]*[,;][ \t]*|[ \t]+)\bStage[\s_-]*(?:2|3)\s+(?:size|SHA-?256)\s*[:=]|$)')
            foreach ($sm in $shaDecls) {
                $stageNum = $sm.Groups[1].Value
                $rawField = $sm.Groups[2].Value.Trim()
                if ($rawField -notmatch '^([0-9a-fA-F]{64})\.?$') {
                    throw "Bootstrap log ($LogPath) declared empty or malformed Stage-$stageNum SHA-256 '$rawField': $st"
                }
                $dUp = $Matches[1].ToUpperInvariant()
                if ($stageNum -eq '2') {
                    if (-not [string]::IsNullOrEmpty($ExpectedStage2Sha) -and $dUp -ne $ExpectedStage2Sha.ToUpperInvariant()) {
                        throw "Bootstrap log ($LogPath) declared Stage-2 SHA-256 ($dUp) != actual Stage-2 binary ($($ExpectedStage2Sha.ToUpperInvariant()))."
                    }
                    if ($seenS2Sha) {
                        throw "Bootstrap log ($LogPath) contains repeated Stage-2 SHA-256 declaration (at most one declaration per stage and field is permitted): $st"
                    }
                    $seenS2Sha = $true
                    $declaredS2Sha = $dUp
                } else {
                    if (-not [string]::IsNullOrEmpty($ExpectedStage3Sha) -and $dUp -ne $ExpectedStage3Sha.ToUpperInvariant()) {
                        throw "Bootstrap log ($LogPath) declared Stage-3 SHA-256 ($dUp) != actual Stage-3 binary ($($ExpectedStage3Sha.ToUpperInvariant()))."
                    }
                    if ($seenS3Sha) {
                        throw "Bootstrap log ($LogPath) contains repeated Stage-3 SHA-256 declaration (at most one declaration per stage and field is permitted): $st"
                    }
                    $seenS3Sha = $true
                    $declaredS3Sha = $dUp
                }
            }
            # R9-M5, R10-M4, R11-M3, R11-m1, R13-M3 & R14-B6: Complete-field byte-size + unit parsing across non-JSON text + decoded JSON strings (counted once per stage/field)!
            $sizeDecls = [regex]::Matches($st, '(?i)\bStage[\s_-]*(2|3)\s+size\s*[:=][ \t]*(.*?)(?=(?:[ \t]*[,;][ \t]*|[ \t]+)\bStage[\s_-]*(?:2|3)\s+(?:size|SHA-?256)\s*[:=]|$)')
            foreach ($zm in $sizeDecls) {
                $stageNum = $zm.Groups[1].Value
                $rawField = $zm.Groups[2].Value.Trim()
                if ($rawField -notmatch '^(?i)([1-9]\d*)(?:\s+(?:bytes?|B))?\.?$') {
                    throw "Bootstrap log ($LogPath) declared empty, negative, zero, or malformed Stage-$stageNum size (grouped/unsupported unit/invalid value '$rawField'): $st"
                }
                $dsVal = [long]$Matches[1]
                if ($stageNum -eq '2') {
                    if ($ExpectedStage2Size -gt 0 -and $dsVal -ne $ExpectedStage2Size) {
                        throw "Bootstrap log ($LogPath) declared Stage-2 size ($dsVal bytes) != actual Stage-2 binary ($ExpectedStage2Size bytes)."
                    }
                    if ($seenS2Size) {
                        throw "Bootstrap log ($LogPath) contains repeated Stage-2 size declaration (at most one declaration per stage and field is permitted): $st"
                    }
                    $seenS2Size = $true
                    $declaredS2Size = $dsVal
                } else {
                    if ($ExpectedStage3Size -gt 0 -and $dsVal -ne $ExpectedStage3Size) {
                        throw "Bootstrap log ($LogPath) declared Stage-3 size ($dsVal bytes) != actual Stage-3 binary ($ExpectedStage3Size bytes)."
                    }
                    if ($seenS3Size) {
                        throw "Bootstrap log ($LogPath) contains repeated Stage-3 size declaration (at most one declaration per stage and field is permitted): $st"
                    }
                    $seenS3Size = $true
                    $declaredS3Size = $dsVal
                }
            }
        }
    }

    foreach ($line in $lines) {
        $t = $line.Trim()
        if ([string]::IsNullOrEmpty($t)) { continue }
        if ($TrackName -ceq 'bootstrap_dry_run') {
            if ($t -match '^(?i)===+\s*BOOTSTRAP(?:\s+DRY[\s-]+RUN)?\s+SUMMARY\s*:\s*(\d+)\s*(?:/\s*(\d+)\s*)?PASSED,\s*(\d+)\s+FAILED\s*===+$') {
                $pCnt = [int]$Matches[1]; $fCnt = [int]$Matches[3]
                $totOk = ([string]::IsNullOrEmpty($Matches[2]) -or $pCnt -eq [int]$Matches[2])
                if ($fCnt -ne 0 -or $pCnt -le 0 -or -not $totOk) {
                    throw "Verification track '$TrackName' log ($LogPath) reported incomplete/failed bootstrap summary: $t"
                }
                $sumKey = if ([string]::IsNullOrEmpty($Matches[2])) { "$pCnt" } else { "$pCnt/$($Matches[2])" }
                if ($null -ne $recordedSummary -and -not (Test-ExactString $recordedSummary $sumKey)) {
                    throw "Verification track '$TrackName' log ($LogPath) contains conflicting bootstrap summaries ('$recordedSummary' vs '$sumKey')."
                }
                $recordedSummary = $sumKey
                $trackCounts.Add($pCnt)
                $hasPositive = $true
            } elseif ($t -match '^(?i)\[GATE\s+1\s+PASSED\]\s+Bit-for-bit\s+SHA-?256\s+self-hosting\s+fixed[\s-]+point\s+VERIFIED!?$' -or
                      $t -match '^(?i)(?:FIXED[\s-]+POINT\s+(?:OK|PASS(?:ED)?|VERIFIED|\bMATCH(?:ED)?)(?:\s*\(Stage-2\s*==\s*Stage-3\))?|Stage-2\s*==\s*Stage-3(?:\s+(?:OK|PASS(?:ED)?|VERIFIED|\bMATCH(?:ED)?))?)\.?$' -or
                      $t -match '^(?i)BOOTSTRAP\s+(?:DRY[\s-]+RUN\s+)?(?:PASS(?:ED)?|OK|VERIFIED)(?:\s*\((?:Stage-2\s*==\s*Stage-3|(\d+)\s*(?:/\s*(\d+)\s*)?PASSED,\s*(\d+)\s+FAILED)\))?\.?$') {
                if (-not [string]::IsNullOrEmpty($Matches[1])) {
                    $pCnt = [int]$Matches[1]; $fCnt = [int]$Matches[3]
                    $totOk = ([string]::IsNullOrEmpty($Matches[2]) -or $pCnt -eq [int]$Matches[2])
                    if ($fCnt -ne 0 -or $pCnt -le 0 -or -not $totOk) {
                        throw "Verification track '$TrackName' log ($LogPath) reported incomplete/failed bootstrap counts: $t"
                    }
                    $trackCounts.Add($pCnt)
                }
                $hasPositive = $true
            }
        } elseif ($TrackName -ceq 'adversarial_tests') {
            if ($t -match '^(?i)===+\s*ADVERSARIAL(?:\s+(?:SUITE|TESTS?))?\s+SUMMARY\s*:\s*(\d+)\s*(?:/\s*(\d+)\s*)?PASSED,\s*(\d+)\s+FAILED\s*===+$') {
                $pCnt = [int]$Matches[1]; $fCnt = [int]$Matches[3]
                $totOk = ([string]::IsNullOrEmpty($Matches[2]) -or $pCnt -eq [int]$Matches[2])
                if ($fCnt -ne 0 -or $pCnt -le 0 -or -not $totOk) {
                    throw "Verification track '$TrackName' log ($LogPath) reported incomplete/failed adversarial summary: $t"
                }
                $sumKey = if ([string]::IsNullOrEmpty($Matches[2])) { "$pCnt" } else { "$pCnt/$($Matches[2])" }
                if ($null -ne $recordedSummary -and -not (Test-ExactString $recordedSummary $sumKey)) {
                    throw "Verification track '$TrackName' log ($LogPath) contains conflicting adversarial summaries ('$recordedSummary' vs '$sumKey')."
                }
                $recordedSummary = $sumKey
                $trackCounts.Add($pCnt)
                $hasPositive = $true
            } elseif ($t -match '^(?i)ADVERSARIAL\s+(?:(?:SUITE|TESTS?|CHECK)\s+)?(?:PASS(?:ED)?|OK)(?:\s*\((\d+)\s*(?:/\s*(\d+)\s*)?PASSED,\s*(\d+)\s+FAILED\))?\.?$') {
                if (-not [string]::IsNullOrEmpty($Matches[1])) {
                    $pCnt = [int]$Matches[1]; $fCnt = [int]$Matches[3]
                    $totOk = ([string]::IsNullOrEmpty($Matches[2]) -or $pCnt -eq [int]$Matches[2])
                    if ($fCnt -ne 0 -or $pCnt -le 0 -or -not $totOk) {
                        throw "Verification track '$TrackName' log ($LogPath) reported incomplete/failed adversarial counts: $t"
                    }
                    $trackCounts.Add($pCnt)
                }
                $hasPositive = $true
            }
        } elseif ($TrackName -ceq 'differential_opt_check') {
            if ($t -match '^(?i)===+\s*DIFFERENTIAL(?:\s+(?:OPT(?:IMIZATION)?|PARITY|CHECK|SUITE))?\s+SUMMARY\s*:\s*(\d+)\s*(?:/\s*(\d+)\s*)?PASSED,\s*(\d+)\s+FAILED\s*===+$') {
                $pCnt = [int]$Matches[1]; $fCnt = [int]$Matches[3]
                $totOk = ([string]::IsNullOrEmpty($Matches[2]) -or $pCnt -eq [int]$Matches[2])
                if ($fCnt -ne 0 -or $pCnt -le 0 -or -not $totOk) {
                    throw "Verification track '$TrackName' log ($LogPath) reported incomplete/failed differential summary: $t"
                }
                $sumKey = if ([string]::IsNullOrEmpty($Matches[2])) { "$pCnt" } else { "$pCnt/$($Matches[2])" }
                if ($null -ne $recordedSummary -and -not (Test-ExactString $recordedSummary $sumKey)) {
                    throw "Verification track '$TrackName' log ($LogPath) contains conflicting differential summaries ('$recordedSummary' vs '$sumKey')."
                }
                $recordedSummary = $sumKey
                $trackCounts.Add($pCnt)
                $hasPositive = $true
            } elseif ($t -match '^(?i)DIFFERENTIAL\s+(?:(?:OPT(?:IMIZATION)?|PARITY|CHECK|SUITE|TESTS?)\s+)?(?:PASS(?:ED)?|OK)(?:\s*\((?:0\s+mismatches|(\d+)\s*(?:/\s*(\d+)\s*)?PASSED,\s*(\d+)\s+FAILED)\))?\.?$') {
                if (-not [string]::IsNullOrEmpty($Matches[1])) {
                    $pCnt = [int]$Matches[1]; $fCnt = [int]$Matches[3]
                    $totOk = ([string]::IsNullOrEmpty($Matches[2]) -or $pCnt -eq [int]$Matches[2])
                    if ($fCnt -ne 0 -or $pCnt -le 0 -or -not $totOk) {
                        throw "Verification track '$TrackName' log ($LogPath) reported incomplete/failed differential counts: $t"
                    }
                    $trackCounts.Add($pCnt)
                }
                $hasPositive = $true
            }
        } else {
            # holdout:<name> — R9-B2, R9-M4, R10-B2, R10-M3, R11-M1 & R11-M2: Balanced-bracket / mandatory-separator grammar + Ordinal workload identity + per-workload count reconciliation!
            if ($t -match "^(?i)HOLDOUT\s+$($script:HoldoutNameGroupRx)$($script:HoldoutSepRx)$($script:NegVerdictTokenRx)(?:\b|[:\-(\s.,;]|$)") {
                throw "Verification track '$TrackName' log ($LogPath) reported explicit named holdout failure despite exit 0: $t"
            } elseif ($t -match '^(?i)===+\s*HOLDOUT(?:\s+(?:SUITE|WORKLOADS?|TESTS?))?\s+SUMMARY\s*:\s*(\d+)\s*(?:/\s*(\d+)\s*)?PASSED,\s*(\d+)\s+FAILED\s*===+$') {
                $pCnt = [int]$Matches[1]; $fCnt = [int]$Matches[3]
                $totOk = ([string]::IsNullOrEmpty($Matches[2]) -or $pCnt -eq [int]$Matches[2])
                if ($fCnt -ne 0 -or $pCnt -le 0 -or -not $totOk) {
                    throw "Verification track '$TrackName' log ($LogPath) reported incomplete/failed holdout summary: $t"
                }
                $sumKey = if ([string]::IsNullOrEmpty($Matches[2])) { "$pCnt" } else { "$pCnt/$($Matches[2])" }
                if ($null -ne $recordedSummary -and -not (Test-ExactString $recordedSummary $sumKey)) {
                    throw "Verification track '$TrackName' log ($LogPath) contains conflicting holdout summaries ('$recordedSummary' vs '$sumKey')."
                }
                $recordedSummary = $sumKey
                $trackCounts.Add($pCnt)
                $hasGenericHoldoutPass = $true
            } elseif ($t -match "^(?i)HOLDOUT\s+(?:(?:SUITE|WORKLOAD|CHECK|TESTS?)$($script:HoldoutSepRx))?(?:PASS(?:ED)?|OK)(?:\s*\((?:0\s+mismatches|(\d+)\s*(?:/\s*(\d+)\s*)?PASSED,\s*(\d+)\s+FAILED)\))?\.?$") {
                if (-not [string]::IsNullOrEmpty($Matches[1])) {
                    $pCnt = [int]$Matches[1]; $fCnt = [int]$Matches[3]
                    $totOk = ([string]::IsNullOrEmpty($Matches[2]) -or $pCnt -eq [int]$Matches[2])
                    if ($fCnt -ne 0 -or $pCnt -le 0 -or -not $totOk) {
                        throw "Verification track '$TrackName' log ($LogPath) reported incomplete/failed holdout counts: $t"
                    }
                    $trackCounts.Add($pCnt)
                }
                $hasGenericHoldoutPass = $true
            } elseif ($t -match "^(?i)HOLDOUT\s+$($script:HoldoutNameGroupRx)$($script:HoldoutSepRx)(?:PASS(?:ED)?|OK)(?:\s*\((?:0\s+mismatches|(\d+)\s*(?:/\s*(\d+)\s*)?PASSED,\s*(\d+)\s+FAILED)\))?\.?$") {
                $named = if (-not [string]::IsNullOrEmpty($Matches[1])) { $Matches[1] } else { $Matches[2] }
                if (-not [string]::IsNullOrEmpty($Matches[3])) {
                    $pCnt = [int]$Matches[3]; $fCnt = [int]$Matches[5]
                    $totOk = ([string]::IsNullOrEmpty($Matches[4]) -or $pCnt -eq [int]$Matches[4])
                    if ($fCnt -ne 0 -or $pCnt -le 0 -or -not $totOk) {
                        throw "Verification track '$TrackName' log ($LogPath) reported incomplete/failed holdout counts: $t"
                    }
                    if (-not $namedHoldoutCounts.ContainsKey($named)) {
                        $namedHoldoutCounts[$named] = New-Object System.Collections.Generic.List[int]
                    }
                    $namedHoldoutCounts[$named].Add($pCnt)
                }
                if ($namedHoldoutsPassed.Add($named)) {
                    $namedHoldoutFirstSeenOrder.Add($named)
                }
            }
        }
    }

    if ($TrackName -ceq 'bootstrap_dry_run') {
        if (-not [string]::IsNullOrEmpty($declaredS2Sha) -and -not [string]::IsNullOrEmpty($declaredS3Sha) -and $declaredS2Sha -ne $declaredS3Sha) {
            throw "Bootstrap log ($LogPath) declared contradictory Stage-2 ($declaredS2Sha) != Stage-3 ($declaredS3Sha) SHA-256."
        }
        if ($declaredS2Size -gt 0 -and $declaredS3Size -gt 0 -and $declaredS2Size -ne $declaredS3Size) {
            throw "Bootstrap log ($LogPath) declared contradictory Stage-2 ($declaredS2Size B) != Stage-3 ($declaredS3Size B) sizes."
        }
    }

    # R11-M1: Order-independent reconciliation of ALL printed track-level counts!
    $unifiedTrackCount = 0
    foreach ($tc in $trackCounts) {
        if ($unifiedTrackCount -eq 0) {
            $unifiedTrackCount = $tc
        } elseif ($tc -ne $unifiedTrackCount) {
            throw "Verification track '$TrackName' log ($LogPath) reported conflicting printed summary/pass counts ($unifiedTrackCount vs $tc)."
        }
    }
    # R11-M1, R12-SharedHoldout & R14-B2: Per-workload count consistency in exact first-seen order!
    $namedHoldoutCanonical = New-Object 'System.Collections.Generic.Dictionary[string,int]' ([System.StringComparer]::Ordinal)
    foreach ($kv in $namedHoldoutCounts.GetEnumerator()) {
        $wCount = 0
        foreach ($wc in $kv.Value) {
            if ($wCount -eq 0) { $wCount = $wc }
            elseif ($wc -ne $wCount) {
                throw "Verification track '$TrackName' log ($LogPath) reported conflicting printed counts for holdout '$($kv.Key)' ($wCount vs $wc)."
            }
        }
        $namedHoldoutCanonical[$kv.Key] = $wCount
    }

    $isMultiWorkloadSharedLog = ($isHoldout -and ($RequireExplicitNamedPass -or $namedHoldoutsPassed.Count -gt 1))
    if (-not $isMultiWorkloadSharedLog) {
        # Single track / single holdout log: reconcile ALL printed counts (track + single named holdout) AND reject conflicting/foreign decoded holdout counts (R15-B2)!
        if ($isHoldout) {
            foreach ($hkv in $namedHoldoutCanonical.GetEnumerator()) {
                if ($hkv.Key -cne $holdoutName) {
                    throw "Verification track '$TrackName' log ($LogPath) reported conflicting/foreign decoded holdout count for '$($hkv.Key)' ($($hkv.Value)) in single-holdout log for '$holdoutName'."
                }
                $hc = $hkv.Value
                if ($unifiedTrackCount -gt 0 -and $hc -ne $unifiedTrackCount) {
                    throw "Verification track '$TrackName' log ($LogPath) reported conflicting holdout count ($hc) vs track summary count ($unifiedTrackCount)."
                }
                $unifiedTrackCount = $hc
            }
        }
        Assert-ObservedJsonCountsAgreeWithSummary -JsonRes $jsonRes -SummaryTotal $unifiedTrackCount -TrackName $TrackName -LogPath $LogPath
    } else {
        # R12-SharedHoldout, R14-B2, R15-B2 & R16-B6: Exact stream-ordered reconciliation across printed suite summaries, intact + decoded named workloads (credit stays strictly intact-only!), uncounted named-holdout minimum (>= 1 each), AND structured JSON telemetry (both with AND without printed summaries)!
        $allNamedFirstSeenOrder = New-Object System.Collections.Generic.List[string]
        $allNamedSeenSet = New-Object 'System.Collections.Generic.HashSet[string]' ([System.StringComparer]::Ordinal)
        foreach ($evItem in ($allNamedHoldoutEvents | Sort-Object CharOffset, SubOrder, LineIdx)) {
            if ($allNamedSeenSet.Add($evItem.Name)) {
                $allNamedFirstSeenOrder.Add($evItem.Name)
            }
        }
        foreach ($nName in $namedHoldoutFirstSeenOrder) {
            if ($allNamedSeenSet.Add($nName)) {
                $allNamedFirstSeenOrder.Add($nName)
            }
        }
        $sumAllNamed = [long]0
        $countedAllNamed = [long]0
        foreach ($aName in $allNamedFirstSeenOrder) {
            if ($namedHoldoutCanonical.ContainsKey($aName)) {
                $sumAllNamed += [long]$namedHoldoutCanonical[$aName]
                $countedAllNamed++
            }
        }
        $uncountedNamed = [long]($allNamedFirstSeenOrder.Count - $countedAllNamed)
        $minSuiteFromNamed = $sumAllNamed + $uncountedNamed

        # Step A: Reconcile explicit printed suite summary vs named holdout counts / minimum!
        if ($unifiedTrackCount -gt 0 -and $minSuiteFromNamed -gt 0) {
            if ([long]$unifiedTrackCount -lt $minSuiteFromNamed) {
                throw "Verification track '$TrackName' shared log ($LogPath) reported suite summary ($unifiedTrackCount) smaller than sum of named holdout counts / minimum executions implied by named holdouts ($minSuiteFromNamed; counted sum=$sumAllNamed, uncounted=$uncountedNamed)."
            }
            if ($uncountedNamed -eq 0 -and [long]$unifiedTrackCount -ne $sumAllNamed) {
                throw "Verification track '$TrackName' shared log ($LogPath) reported suite summary ($unifiedTrackCount) disagreeing with total named holdout counts ($sumAllNamed)."
            }
        }

        # Step B: Determine exact suite total when uniquely fixed (either explicit printed summary or all named holdouts counted); otherwise bounded below by $minSuiteFromNamed!
        $exactSuiteTotal = if ($unifiedTrackCount -gt 0) {
            [long]$unifiedTrackCount
        } elseif ($uncountedNamed -eq 0 -and $sumAllNamed -gt 0) {
            $sumAllNamed
        } else {
            [long]0
        }

        # Step C: Unconditional exact stream-order pairwise agreement across structured total / executed / passed!
        $totKey = (@($jsonRes.ObservedTotalCounts) -join ',')
        $execKey = (@($jsonRes.ObservedExecutedCounts) -join ',')
        $passKey = (@($jsonRes.ObservedPassedCounts) -join ',')
        if (-not [string]::IsNullOrEmpty($totKey) -and -not [string]::IsNullOrEmpty($execKey) -and $totKey -ne $execKey) {
            throw "Verification track '$TrackName' shared log ($LogPath) reported contradictory structured total (in-order [$totKey]) vs executed ([$execKey]) counts."
        }
        if (-not [string]::IsNullOrEmpty($totKey) -and -not [string]::IsNullOrEmpty($passKey) -and $totKey -ne $passKey) {
            throw "Verification track '$TrackName' shared log ($LogPath) reported contradictory structured total (in-order [$totKey]) vs passed ([$passKey]) counts."
        }
        if (-not [string]::IsNullOrEmpty($execKey) -and -not [string]::IsNullOrEmpty($passKey) -and $execKey -ne $passKey) {
            throw "Verification track '$TrackName' shared log ($LogPath) reported contradictory structured executed (in-order [$execKey]) vs passed ([$passKey]) counts."
        }

        # Step D: Validate EVERY non-empty structured count list against exact suite total, named minimum, OR exact stream-ordered per-workload sequence covering ALL intact + decoded named workloads!
        foreach ($pair in @(
            @{ Kind = 'total'; List = $jsonRes.ObservedTotalCounts },
            @{ Kind = 'executed'; List = $jsonRes.ObservedExecutedCounts },
            @{ Kind = 'passed'; List = $jsonRes.ObservedPassedCounts }
        )) {
            $cntList = $pair.List
            if ($cntList.Count -eq 0) { continue }
            if ($cntList.Count -eq 1) {
                $c0 = [long]$cntList[0]
                if ($exactSuiteTotal -gt 0) {
                    if ($c0 -ne $exactSuiteTotal) {
                        throw "Verification track '$TrackName' shared log ($LogPath) reported single structured $($pair.Kind) count ($c0) disagreeing with suite total ($exactSuiteTotal)."
                    }
                } elseif ($minSuiteFromNamed -gt 0 -and $c0 -lt $minSuiteFromNamed) {
                    throw "Verification track '$TrackName' shared log ($LogPath) reported single structured $($pair.Kind) count ($c0) smaller than minimum executions implied by named holdouts ($minSuiteFromNamed; counted sum=$sumAllNamed, uncounted=$uncountedNamed)."
                }
            } else {
                $v0 = [long]$cntList[0]
                $allIdentical = $true
                foreach ($cv in $cntList) {
                    if ([long]$cv -ne $v0) { $allIdentical = $false; break }
                }
                $validRepeatedSuite = $false
                if ($allIdentical) {
                    if ($exactSuiteTotal -gt 0) {
                        $validRepeatedSuite = ($v0 -eq $exactSuiteTotal)
                    } elseif ($minSuiteFromNamed -gt 0) {
                        $validRepeatedSuite = ($v0 -ge $minSuiteFromNamed)
                    } else {
                        $validRepeatedSuite = $true
                    }
                }
                $matchesPerWorkload = $false
                if ($allNamedFirstSeenOrder.Count -gt 0 -and $cntList.Count -eq $allNamedFirstSeenOrder.Count) {
                    $seqOk = $true
                    $seqSum = [long]0
                    for ($wi = 0; $wi -lt $allNamedFirstSeenOrder.Count; $wi++) {
                        $wName = $allNamedFirstSeenOrder[$wi]
                        $wVal = [long]$cntList[$wi]
                        $seqSum += $wVal
                        if ($namedHoldoutCanonical.ContainsKey($wName)) {
                            if ($wVal -ne [long]$namedHoldoutCanonical[$wName]) { $seqOk = $false; break }
                        } elseif ($wVal -lt 1) {
                            $seqOk = $false; break
                        }
                    }
                    if ($seqOk -and (($exactSuiteTotal -eq 0 -and $seqSum -ge $minSuiteFromNamed) -or ($exactSuiteTotal -gt 0 -and $seqSum -eq $exactSuiteTotal))) {
                        $matchesPerWorkload = $true
                    }
                }
                if (-not $validRepeatedSuite -and -not $matchesPerWorkload) {
                    $listKey = (@($cntList) -join ',')
                    throw "Verification track '$TrackName' shared log ($LogPath) reported structured $($pair.Kind) sequence ([$listKey]) inconsistent with suite total ($exactSuiteTotal), minimum implied executions ($minSuiteFromNamed), and ordered named workloads."
                }
            }
        }
    }

    if ($isHoldout) {
        if ($RequireExplicitNamedPass) {
            if (-not $namedHoldoutsPassed.Contains($holdoutName)) {
                throw "Shared holdout log ($LogPath) does not contain an explicit named pass verdict ('HOLDOUT $holdoutName PASS') for requested holdout '$holdoutName' (cannot reuse one undifferentiated generic holdout pass across multiple workloads)."
            }
            $hasPositive = $true
        } elseif ($namedHoldoutsPassed.Count -gt 0) {
            if (-not $namedHoldoutsPassed.Contains($holdoutName)) {
                $seenList = (@($namedHoldoutsPassed) -join ', ')
                throw "Verification track '$TrackName' log ($LogPath) reported holdout '$seenList' instead of requested '$holdoutName'."
            }
            $hasPositive = $true
        } elseif ($hasGenericHoldoutPass) {
            $hasPositive = $true
        }
    }
    if (-not $hasPositive) {
        throw "Verification track '$TrackName' log ($LogPath) missing required positive terminal pass verdict for track '$TrackName'."
    }
}

# R6-M5 (R17), R6-B8 (R13), R7-M4, R7-M6, R8-B5, R8-M4 & R8-M5: Disjoint closed-keyset schema, exact-case enum dispatch, strict scalar typing & exact IN_PROGRESS timestamp binding for ALL promotion receipts!
function Assert-PromotionReceiptDisjointStrict {
    param(
        $Promo,
        [string]$PromoRawJson,
        $Cycle,
        $GbHistRecord,
        $Attempt = $null
    )
    if ($null -eq $Promo) {
        throw "Promotion receipt is missing."
    }
    if (-not (Test-HasProp $Promo 'status') -or -not (Test-NonEmptyString $Promo.status)) {
        throw "Malformed promotion-result.json: missing string status."
    }
    $st = $Promo.status
    if (-not (Test-StringIn $st @('IN_PROGRESS', 'FAILED_RESTORED', 'FAILED_RESTORE_CORRUPT', 'PROMOTED'))) {
        throw "Malformed promotion-result.json: invalid/non-canonical status '$st'."
    }
    $allowedKeys = switch -CaseSensitive ($st) {
        'IN_PROGRESS' {
            @('schema_version', 'status', 'timestamp_utc', 'cycle_id', 'attempt_id', 'gate_b_round', 'gate_b_record_sha256', 'candidate_sha', 'attempted_sha256', 'prior_sha256')
        }
        'FAILED_RESTORED' {
            @('schema_version', 'status', 'timestamp_utc', 'cycle_id', 'attempt_id', 'gate_b_round', 'gate_b_record_sha256', 'candidate_sha', 'attempted_sha256', 'prior_sha256', 'restored_sha256', 'restored_verified', 'failure_reason', 'post_audit_exit')
        }
        'FAILED_RESTORE_CORRUPT' {
            @('schema_version', 'status', 'timestamp_utc', 'cycle_id', 'attempt_id', 'gate_b_round', 'gate_b_record_sha256', 'candidate_sha', 'attempted_sha256', 'prior_sha256', 'restored_sha256', 'restored_verified', 'failure_reason', 'post_audit_exit')
        }
        'PROMOTED' {
            @('schema_version', 'status', 'timestamp_utc', 'cycle_id', 'attempt_id', 'gate_b_round', 'gate_b_record_sha256', 'candidate_sha', 'promoted_sha256', 'prior_sha256', 'backup_file', 'post_audit_script', 'post_audit_script_sha256', 'post_audit_exit', 'post_audit_summary', 'post_audit_log', 'post_audit_log_sha256', 'astra_thread_id', 'astra_raw_sha256')
        }
        default {
            throw "Malformed promotion-result.json: unknown status '$st'."
        }
    }
    Assert-ExactClosedKeyset -Obj $Promo -AllowedKeys $allowedKeys -Label "promotion-result.json($st)"
    if (-not (Test-ExactString $Promo.schema_version '2.0.0')) {
        throw "Malformed promotion receipt: schema_version must be '2.0.0'."
    }
    if (-not (Test-ExactString $Promo.cycle_id $Cycle.id)) {
        throw "Failed promotion receipt cycle_id '$($Promo.cycle_id)' != cycle '$($Cycle.id)'."
    }
    if (-not (Test-NonEmptyString $Promo.timestamp_utc)) {
        throw "Malformed promotion receipt: timestamp_utc must be a strict non-empty string."
    }
    $attId = [AetherFlywheelGuardV17]::AssertExactIntAtPath($PromoRawJson, @('attempt_id'))
    $gbRnd = [AetherFlywheelGuardV17]::AssertExactIntAtPath($PromoRawJson, @('gate_b_round'))
    if ($attId -lt 1 -or $gbRnd -lt 1) {
        throw "Malformed promotion receipt: attempt_id ($attId) and gate_b_round ($gbRnd) must be >= 1."
    }
    if (-not (Test-HexString $Promo.gate_b_record_sha256 64)) {
        throw "Malformed promotion receipt: invalid gate_b_record_sha256 '$($Promo.gate_b_record_sha256)'."
    }
    if (-not (Test-HexString $Promo.candidate_sha 40)) {
        throw "Malformed promotion receipt: invalid candidate_sha '$($Promo.candidate_sha)'."
    }
    if (-not (Test-HexString $Promo.prior_sha256 64)) {
        throw "Malformed promotion receipt: invalid prior_sha256 '$($Promo.prior_sha256)'."
    }
    if ($Promo.prior_sha256.ToUpperInvariant() -ne $Cycle.prior_binary_sha256.ToUpperInvariant()) {
        throw "Malformed promotion receipt: prior_sha256 '$($Promo.prior_sha256)' != frozen cycle prior_binary_sha256 '$($Cycle.prior_binary_sha256)'."
    }
    if ($null -eq $GbHistRecord) {
        throw "Cannot validate promotion receipt without bound Gate B R$gbRnd review record."
    }
    if ($gbRnd -ne $GbHistRecord.Round) {
        throw "Promotion receipt gate_b_round ($gbRnd) != bound Gate B round ($($GbHistRecord.Round))."
    }
    if (-not (Test-ExactString $GbHistRecord.Record.decision.verdict 'APPROVE')) {
        throw "Promotion receipt binds to non-approved Gate B R$gbRnd ($($GbHistRecord.Record.decision.verdict))."
    }
    if ($Promo.gate_b_record_sha256.ToUpperInvariant() -ne $GbHistRecord.RecordSha256) {
        throw "Promotion receipt gate_b_record_sha256 mismatch vs Gate B R$gbRnd."
    }
    $gbDec = $GbHistRecord.Record.decision
    if ($Promo.candidate_sha.ToLowerInvariant() -ne $gbDec.candidate_sha.ToLowerInvariant()) {
        throw "Failed promotion receipt candidate_sha '$($Promo.candidate_sha)' != Gate B candidate_sha '$($gbDec.candidate_sha)'."
    }
    if (Test-ExactString $st 'PROMOTED') {
        if (-not (Test-HexString $Promo.promoted_sha256 64) -or $Promo.promoted_sha256.ToUpperInvariant() -ne $gbDec.stage3_sha256.ToUpperInvariant()) {
            throw "Promotion receipt promoted_sha256 != Gate B stage3_sha256."
        }
        foreach ($psf in @('backup_file', 'post_audit_script', 'post_audit_summary', 'post_audit_log', 'astra_thread_id')) {
            if (-not (Test-NonEmptyString $Promo.$psf)) {
                throw "Malformed PROMOTED receipt: '$psf' must be a strict non-empty string."
            }
        }
        foreach ($phf in @('post_audit_script_sha256', 'post_audit_log_sha256', 'astra_raw_sha256')) {
            if (-not (Test-HexString $Promo.$phf 64)) {
                throw "Malformed PROMOTED receipt: '$phf' must be a strict 64-hex string."
            }
        }
        $promExit = [AetherFlywheelGuardV17]::AssertExactIntAtPath($PromoRawJson, @('post_audit_exit'))
        if ($promExit -ne 0) {
            throw "Malformed PROMOTED receipt: post_audit_exit must be 0 (got $promExit)."
        }
    } else {
        if (-not (Test-HexString $Promo.attempted_sha256 64) -or $Promo.attempted_sha256.ToUpperInvariant() -ne $gbDec.stage3_sha256.ToUpperInvariant()) {
            throw "Failed promotion receipt attempted_sha256 '$($Promo.attempted_sha256)' != Gate B stage3_sha256 '$($gbDec.stage3_sha256)'."
        }
    }
    $promoTs = Parse-UtcTimestamp $Promo.timestamp_utc
    if ($promoTs -lt $GbHistRecord.RecordedAtUtc) {
        throw "Chronology violation: promotion receipt timestamp_utc ($($promoTs.ToString('o'))) predates bound Gate B R$gbRnd review ($($GbHistRecord.RecordedAtUtc.ToString('o')))."
    }
    if (Test-ExactString $st 'FAILED_RESTORED') {
        if (-not ($Promo.restored_verified -is [bool]) -or (-not $Promo.restored_verified)) {
            throw "Cannot recover failed promotion: receipt restored_verified is not true."
        }
        if (-not (Test-HexString $Promo.restored_sha256 64) -or $Promo.restored_sha256.ToUpperInvariant() -ne $Promo.prior_sha256.ToUpperInvariant()) {
            throw "Cannot recover failed promotion: restored_sha256 ('$($Promo.restored_sha256)') != prior_sha256 ('$($Promo.prior_sha256)')."
        }
        if (-not (Test-NonEmptyString $Promo.failure_reason)) {
            throw "Malformed FAILED_RESTORED receipt: failure_reason must be a non-empty string."
        }
        $null = [AetherFlywheelGuardV17]::AssertExactIntAtPath($PromoRawJson, @('post_audit_exit'))
    } elseif (Test-ExactString $st 'FAILED_RESTORE_CORRUPT') {
        if (-not ($Promo.restored_verified -is [bool]) -or $Promo.restored_verified) {
            throw "Malformed FAILED_RESTORE_CORRUPT receipt: restored_verified must be false."
        }
        if (-not (Test-NonEmptyString $Promo.restored_sha256) -or -not (Test-NonEmptyString $Promo.failure_reason)) {
            throw "Malformed FAILED_RESTORE_CORRUPT receipt: invalid restored_sha256 or failure_reason."
        }
        $null = [AetherFlywheelGuardV17]::AssertExactIntAtPath($PromoRawJson, @('post_audit_exit'))
    }
    # R7-M6 & R8-M5: Cross-check ALL duplicated identity, hash, IN_PROGRESS timestamp equality & final failure facts when BOTH promotion-result.json and promotion-attempts.json are present!
    if ($null -ne $Attempt) {
        if ($attId -ne [long]$Attempt.attempt_id -or $gbRnd -ne [long]$Attempt.gate_b_round) {
            throw "Promotion receipt (attempt_id=$attId, gate_b_round=$gbRnd) disagrees with durable attempt ledger (attempt_id=$($Attempt.attempt_id), gate_b_round=$($Attempt.gate_b_round))."
        }
        if ($Promo.gate_b_record_sha256.ToUpperInvariant() -ne $Attempt.gate_b_record_sha256.ToUpperInvariant() -or
            $Promo.candidate_sha.ToLowerInvariant() -ne $Attempt.candidate_sha.ToLowerInvariant() -or
            $Promo.prior_sha256.ToUpperInvariant() -ne $Attempt.prior_sha256.ToUpperInvariant()) {
            throw "Promotion receipt identity/hash fields disagree with durable attempt ledger."
        }
        $recTargetSha = if (Test-ExactString $st 'PROMOTED') { $Promo.promoted_sha256.ToUpperInvariant() } else { $Promo.attempted_sha256.ToUpperInvariant() }
        if ($recTargetSha -ne $Attempt.attempted_sha256.ToUpperInvariant()) {
            throw "Promotion receipt target SHA-256 disagrees with durable attempt attempted_sha256."
        }
        $attStartTs = Parse-UtcTimestamp $Attempt.started_at_utc
        if ($promoTs -lt $attStartTs) {
            throw "Chronology violation: promotion receipt timestamp_utc ($($promoTs.ToString('o'))) predates attempt started_at_utc ($($attStartTs.ToString('o')))."
        }
        # R8-M5: An IN_PROGRESS receipt MUST carry exact attempt started_at_utc even when the durable attempt has already finalized!
        if ((Test-ExactString $st 'IN_PROGRESS') -and $promoTs -ne $attStartTs) {
            throw "Chronology/consistency violation: IN_PROGRESS promotion receipt timestamp_utc ($($promoTs.ToString('o'))) != durable attempt started_at_utc ($($attStartTs.ToString('o')))."
        }
        $promoIsFinal = Test-StringIn $st @('PROMOTED', 'FAILED_RESTORED', 'FAILED_RESTORE_CORRUPT')
        $attIsFinal = Test-StringIn $Attempt.outcome @('PROMOTED', 'FAILED_RESTORED', 'FAILED_RESTORED_RECEIPT_UNPERSISTED', 'FAILED_RESTORE_CORRUPT')
        if ($promoIsFinal -and $attIsFinal) {
            $attFinTs = Parse-UtcTimestamp $Attempt.finished_at_utc
            if ($promoTs -ne $attFinTs) {
                throw "Promotion receipt timestamp_utc ($($promoTs.ToString('o'))) disagrees with durable attempt finished_at_utc ($($attFinTs.ToString('o')))."
            }
            if (Test-StringIn $st @('FAILED_RESTORED', 'FAILED_RESTORE_CORRUPT')) {
                if ([long]$Promo.post_audit_exit -ne [long]$Attempt.post_audit_exit) {
                    throw "Contradictory failure details: receipt post_audit_exit ($($Promo.post_audit_exit)) != durable attempt post_audit_exit ($($Attempt.post_audit_exit))."
                }
                if ([bool]$Promo.restored_verified -ne [bool]$Attempt.restored_verified) {
                    throw "Contradictory failure details: receipt restored_verified ($($Promo.restored_verified)) != durable attempt restored_verified ($($Attempt.restored_verified))."
                }
                if (-not (Test-ExactString $Promo.restored_sha256.ToUpperInvariant() $Attempt.restored_sha256.ToUpperInvariant())) {
                    throw "Contradictory failure details: receipt restored_sha256 ('$($Promo.restored_sha256)') != durable attempt restored_sha256 ('$($Attempt.restored_sha256)')."
                }
                if (-not (Test-ExactString $Promo.failure_reason $Attempt.failure_reason)) {
                    throw "Contradictory failure details: receipt failure_reason disagrees with durable attempt failure_reason."
                }
            }
        }
    }
    return $promoTs
}

# R5-M2 (Q05), R5-M3 (Q06, Q16), R6-B7 (R04), R6-M5 (R17), R7-M1, R7-M2, R8-B5 & R8-M1: Single canonical strict validator for recoverable failed/interrupted/partial-rollback promotion state!
function Assert-FailedPromotionReceiptStrict {
    param(
        $Promo,
        [string]$PromoRawJson,
        $Attempt,
        $Cycle,
        $LatestGbHist,
        [string]$CheckoutRoot,
        [string]$ResolvedCycleDir,
        [switch]$RequireFinalFailedRestored,
        [switch]$IsPreSwapInterrupted
    )
    if ($null -eq $Attempt) {
        throw "Cannot recover failed promotion: durable promotion-attempts.json entry is missing."
    }
    if ($null -eq $LatestGbHist) {
        throw "Cannot validate failed promotion state without persisted Gate B review record."
    }
    $promoDir = Join-Path $ResolvedCycleDir 'promotion'
    $promoPath = Join-Path $promoDir 'promotion-result.json'
    Assert-PhysicalPathInsideRoot -BaseRoot $CheckoutRoot -TargetPath $ResolvedCycleDir -Label 'cycle directory'
    Assert-PhysicalPathInsideRoot -BaseRoot $CheckoutRoot -TargetPath $promoDir -Label 'promotion directory'
    Assert-PhysicalPathInsideRoot -BaseRoot $CheckoutRoot -TargetPath $promoPath -Label 'promotion/promotion-result.json'
    if (Test-Path -LiteralPath $promoPath -PathType Container) {
        throw "Cannot recover failed promotion: '$promoPath' is still a conflicting directory."
    }

    if ($IsPreSwapInterrupted) {
        if ($RequireFinalFailedRestored) {
            throw "Cannot recover pre-swap interrupted state when phase requires finalized FAILED_RESTORED receipt."
        }
        if (-not (Test-ExactString $Attempt.outcome 'IN_PROGRESS')) {
            throw "Invalid pre-swap interrupted recovery: attempt outcome '$($Attempt.outcome)' must be IN_PROGRESS."
        }
    } elseif ($null -ne $Promo) {
        $allowedStatuses = if ($RequireFinalFailedRestored) { @('FAILED_RESTORED') } else { @('FAILED_RESTORED', 'IN_PROGRESS') }
        if (-not (Test-StringIn $Promo.status $allowedStatuses)) {
            throw "Failed promotion receipt status '$($Promo.status)' is not recoverable (requires $($allowedStatuses -join ' or '))."
        }
        $null = Assert-PromotionReceiptDisjointStrict -Promo $Promo -PromoRawJson $PromoRawJson -Cycle $Cycle -GbHistRecord $LatestGbHist -Attempt $Attempt
        if (Test-ExactString $Attempt.outcome 'FAILED_RESTORED_RECEIPT_UNPERSISTED') {
            if (-not ($Attempt.restored_verified -is [bool]) -or (-not $Attempt.restored_verified) -or $Attempt.restored_sha256.ToUpperInvariant() -ne $Attempt.prior_sha256.ToUpperInvariant()) {
                throw "Cannot recover partial rollback: durable attempt does not confirm verified prior restoration."
            }
        }
    } else {
        # R6-B7 (R04): Allow reconciliation without promotion-result.json ONLY when durable attempt explicitly recorded verified restoration + unpersisted receipt!
        if ($RequireFinalFailedRestored) {
            throw "Failed promotion receipt is missing (cannot recover promotion-failed-restored phase without verified restoration receipt)."
        }
        if (-not (Test-ExactString $Attempt.outcome 'FAILED_RESTORED_RECEIPT_UNPERSISTED')) {
            throw "Cannot recover missing promotion-result.json: durable attempt outcome '$($Attempt.outcome)' does not prove verified restoration."
        }
        if (-not ($Attempt.restored_verified -is [bool]) -or (-not $Attempt.restored_verified) -or $Attempt.restored_sha256.ToUpperInvariant() -ne $Attempt.prior_sha256.ToUpperInvariant()) {
            throw "Cannot recover failed promotion: durable attempt does not confirm verified prior restoration."
        }
    }

    # R9-B5: Always re-derive rollback anchor from committed base_sha:bin/aether.exe!
    $expectedPriorSha = Assert-PriorBinaryPreserved -CheckoutRoot $CheckoutRoot -CommitSha $Cycle.base_sha -ExpectedPriorSha $Cycle.prior_binary_sha256
    if ($Attempt.prior_sha256.ToUpperInvariant() -ne $expectedPriorSha) {
        throw "Cannot recover failed promotion: attempt prior_sha256 ($($Attempt.prior_sha256)) != authoritative base_sha prior_binary_sha256 ($expectedPriorSha)."
    }
    $bakFile = Join-Path $promoDir 'prior-aether.exe.bak'
    Assert-PhysicalPathInsideRoot -BaseRoot $CheckoutRoot -TargetPath $bakFile -Label 'promotion/prior-aether.exe.bak'
    if (-not (Test-Path -LiteralPath $bakFile -PathType Leaf)) {
        throw "Cannot recover failed promotion: canonical prior backup missing ($bakFile)."
    }
    [AetherFlywheelGuardV17]::AssertValidPe64($bakFile)
    $bakSha = Get-FileSha256Strict -FilePath $bakFile
    if ($bakSha -ne $expectedPriorSha) {
        throw "Cannot recover failed promotion: prior backup SHA-256 ($bakSha) != receipt prior_sha256 ($expectedPriorSha)."
    }
    $liveBinPath = Join-Path $CheckoutRoot 'bin\aether.exe'
    Assert-PhysicalPathInsideRoot -BaseRoot $CheckoutRoot -TargetPath $liveBinPath -Label 'live bin/aether.exe'
    [AetherFlywheelGuardV17]::AssertValidPe64($liveBinPath)
    $liveBinSha = Get-FileSha256Strict -FilePath $liveBinPath
    if ($liveBinSha -ne $expectedPriorSha) {
        throw "Cannot recover failed promotion: live bin/aether.exe ($liveBinSha) != receipt prior_sha256 ($expectedPriorSha)."
    }
}

# R4-B3 (P12) & R5-B2 (Q17): Strict production benchmark validation for BOTH micro & app tracks!
$CanonicalMicroKernels = @('mandelbrot', 'nbody', 'collatz', 'sieve', 'quicksort', 'tail_lcg')
function Assert-BenchmarkSchemaValid {
    param([string]$Kind, [string]$BenchPath)
    $raw = Get-Content -LiteralPath $BenchPath -Raw -Encoding UTF8
    $obj = Parse-JsonStrict -JsonText $raw -Label $BenchPath
    Assert-BenchmarkNoFailureFlagsRecursive -Obj $obj -PathLabel $Kind
    Assert-NoNegativeNumbersRecursive -Obj $obj -PathLabel $Kind

    if ($Kind -eq 'micro_bench_json') {
        foreach ($reqStr in @('cpu', 'compiler', 'parallel_mandelbrot')) {
            if (-not (Test-HasProp $obj $reqStr) -or -not (Test-NonEmptyString $obj.$reqStr)) {
                throw "Benchmark 'micro_bench_json' ($BenchPath) missing required non-empty string '$reqStr'."
            }
        }
        if (-not (Test-HasProp $obj 'compile_ms') -or $null -eq $obj.compile_ms) {
            throw "Benchmark 'micro_bench_json' ($BenchPath) missing required 'compile_ms' metrics."
        }
        foreach ($cm in @('aether_pure_x64', 'msvc_c', 'rustc', 'go')) {
            if (-not (Test-HasProp $obj.compile_ms $cm) -or -not (Test-StrictPositiveFiniteNumber $obj.compile_ms.$cm)) {
                throw "Benchmark 'micro_bench_json' ($BenchPath) missing finite positive 'compile_ms.$cm'."
            }
        }
        if (-not (Test-HasProp $obj 'geomean') -or $null -eq $obj.geomean) {
            throw "Benchmark 'micro_bench_json' ($BenchPath) missing required 'geomean' metrics."
        }
        foreach ($gm in @('vs_c', 'vs_rust', 'vs_go')) {
            if (-not (Test-HasProp $obj.geomean $gm) -or -not (Test-StrictPositiveFiniteNumber $obj.geomean.$gm)) {
                throw "Benchmark 'micro_bench_json' ($BenchPath) missing finite positive 'geomean.$gm'."
            }
        }
        if (-not (Test-HasProp $obj 'kernels') -or -not ($obj.kernels -is [System.Array]) -or @($obj.kernels).Count -lt $CanonicalMicroKernels.Count) {
            throw "Benchmark 'micro_bench_json' ($BenchPath) must contain all $($CanonicalMicroKernels.Count) canonical scalar kernels."
        }
        $seenK = New-Object 'System.Collections.Generic.HashSet[string]' ([System.StringComparer]::Ordinal)
        foreach ($k in $obj.kernels) {
            if (-not (Test-HasProp $k 'kernel') -or -not (Test-NonEmptyString $k.kernel)) {
                throw "Benchmark 'micro_bench_json' kernel entry missing non-empty string 'kernel' name."
            }
            if (-not $seenK.Add($k.kernel)) {
                throw "Benchmark 'micro_bench_json' contains duplicate kernel '$($k.kernel)'."
            }
            foreach ($km in @('aether_ms', 'c_ms', 'rust_ms', 'go_ms', 'vs_c', 'vs_rust', 'vs_go')) {
                if (-not (Test-HasProp $k $km) -or -not (Test-StrictPositiveFiniteNumber $k.$km)) {
                    throw "Benchmark 'micro_bench_json' kernel '$($k.kernel)' missing finite positive numeric '$km'."
                }
            }
            if (-not (Test-HasProp $k 'checksum') -or -not (Test-NonEmptyString $k.checksum)) {
                throw "Benchmark 'micro_bench_json' kernel '$($k.kernel)' missing non-empty string 'checksum'."
            }
        }
        foreach ($reqK in $CanonicalMicroKernels) {
            if (-not $seenK.Contains($reqK)) {
                throw "Benchmark 'micro_bench_json' ($BenchPath) missing canonical kernel '$reqK'."
            }
        }
    } else {
        # Strict production bench/app_bench/results.json schema (NO compact fixture fallback!)
        if (-not (Test-HasProp $obj 'cpu') -or -not (Test-NonEmptyString $obj.cpu)) {
            throw "Benchmark 'app_bench_json' ($BenchPath) missing required non-empty string 'cpu'."
        }
        if (-not (Test-HasProp $obj 'parity') -or $null -eq $obj.parity -or
            -not (Test-HasProp $obj.parity 'files') -or -not (Test-StrictPositiveFiniteNumber $obj.parity.files) -or
            -not (Test-HasProp $obj.parity 'code_loc') -or -not (Test-StrictPositiveFiniteNumber $obj.parity.code_loc) -or
            -not (Test-HasProp $obj.parity 'fns') -or -not (Test-StrictPositiveFiniteNumber $obj.parity.fns)) {
            throw "Benchmark 'app_bench_json' ($BenchPath) missing valid positive production 'parity' metrics (files, code_loc, fns)."
        }
        if (-not (Test-HasProp $obj 'build') -or $null -eq $obj.build -or
            -not (Test-HasProp $obj.build 'aether') -or $null -eq $obj.build.aether -or
            -not (Test-HasProp $obj.build.aether 'compile_ms') -or -not (Test-StrictPositiveFiniteNumber $obj.build.aether.compile_ms) -or
            -not (Test-HasProp $obj.build.aether 'size_kb') -or -not (Test-StrictPositiveFiniteNumber $obj.build.aether.size_kb)) {
            throw "Benchmark 'app_bench_json' ($BenchPath) missing valid positive production 'build.aether' metrics (compile_ms, size_kb)."
        }
        if (-not (Test-HasProp $obj 'cli_scan_5round_median') -or $null -eq $obj.cli_scan_5round_median -or
            -not (Test-HasProp $obj.cli_scan_5round_median 'aether') -or $null -eq $obj.cli_scan_5round_median.aether -or
            -not (Test-HasProp $obj.cli_scan_5round_median.aether 'in_proc_ms') -or -not (Test-StrictPositiveFiniteNumber $obj.cli_scan_5round_median.aether.in_proc_ms) -or
            -not (Test-HasProp $obj.cli_scan_5round_median.aether 'wall_ms') -or -not (Test-StrictPositiveFiniteNumber $obj.cli_scan_5round_median.aether.wall_ms)) {
            throw "Benchmark 'app_bench_json' ($BenchPath) missing valid positive production 'cli_scan_5round_median.aether' metrics (in_proc_ms, wall_ms)."
        }
        if (-not (Test-HasProp $obj 'http_server') -or $null -eq $obj.http_server -or
            -not (Test-HasProp $obj.http_server 'aether') -or $null -eq $obj.http_server.aether -or
            -not (Test-HasProp $obj.http_server.aether 'http_default') -or $null -eq $obj.http_server.aether.http_default -or
            -not (Test-HasProp $obj.http_server.aether.http_default 'req_per_sec') -or -not (Test-StrictPositiveFiniteNumber $obj.http_server.aether.http_default.req_per_sec) -or
            -not (Test-HasProp $obj.http_server.aether.http_default 'total_ms') -or -not (Test-StrictPositiveFiniteNumber $obj.http_server.aether.http_default.total_ms)) {
            throw "Benchmark 'app_bench_json' ($BenchPath) missing valid positive production 'http_server.aether.http_default' metrics (req_per_sec, total_ms)."
        }
    }
}

function Assert-FindingsArray {
    param($ParentObj, [string]$FieldName, [string]$ExpectedSeverity, $SeenIdsCI)
    if (-not (Test-HasProp $ParentObj $FieldName)) {
        throw "Review JSON missing required array '$FieldName'."
    }
    $Arr = $ParentObj.$FieldName
    if ($null -eq $Arr -or -not ($Arr -is [System.Array])) {
        throw "Review JSON missing required array '$FieldName'."
    }
    $openIds = New-Object System.Collections.Generic.List[string]
    foreach ($item in $Arr) {
        foreach ($p in @('id', 'severity', 'summary', 'location', 'status')) {
            if (-not (Test-HasProp $item $p) -or -not (Test-NonEmptyString $item.$p)) {
                throw "Finding in '$FieldName' missing required non-empty string property '$p'."
            }
        }
        $fid = $item.id
        # R3-B2: Reject duplicate AND case-colliding finding IDs using OrdinalIgnoreCase
        if (-not $SeenIdsCI.Add($fid)) {
            throw "Duplicate or case-colliding finding ID '$fid' within review round."
        }
        if (-not (Test-ExactString $item.severity $ExpectedSeverity)) {
            throw "Finding '$fid' in '$FieldName' has severity '$($item.severity)' (expected '$ExpectedSeverity')."
        }
        if (-not (Test-StringIn $item.status @('OPEN', 'CLOSED'))) {
            throw "Finding '$fid' has invalid status '$($item.status)' (must be OPEN or CLOSED)."
        }
        if (Test-ExactString $item.status 'OPEN') { $openIds.Add($fid) }
    }
    return $openIds.ToArray()
}

# R8-B1, R9-B1, R10-B1 & R11-B1: Real CommonMark AST (PowerShell's built-in Markdig loaded lazily on demand) single-decision extractor!
# Blocks HTML comments, <pre>/<div>/open HTML containers, nested list/quote fences, indented fences, unclosed fences, and ALL competing decisions at BOTH ingestion and replay!
function Ensure-MarkdigLoaded {
    if (-not ('Markdig.Markdown' -as [type])) {
        $mdDll = Get-ChildItem -LiteralPath $PSHOME -Filter 'Markdig*.dll' -ErrorAction SilentlyContinue | Select-Object -First 1
        if ($null -eq $mdDll) {
            throw "Required PowerShell built-in Markdig assembly not found under '$PSHOME'."
        }
        [void][System.Reflection.Assembly]::LoadFrom($mdDll.FullName)
    }
}

function Collect-MarkdigFencedBlocks {
    param($Block, [bool]$IsTopLevel, $TopList, $NestedList)
    if ($Block -is [Markdig.Syntax.FencedCodeBlock]) {
        if ($IsTopLevel) { $TopList.Add($Block) } else { $NestedList.Add($Block) }
        return
    }
    if ($Block -is [Markdig.Syntax.ContainerBlock]) {
        foreach ($child in $Block) {
            Collect-MarkdigFencedBlocks -Block $child -IsTopLevel $false -TopList $TopList -NestedList $NestedList
        }
    }
}

# R13-B1: Traverse ONLY genuine Markdig raw HTML AST nodes (HtmlBlock & HtmlInline) in exact left-to-right order — NEVER reconstruct HTML from escaped/formatted LiteralInline text!
function Scan-MarkdigInlineHtmlNodes {
    param($Inline, $HtmlState)
    if ($null -eq $Inline -or ($Inline -is [Markdig.Syntax.Inlines.CodeInline])) { return }
    if ($Inline -is [Markdig.Syntax.Inlines.HtmlInline]) {
        [AetherFlywheelGuardV17]::ScanHtmlTagsIntoState([string]$Inline.Tag, $false, $HtmlState)
        return
    }
    if ($Inline -is [Markdig.Syntax.Inlines.ContainerInline]) {
        $cur = $Inline.FirstChild
        while ($null -ne $cur) {
            Scan-MarkdigInlineHtmlNodes -Inline $cur -HtmlState $HtmlState
            $cur = $cur.NextSibling
        }
    }
}

function Scan-MarkdigBlockHtmlContainers {
    param($Block, $HtmlState)
    if ($Block -is [Markdig.Syntax.HtmlBlock]) {
        [AetherFlywheelGuardV17]::ScanHtmlTagsIntoState($Block.Lines.ToString(), $true, $HtmlState)
        return
    }
    if ($Block -is [Markdig.Syntax.CodeBlock]) { return }
    if ($Block -is [Markdig.Syntax.LeafBlock] -and $null -ne $Block.Inline) {
        Scan-MarkdigInlineHtmlNodes -Inline $Block.Inline -HtmlState $HtmlState
        return
    }
    if ($Block -is [Markdig.Syntax.ContainerBlock]) {
        foreach ($child in $Block) {
            Scan-MarkdigBlockHtmlContainers -Block $child -HtmlState $HtmlState
        }
    }
}

function Extract-SingleJsonBlock {
    param([string]$RawText)
    if ([string]::IsNullOrEmpty($RawText)) {
        throw "Astra response is empty."
    }
    Ensure-MarkdigLoaded
    $normText = $RawText
    if ($normText.Length -gt 0 -and [int]$normText[0] -eq 0xFEFF) {
        $normText = $normText.Substring(1)
    }
    $normText = ($normText -replace "`r`n", "`n") -replace "`r", "`n"

    $doc = [Markdig.Markdown]::Parse($normText, $true)
    $topAllFences = New-Object 'System.Collections.Generic.List[object]'
    $nestedAllFences = New-Object 'System.Collections.Generic.List[object]'
    $topBlockIdxByFence = New-Object 'System.Collections.Generic.Dictionary[object,int]'
    for ($i = 0; $i -lt $doc.Count; $i++) {
        $blk = $doc[$i]
        if ($blk -is [Markdig.Syntax.FencedCodeBlock]) {
            $topAllFences.Add($blk)
            $topBlockIdxByFence[$blk] = $i
        } else {
            Collect-MarkdigFencedBlocks -Block $blk -IsTopLevel $false -TopList $topAllFences -NestedList $nestedAllFences
        }
    }

    foreach ($f in $topAllFences) {
        if ($f.ClosingFencedCharCount -lt $f.OpeningFencedCharCount) {
            throw "Astra response contains an unclosed fenced code block."
        }
    }
    foreach ($f in $nestedAllFences) {
        if ($f.ClosingFencedCharCount -lt $f.OpeningFencedCharCount) {
            throw "Astra response contains an unclosed fenced code block."
        }
    }

    $topCands = New-Object 'System.Collections.Generic.List[object]'
    $topBodies = New-Object 'System.Collections.Generic.List[string]'
    $topInfos = New-Object 'System.Collections.Generic.List[string]'
    foreach ($f in $topAllFences) {
        $bRaw = $f.Lines.ToString()
        $infoPart = if ($null -eq $f.Info) { '' } else { ([string]$f.Info).Trim() }
        $argsPart = if ($null -eq $f.Arguments) { '' } else { ([string]$f.Arguments).Trim() }
        $iFull = if ([string]::IsNullOrEmpty($argsPart)) { $infoPart } else { "$infoPart $argsPart" }
        if ([AetherFlywheelGuardV17]::IsDecisionRelevantFenceBody($bRaw, $iFull)) {
            $topCands.Add($f)
            $topBodies.Add($bRaw.Trim())
            $topInfos.Add($iFull)
        }
    }
    $nestedCandCount = 0
    foreach ($f in $nestedAllFences) {
        $bRaw = $f.Lines.ToString()
        $infoPart = if ($null -eq $f.Info) { '' } else { ([string]$f.Info).Trim() }
        $argsPart = if ($null -eq $f.Arguments) { '' } else { ([string]$f.Arguments).Trim() }
        $iFull = if ([string]::IsNullOrEmpty($argsPart)) { $infoPart } else { "$infoPart $argsPart" }
        if ([AetherFlywheelGuardV17]::IsDecisionRelevantFenceBody($bRaw, $iFull)) {
            $nestedCandCount++
        }
    }

    $totalCands = $topCands.Count + $nestedCandCount
    if ($totalCands -eq 0) {
        throw "Astra response does not contain an eligible top-level fenced ``````json ... `````` decision block."
    }
    if ($totalCands -gt 1) {
        throw "Astra response contains $totalCands fenced JSON/decision blocks (must contain exactly one top-level canonical ``````json decision block)."
    }
    if ($topCands.Count -eq 0 -and $nestedCandCount -eq 1) {
        throw "Astra response decision block must use an unindented top-level column-0 canonical lowercase 3-backtick ``````json fence (found nested fenced JSON/decision block inside container)."
    }

    $soleFcb = $topCands[0]
    $soleBody = $topBodies[0]
    $soleInfoFull = $topInfos[0]
    $closeTrivia = $soleFcb.TriviaBeforeClosingFence.ToString()
    $closeIndented = -not [string]::IsNullOrEmpty($closeTrivia)
    if ($soleFcb.Column -ne 0 -or $soleFcb.IndentCount -ne 0 -or $closeIndented -or
        [char]$soleFcb.FencedChar -ne [char]'`' -or $soleFcb.OpeningFencedCharCount -ne 3 -or $soleFcb.ClosingFencedCharCount -ne 3 -or
        -not [string]::Equals([string]$soleFcb.Info, 'json', [System.StringComparison]::Ordinal) -or -not [string]::IsNullOrEmpty([string]$soleFcb.Arguments)) {
        $fenceStr = ([string][char]$soleFcb.FencedChar) * $soleFcb.OpeningFencedCharCount
        throw "Astra response decision block must use unindented top-level column-0 canonical lowercase 3-backtick ``````json fence (got '$fenceStr$soleInfoFull', col=$($soleFcb.Column), indent=$($soleFcb.IndentCount), closeIndented=$closeIndented)."
    }

    $acceptedTopIdx = $topBlockIdxByFence[$soleFcb]
    $htmlState = New-Object HtmlScanStateV17
    for ($i = 0; $i -lt $acceptedTopIdx -and $i -lt $doc.Count; $i++) {
        Scan-MarkdigBlockHtmlContainers -Block $doc[$i] -HtmlState $htmlState
    }
    if ($htmlState.OpenTags.Count -gt 0) {
        $openHtmlTag = $htmlState.OpenTags.Peek().Tag
        throw "Astra response places decision block inside an open HTML container (<$openHtmlTag>); decision must be a visible top-level CommonMark fenced block."
    }
    # R12-B1: Also inspect trailing blocks after the fence to reject raw <style>/<script> CSS/JS hiding placed below the decision!
    $trailingState = New-Object HtmlScanStateV17
    for ($i = $acceptedTopIdx + 1; $i -lt $doc.Count; $i++) {
        Scan-MarkdigBlockHtmlContainers -Block $doc[$i] -HtmlState $trailingState
    }
    if (-not $soleBody.StartsWith('{') -or -not $soleBody.EndsWith('}')) {
        throw "Astra response ``````json decision block must contain a JSON object."
    }

    [AetherFlywheelGuardV17]::AssertNoCompetingDecisionOutsideSpan($normText, [int]$soleFcb.Span.Start, [int]$soleFcb.Span.End)
    return $soleBody
}

# R6-m2 (R07): Enumerate ALL finding IDs across ALL 4 severities (Blocker, Major, Minor, Suggestion) and BOTH OPEN/CLOSED statuses!
function Get-AllFindingIds {
    param($Decision)
    $all = New-Object System.Collections.Generic.List[string]
    foreach ($fn in @('blockers', 'majors', 'minors', 'suggestions')) {
        if ((Test-HasProp $Decision $fn) -and ($Decision.$fn -is [System.Array])) {
            foreach ($it in $Decision.$fn) {
                if ((Test-HasProp $it 'id') -and (Test-NonEmptyString $it.id)) {
                    $all.Add([string]$it.id)
                }
            }
        }
    }
    return $all.ToArray()
}

# R4-B2 (P07, P08, P24): Single authoritative finding-closure algorithm shared by history replay AND recording validation!
function Apply-RoundClosuresStrict {
    param(
        $Decision,
        [string]$GateName,
        [int]$RoundNum,
        [string[]]$OpenBlockerIds,
        [string[]]$OpenMajorIds,
        $OpenInheritedSet,
        [switch]$MutateInheritedSet
    )
    if (-not (Test-HasProp $Decision 'prior_finding_closures') -or -not ($Decision.prior_finding_closures -is [System.Array])) {
        throw "Gate $GateName R$RoundNum missing required array 'prior_finding_closures'."
    }
    $isReject = Test-ExactString $Decision.verdict 'REJECT'
    $isApprove = Test-ExactString $Decision.verdict 'APPROVE'

    # Reject case-colliding new finding IDs against inherited set of different case
    foreach ($nid in ($OpenBlockerIds + $OpenMajorIds)) {
        foreach ($inh in $OpenInheritedSet) {
            if ([string]::Equals($nid, $inh, [System.StringComparison]::OrdinalIgnoreCase) -and -not [string]::Equals($nid, $inh, [System.StringComparison]::Ordinal)) {
                throw "Case-colliding finding ID '$nid' conflicts with inherited finding '$inh'."
            }
        }
    }

    $closedMap = New-Object 'System.Collections.Generic.Dictionary[string,string]' ([System.StringComparer]::Ordinal)
    $unresolvedInherited = 0
    $hasObjected = $false
    foreach ($cl in $Decision.prior_finding_closures) {
        if (-not (Test-HasProp $cl 'id') -or -not (Test-NonEmptyString $cl.id) -or
            -not (Test-HasProp $cl 'decision') -or -not (Test-StringIn $cl.decision @('CLOSED', 'REMAINS_OPEN', 'OBJECTED')) -or
            -not (Test-HasProp $cl 'evidence') -or -not (Test-NonEmptyString $cl.evidence)) {
            throw "Gate $GateName R$RoundNum has invalid entry in prior_finding_closures (id, decision in CLOSED|REMAINS_OPEN|OBJECTED, and evidence must all be strict non-empty strings)."
        }
        $cid = $cl.id
        $cdec = $cl.decision
        if ($closedMap.ContainsKey($cid)) {
            throw "Gate $GateName R$RoundNum has duplicate ID '$cid' in prior_finding_closures."
        }
        if (-not $OpenInheritedSet.Contains($cid)) {
            throw "Gate $GateName R$RoundNum has unknown finding ID '$cid' in prior_finding_closures (not an inherited open Blocker/Major)."
        }
        # R4-B2 (P07): REJECT reviews NEVER close inherited findings (consistent between recording & history replay!)
        if ($isReject -and (Test-ExactString $cdec 'CLOSED')) {
            throw "Gate $GateName R$RoundNum REJECT review cannot mark inherited finding '$cid' as CLOSED."
        }
        if ((Test-ExactString $cdec 'CLOSED') -and ((Test-StringIn $cid $OpenBlockerIds) -or (Test-StringIn $cid $OpenMajorIds))) {
            throw "Contradictory closure in Gate $GateName R${RoundNum}: finding '$cid' marked CLOSED while still OPEN in findings."
        }
        $closedMap[$cid] = $cdec
        if (-not (Test-ExactString $cdec 'CLOSED')) { $unresolvedInherited++ }
        if (Test-ExactString $cdec 'OBJECTED') { $hasObjected = $true }
    }

    if (-not $isReject) {
        foreach ($inhId in @($OpenInheritedSet)) {
            if (-not $closedMap.ContainsKey($inhId)) {
                throw "Gate $GateName R$RoundNum failed to account for inherited open finding '$inhId' in prior_finding_closures."
            }
            if ($isApprove -and -not (Test-ExactString $closedMap[$inhId] 'CLOSED')) {
                throw "Gate $GateName R$RoundNum APPROVE left inherited finding '$inhId' unresolved ($($closedMap[$inhId]))."
            }
        }
    } else {
        $unresolvedInherited = $OpenInheritedSet.Count
    }

    if ($MutateInheritedSet) {
        if (-not $isReject) {
            foreach ($inhId in @($OpenInheritedSet)) {
                if ($closedMap.ContainsKey($inhId) -and (Test-ExactString $closedMap[$inhId] 'CLOSED')) {
                    $null = $OpenInheritedSet.Remove($inhId)
                }
            }
        }
        foreach ($nid in ($OpenBlockerIds + $OpenMajorIds)) {
            $null = $OpenInheritedSet.Add($nid)
        }
    }

    return [pscustomobject]@{
        UnresolvedInherited = $unresolvedInherited
        HasObjected         = $hasObjected
    }
}

# R6-M2 (R11), R9-B5 & R9-M3: Shared FULL static schema + authoritative base_sha prior_binary_sha256 + causal timeline (commit <= run/bench <= generated_at_utc) + Git commit/diff/changed_files + Gate A coverage validator!
function Assert-EvidencePackSchemaStatic {
    param(
        [string]$CheckoutRoot,
        $Cycle,
        $Ev,
        [string]$EvRawJson,
        [string]$Label,
        $GateAHistRecord = $null,
        [string]$ExpectedDesignSha = '',
        [string]$ExpectedCandidateSha = '',
        [string]$ExpectedStage3Sha = ''
    )
    foreach ($req in @('schema_version', 'generated_at_utc', 'cycle_id', 'checkout_root', 'base_sha', 'prior_binary_sha256', 'candidate_sha', 'commit_time_utc', 'design_sha256', 'gate_a_round', 'gate_a_record_sha256', 'patch_file', 'patch_sha256', 'changed_files', 'stage2', 'stage3', 'runs', 'holdout_results', 'benchmarks')) {
        if (-not (Test-HasProp $Ev $req)) {
            throw "Malformed evidence pack '$Label': missing required property '$req'."
        }
    }
    if (-not (Test-ExactString $Ev.schema_version '2.0.0')) {
        throw "Malformed evidence pack '$Label': schema_version must be strict string '2.0.0'."
    }
    if (-not (Test-NonEmptyString $Ev.generated_at_utc)) {
        throw "Evidence pack '$Label' generated_at_utc must be a strict non-empty ISO-8601 string."
    }
    $evGenUtc = Parse-UtcTimestamp $Ev.generated_at_utc
    if (-not (Test-ExactString $Ev.cycle_id $Cycle.id)) {
        throw "Evidence pack '$Label' cycle_id must be strict string '$($Cycle.id)' (got '$($Ev.cycle_id)')."
    }
    if (-not (Test-NonEmptyString $Ev.checkout_root) -or -not (Test-SameNormalizedPath -PathA $Ev.checkout_root -PathB $CheckoutRoot -VerifyExistingDirIdentity)) {
        throw "Evidence pack '$Label' checkout_root '$($Ev.checkout_root)' != '$CheckoutRoot'."
    }
    if (-not (Test-HexString $Ev.base_sha 40) -or $Ev.base_sha.ToLowerInvariant() -ne $Cycle.base_sha.ToLowerInvariant()) {
        throw "Evidence pack '$Label' base_sha must be strict 40-hex string matching frozen base_sha '$($Cycle.base_sha)'."
    }
    # R9-B5: Always re-derive rollback anchor from committed base_sha:bin/aether.exe and require exact match in evidence-pack.json!
    $authBasePriorSha = Assert-PriorBinaryPreserved -CheckoutRoot $CheckoutRoot -CommitSha $Cycle.base_sha -ExpectedPriorSha $Cycle.prior_binary_sha256
    if (-not (Test-HexString $Ev.prior_binary_sha256 64) -or $Ev.prior_binary_sha256.ToUpperInvariant() -ne $authBasePriorSha) {
        throw "Evidence pack '$Label' prior_binary_sha256 '$($Ev.prior_binary_sha256)' disagrees with authoritative base_sha prior binary '$authBasePriorSha'."
    }
    if (-not (Test-HexString $Ev.candidate_sha 40) -or $Ev.candidate_sha.ToLowerInvariant() -eq $Cycle.base_sha.ToLowerInvariant()) {
        throw "Evidence pack '$Label' candidate_sha invalid, non-string, or equal to base_sha."
    }
    if (-not [string]::IsNullOrEmpty($ExpectedCandidateSha) -and $Ev.candidate_sha.ToLowerInvariant() -ne $ExpectedCandidateSha.ToLowerInvariant()) {
        throw "Evidence pack '$Label' candidate_sha ($($Ev.candidate_sha)) != expected ($ExpectedCandidateSha)."
    }
    if (-not (Test-NonEmptyString $Ev.commit_time_utc)) {
        throw "Evidence pack '$Label' commit_time_utc must be a non-empty string."
    }
    if (-not (Test-HexString $Ev.design_sha256 64) -or -not (Test-HexString $Ev.gate_a_record_sha256 64) -or -not (Test-HexString $Ev.patch_sha256 64)) {
        throw "Evidence pack '$Label' design_sha256, gate_a_record_sha256, and patch_sha256 must be strict 64-hex SHA-256 strings."
    }
    if (-not [string]::IsNullOrEmpty($ExpectedDesignSha) -and $Ev.design_sha256.ToUpperInvariant() -ne $ExpectedDesignSha.ToUpperInvariant()) {
        throw "Evidence pack '$Label' design_sha256 mismatch."
    }
    if (-not (Test-ExactString $Ev.patch_file 'evidence/candidate.patch')) {
        throw "Evidence pack '$Label' patch_file must be canonical strict string 'evidence/candidate.patch' (got '$($Ev.patch_file)')."
    }
    $null = Invoke-GitStrict -Root $CheckoutRoot -GitArgs @('merge-base', '--is-ancestor', $Cycle.base_sha, $Ev.candidate_sha)
    # R8-B5 & R9-B5: Candidate commit MUST preserve valid PE64 bin/aether.exe matching authoritative base_sha prior binary!
    $null = Assert-PriorBinaryPreserved -CheckoutRoot $CheckoutRoot -CommitSha $Ev.candidate_sha -ExpectedPriorSha $authBasePriorSha

    $gitCommitIso = Invoke-GitStrict -Root $CheckoutRoot -GitArgs @('show', '-s', '--format=%cI', $Ev.candidate_sha)
    $gitCommitTimeUtc = Parse-UtcTimestamp $gitCommitIso
    $evCommitTimeUtc = Parse-UtcTimestamp $Ev.commit_time_utc
    if ($evCommitTimeUtc -ne $gitCommitTimeUtc) {
        throw "Evidence pack '$Label' commit_time_utc ($($evCommitTimeUtc.ToString('o'))) disagrees with authoritative Git commit timestamp ($($gitCommitTimeUtc.ToString('o')))."
    }
    if ($evGenUtc -lt $gitCommitTimeUtc) {
        throw "Chronology violation in '$Label': generated_at_utc ($($evGenUtc.ToString('o'))) predates authoritative Git commit timestamp ($($gitCommitTimeUtc.ToString('o')))."
    }

    $evGaRound = [AetherFlywheelGuardV17]::AssertExactIntAtPath($EvRawJson, @('gate_a_round'))
    if ($evGaRound -lt 1) {
        throw "Evidence pack '$Label' gate_a_round must be >= 1."
    }
    if ($null -ne $GateAHistRecord) {
        if ($evGaRound -ne $GateAHistRecord.Round) {
            throw "Evidence pack '$Label' gate_a_round ($evGaRound) != Gate A round ($($GateAHistRecord.Round))."
        }
        if ($Ev.gate_a_record_sha256.ToUpperInvariant() -ne $GateAHistRecord.RecordSha256) {
            throw "Evidence pack '$Label' gate_a_record_sha256 ($($Ev.gate_a_record_sha256)) != Gate A record ($($GateAHistRecord.RecordSha256))."
        }
    }

    if (-not (Test-FlatNonEmptyStringArray $Ev.changed_files) -or @($Ev.changed_files).Count -lt 1) {
        throw "Evidence pack '$Label' changed_files must be a non-empty flat array of non-empty strings."
    }
    $liveNameStatusRaw = Invoke-GitStrict -Root $CheckoutRoot -GitArgs @('diff', '--name-status', "$($Cycle.base_sha)..$($Ev.candidate_sha)")
    $liveChanged = @(
        if (-not [string]::IsNullOrWhiteSpace($liveNameStatusRaw)) {
            $liveNameStatusRaw -split "`r?`n"
        }
    )
    if (-not (Test-ExactStringArray -Actual $Ev.changed_files -Expected $liveChanged)) {
        throw "Evidence drift ('$Label'): changed_files manifest does not match git diff --name-status $($Cycle.base_sha)..$($Ev.candidate_sha)."
    }

    foreach ($sf in @('stage2', 'stage3')) {
        $so = $Ev.$sf
        if ($null -eq $so -or $so -is [string] -or $so -is [ValueType] -or $so -is [System.Array]) {
            throw "Evidence pack '$Label' '$sf' must be a JSON object."
        }
        foreach ($sp in @('path', 'size', 'sha256')) {
            if (-not (Test-HasProp $so $sp)) { throw "Evidence pack '$Label' '$sf' missing '$sp'." }
        }
        $szExact = [AetherFlywheelGuardV17]::AssertExactIntAtPath($EvRawJson, @($sf, 'size'))
        if (-not (Test-NonEmptyString $so.path) -or -not (Test-HexString $so.sha256 64) -or $szExact -le 0) {
            throw "Evidence pack '$Label' '$sf' has invalid path, size, or SHA-256."
        }
    }
    if ($Ev.stage2.sha256.ToUpperInvariant() -ne $Ev.stage3.sha256.ToUpperInvariant() -or [long]$Ev.stage2.size -ne [long]$Ev.stage3.size) {
        throw "Evidence pack '$Label' Stage-2/Stage-3 digest or size mismatch."
    }
    if (Test-SameNormalizedPath -PathA $Ev.stage2.path -PathB $Ev.stage3.path) {
        throw "Evidence pack '$Label' stage2 and stage3 paths are aliased."
    }
    if (-not [string]::IsNullOrEmpty($ExpectedStage3Sha) -and $Ev.stage3.sha256.ToUpperInvariant() -ne $ExpectedStage3Sha.ToUpperInvariant()) {
        throw "Evidence pack '$Label' stage3.sha256 ($($Ev.stage3.sha256)) != expected ($ExpectedStage3Sha)."
    }

    if ($null -eq $Ev.runs -or $Ev.runs -is [string] -or $Ev.runs -is [ValueType] -or $Ev.runs -is [System.Array]) {
        throw "Evidence pack '$Label' runs must be a JSON object."
    }
    foreach ($rk in $RequiredRunKeys) {
        if (-not (Test-HasProp $Ev.runs $rk)) {
            throw "Evidence pack '$Label' missing mandatory run track '$rk'."
        }
        $r = $Ev.runs.$rk
        if ($null -eq $r -or $r -is [string] -or $r -is [ValueType] -or $r -is [System.Array]) {
            throw "Evidence pack '$Label' run '$rk' must be a JSON object."
        }
        foreach ($rp in @('command', 'exit_code', 'timestamp_utc', 'log_path', 'log_sha256')) {
            if (-not (Test-HasProp $r $rp)) { throw "Evidence pack '$Label' run '$rk' missing '$rp'." }
        }
        if (-not (Test-NonEmptyString $r.command) -or -not (Test-NonEmptyString $r.timestamp_utc) -or -not (Test-NonEmptyString $r.log_path) -or -not (Test-HexString $r.log_sha256 64)) {
            throw "Evidence pack '$Label' run '$rk' has invalid non-string or malformed command/timestamp_utc/log_path/log_sha256."
        }
        $exInt = [AetherFlywheelGuardV17]::AssertExactIntAtPath($EvRawJson, @('runs', $rk, 'exit_code'))
        if ($exInt -ne 0) {
            throw "Evidence pack '$Label' run '$rk' must have strict integer exit_code=0 (got $exInt)."
        }
        $rt = Parse-UtcTimestamp $r.timestamp_utc
        if ($rt -lt $gitCommitTimeUtc) {
            throw "Stale verification track '$rk' in '$Label': timestamp $($rt.ToString('o')) predates candidate commit."
        }
        if ($rt -gt $evGenUtc) {
            throw "Future/post-publication timestamp on verification track '$rk' in '$Label': timestamp $($rt.ToString('o')) exceeds evidence generated_at_utc ($($evGenUtc.ToString('o')))."
        }
    }

    $advRun = $Ev.runs.adversarial_tests
    if (-not (Test-HasProp $advRun 'covered_tests') -or -not (Test-FlatNonEmptyStringArray $advRun.covered_tests) -or @($advRun.covered_tests).Count -lt 1) {
        throw "Evidence pack '$Label' run 'adversarial_tests' covered_tests must be a non-empty flat array of non-empty strings."
    }
    $coveredAdvSet = New-Object 'System.Collections.Generic.HashSet[string]' ([System.StringComparer]::Ordinal)
    foreach ($ct in $advRun.covered_tests) { $null = $coveredAdvSet.Add($ct) }
    if ($null -ne $GateAHistRecord -and (Test-HasProp $GateAHistRecord.Record.decision 'adversarial_tests')) {
        foreach ($reqAdv in $GateAHistRecord.Record.decision.adversarial_tests) {
            if (-not $coveredAdvSet.Contains([string]$reqAdv)) {
                throw "Evidence missing Gate A mandated adversarial test '$reqAdv' (in '$Label')."
            }
        }
    }

    if (-not ($Ev.holdout_results -is [System.Array]) -or @($Ev.holdout_results).Count -lt 1) {
        throw "Evidence pack '$Label' holdout_results must be a non-empty array."
    }
    $coveredHoldSet = New-Object 'System.Collections.Generic.HashSet[string]' ([System.StringComparer]::Ordinal)
    $coveredHoldSetCI = New-Object 'System.Collections.Generic.HashSet[string]' ([System.StringComparer]::OrdinalIgnoreCase)
    foreach ($hr in $Ev.holdout_results) {
        if ($null -eq $hr -or $hr -is [string] -or $hr -is [ValueType] -or $hr -is [System.Array]) {
            throw "Evidence pack '$Label' holdout_results entry must be a JSON object."
        }
        foreach ($hp in @('name', 'command', 'exit_code', 'timestamp_utc', 'log_path', 'log_sha256')) {
            if (-not (Test-HasProp $hr $hp)) { throw "Evidence pack '$Label' holdout entry missing '$hp'." }
        }
        if (-not (Test-NonEmptyString $hr.name) -or -not (Test-NonEmptyString $hr.command) -or -not (Test-NonEmptyString $hr.timestamp_utc) -or -not (Test-NonEmptyString $hr.log_path) -or -not (Test-HexString $hr.log_sha256 64)) {
            throw "Evidence pack '$Label' holdout entry has invalid non-string or malformed fields."
        }
        if (-not (Test-StrictIntZero $hr.exit_code)) {
            throw "Evidence pack '$Label' holdout '$($hr.name)' must have strict integer exit_code=0."
        }
        $ht = Parse-UtcTimestamp $hr.timestamp_utc
        if ($ht -lt $gitCommitTimeUtc) {
            throw "Stale holdout workload '$($hr.name)' in '$Label': timestamp predates candidate commit."
        }
        if ($ht -gt $evGenUtc) {
            throw "Future/post-publication timestamp on holdout workload '$($hr.name)' in '$Label': timestamp $($ht.ToString('o')) exceeds evidence generated_at_utc ($($evGenUtc.ToString('o')))."
        }
        if (-not $coveredHoldSetCI.Add($hr.name)) {
            throw "Evidence pack '$Label' contains duplicate or case-colliding holdout_results entry '$($hr.name)'."
        }
        $null = $coveredHoldSet.Add($hr.name)
    }
    if ($null -ne $GateAHistRecord -and (Test-HasProp $GateAHistRecord.Record.decision 'holdout_workloads')) {
        foreach ($reqHold in $GateAHistRecord.Record.decision.holdout_workloads) {
            if (-not $coveredHoldSet.Contains([string]$reqHold)) {
                throw "Evidence missing Gate A mandated holdout workload '$reqHold' (in '$Label')."
            }
        }
    }

    if ($null -eq $Ev.benchmarks -or $Ev.benchmarks -is [string] -or $Ev.benchmarks -is [ValueType] -or $Ev.benchmarks -is [System.Array]) {
        throw "Evidence pack '$Label' benchmarks must be a JSON object."
    }
    foreach ($bk in @('micro_bench_json', 'app_bench_json')) {
        if (-not (Test-HasProp $Ev.benchmarks $bk)) {
            throw "Evidence pack '$Label' benchmarks missing '$bk'."
        }
        $bo = $Ev.benchmarks.$bk
        if ($null -eq $bo -or $bo -is [string] -or $bo -is [ValueType] -or $bo -is [System.Array]) {
            throw "Evidence pack '$Label' benchmark '$bk' must be a JSON object."
        }
        foreach ($bpProp in @('path', 'mtime_utc', 'sha256')) {
            if (-not (Test-HasProp $bo $bpProp)) { throw "Evidence pack '$Label' benchmark '$bk' missing '$bpProp'." }
        }
        if (-not (Test-NonEmptyString $bo.path) -or -not (Test-NonEmptyString $bo.mtime_utc) -or -not (Test-HexString $bo.sha256 64)) {
            throw "Evidence pack '$Label' benchmark '$bk' has invalid non-string path/mtime_utc or malformed sha256."
        }
        $bmt = Parse-UtcTimestamp $bo.mtime_utc
        if ($bmt -lt $gitCommitTimeUtc) {
            throw "Stale benchmark metadata '$bk' in '$Label': mtime_utc predates candidate commit."
        }
        if ($bmt -gt $evGenUtc) {
            throw "Future/post-publication benchmark metadata '$bk' in '$Label': mtime_utc ($($bmt.ToString('o'))) exceeds evidence generated_at_utc ($($evGenUtc.ToString('o')))."
        }
    }

    return [pscustomobject]@{
        CommitTimeUtc    = $gitCommitTimeUtc
        GeneratedAtUtc   = $evGenUtc
        AuthBasePriorSha = $authBasePriorSha
    }
}

# R3-B1, R3-B2, R4-B4 (P01), R6-B1 (R15) & R6-M2 (R11): Historical record integrity verifier with closed wrapper keyset & FULL static evidence snapshot schema validation!
function Verify-HistoricalReviewRecord {
    param(
        [string]$CheckoutRoot,
        [string]$ResolvedCycleDir,
        $Cycle,
        [string]$GateName,
        [int]$RoundNum,
        $VerifiedHistoryA = $null
    )
    $gLow = $GateName.ToLowerInvariant()
    $recPath = Join-Path $ResolvedCycleDir "reviews\gate-$gLow-round-$RoundNum.json"
    Assert-PhysicalPathInsideRoot -BaseRoot $CheckoutRoot -TargetPath $recPath -Label "Gate $GateName R$RoundNum record"
    if (-not (Test-Path -LiteralPath $recPath -PathType Leaf)) {
        throw "Historical Gate $GateName Round $RoundNum record missing: $recPath"
    }
    $recRawText = Get-Content -LiteralPath $recPath -Raw -Encoding UTF8
    $rec = Parse-JsonStrict -JsonText $recRawText -Label $recPath
    # R6-B1 (R15): Closed keyset on review wrapper AND provenance (no sibling/shadow keys allowed!)
    Assert-ExactClosedKeyset -Obj $rec -AllowedKeys @('schema_version', 'provenance', 'raw_response_file', 'raw_response_sha256', 'decision') -Label "historical review wrapper '$recPath'"
    if (-not (Test-ExactString $rec.schema_version '2.0.0')) {
        throw "Malformed historical review wrapper '$recPath': schema_version must be '2.0.0'."
    }
    Assert-ExactClosedKeyset -Obj $rec.provenance -AllowedKeys @('t3_task_id', 't3_child_thread_id', 't3_child_run_id', 'recorded_at_utc') -Label "historical review provenance '$recPath'"
    foreach ($pp in @('t3_task_id', 't3_child_thread_id', 't3_child_run_id', 'recorded_at_utc')) {
        if (-not (Test-NonEmptyString $rec.provenance.$pp)) {
            throw "Missing or non-string T3 provenance '$pp' in historical record '$recPath'."
        }
    }
    $expectedRawRel = "reviews/gate-$gLow-round-$RoundNum.raw.txt"
    if (-not (Test-NonEmptyString $rec.raw_response_file) -or -not (Test-ExactString ($rec.raw_response_file -replace '\\', '/') $expectedRawRel)) {
        throw "Unexpected raw_response_file '$($rec.raw_response_file)' in '$recPath' (expected '$expectedRawRel')."
    }
    if (-not (Test-HexString $rec.raw_response_sha256 64)) {
        throw "Malformed raw_response_sha256 in '$recPath'."
    }
    $rawFile = Join-Path $ResolvedCycleDir $expectedRawRel
    Assert-PhysicalPathInsideRoot -BaseRoot $CheckoutRoot -TargetPath $rawFile -Label "Gate $GateName R$RoundNum raw response"
    if (-not (Test-Path -LiteralPath $rawFile -PathType Leaf)) {
        throw "Preserved raw Astra response missing: $rawFile"
    }
    $rawBytes = [System.IO.File]::ReadAllBytes($rawFile)
    $liveRawHash = Get-BytesSha256 -Bytes $rawBytes
    if ($liveRawHash -ne $rec.raw_response_sha256.ToUpperInvariant()) {
        throw "Historical integrity mismatch: raw Astra response '$rawFile' was altered after recording."
    }
    $decodedRaw = Decode-Utf8PreservingBom -Bytes $rawBytes
    $extractedDecisionJson = Extract-SingleJsonBlock -RawText $decodedRaw
    $wrapperDecisionJson = [AetherFlywheelGuardV17]::ExtractPropertyRawJson($recRawText, 'decision')
    if (-not [AetherFlywheelGuardV17]::CanonicalEqual($extractedDecisionJson, $wrapperDecisionJson)) {
        throw "Decision tampering detected: preserved raw Astra response '$rawFile' disagrees with wrapper decision in '$recPath'."
    }

    # Exact integer round check (R3-M4)
    $exactRound = [AetherFlywheelGuardV17]::AssertExactIntAtPath($wrapperDecisionJson, @('round'))
    if ($exactRound -ne $RoundNum) {
        throw "Historical record '$recPath' round mismatch: expected $RoundNum, got $exactRound."
    }
    $dec = $rec.decision
    if (-not (Test-HasProp $dec 'schema_version') -or -not (Test-ExactString $dec.schema_version '2.0.0') -or
        -not (Test-HasProp $dec 'gate') -or -not (Test-ExactString $dec.gate $GateName) -or
        -not (Test-HasProp $dec 'cycle_id') -or -not (Test-ExactString $dec.cycle_id $Cycle.id) -or
        -not (Test-HasProp $dec 'reviewer_provider') -or -not (Test-ExactString $dec.reviewer_provider 'codex') -or
        -not (Test-HasProp $dec 'reviewer_model') -or -not (Test-ExactString $dec.reviewer_model 'gpt-6.3-astra') -or
        -not (Test-HasProp $dec 'reasoning_effort') -or -not (Test-ExactString $dec.reasoning_effort 'xhigh') -or
        -not (Test-HasProp $dec 'executive_summary') -or -not (Test-NonEmptyString $dec.executive_summary)) {
        throw "Historical record '$recPath' failed strict identity/model/schema verification."
    }
    if ($GateName -eq 'A' -and (-not (Test-HasProp $dec 'verdict') -or -not (Test-StringIn $dec.verdict @('APPROVE', 'REVISE', 'REJECT')))) {
        throw "Historical Gate A record '$recPath' has invalid verdict '$($dec.verdict)'."
    }
    if ($GateName -eq 'B' -and (-not (Test-HasProp $dec 'verdict') -or -not (Test-StringIn $dec.verdict @('APPROVE', 'CHANGES_REQUESTED', 'REJECT')))) {
        throw "Historical Gate B record '$recPath' has invalid verdict '$($dec.verdict)'."
    }

    # R7-M3 & R7-B4: Full static decision schema validation on EVERY historical Gate A & Gate B review (independent of current mutable logs/design)!
    $isHistReject = Test-ExactString $dec.verdict 'REJECT'
    if (-not $isHistReject) {
        if (-not (Test-HasProp $dec 'checkout_root') -or -not (Test-NonEmptyString $dec.checkout_root) -or -not (Test-SameNormalizedPath -PathA $dec.checkout_root -PathB $CheckoutRoot -VerifyExistingDirIdentity)) {
            throw "Historical record '$recPath' checkout_root '$($dec.checkout_root)' does not match target checkout '$CheckoutRoot'."
        }
        if (-not (Test-HasProp $dec 'base_sha') -or -not (Test-HexString $dec.base_sha 40) -or $dec.base_sha.ToLowerInvariant() -ne $Cycle.base_sha.ToLowerInvariant()) {
            throw "Historical record '$recPath' base_sha '$($dec.base_sha)' does not match frozen cycle base_sha '$($Cycle.base_sha)'."
        }
        if (-not (Test-HasProp $dec 'design_sha256') -or -not (Test-HexString $dec.design_sha256 64)) {
            throw "Historical record '$recPath' missing valid 64-hex design_sha256."
        }
    }
    if ($GateName -eq 'A') {
        if (-not (Test-HasProp $dec 'adversarial_tests') -or -not ($dec.adversarial_tests -is [System.Array])) {
            throw "Historical Gate A record '$recPath' missing required array 'adversarial_tests'."
        }
        if (-not (Test-HasProp $dec 'holdout_workloads') -or -not ($dec.holdout_workloads -is [System.Array])) {
            throw "Historical Gate A record '$recPath' missing required array 'holdout_workloads'."
        }
        $hAdvSet = New-Object 'System.Collections.Generic.HashSet[string]' ([System.StringComparer]::OrdinalIgnoreCase)
        foreach ($at in $dec.adversarial_tests) {
            if (-not (Test-NonEmptyString $at)) { throw "Historical Gate A record '$recPath' adversarial_tests contains empty/non-string entry." }
            if (-not $hAdvSet.Add($at)) { throw "Historical Gate A record '$recPath' adversarial_tests contains duplicate or case-colliding entry '$at'." }
        }
        $hHoldSet = New-Object 'System.Collections.Generic.HashSet[string]' ([System.StringComparer]::OrdinalIgnoreCase)
        foreach ($hw in $dec.holdout_workloads) {
            if (-not (Test-NonEmptyString $hw)) { throw "Historical Gate A record '$recPath' holdout_workloads contains empty/non-string entry." }
            if (-not $hHoldSet.Add($hw)) { throw "Historical Gate A record '$recPath' holdout_workloads contains duplicate or case-colliding entry '$hw'." }
        }
        if (Test-ExactString $dec.verdict 'APPROVE') {
            if ($hAdvSet.Count -lt 2) { throw "Historical Gate A APPROVE '$recPath' requires >= 2 distinct adversarial_tests." }
            if ($hHoldSet.Count -lt 1) { throw "Historical Gate A APPROVE '$recPath' requires >= 1 distinct holdout_workloads." }
        }
    } else {
        # R7-M3: Validate strict Gate B booleans & 6-axis numeric scorecard on ALL historical Gate B rounds (including CHANGES_REQUESTED & REJECT)!
        foreach ($boolField in @('promotion_cleared', 'legality_verified', 'holdouts_verified')) {
            if (-not (Test-HasProp $dec $boolField) -or -not ($dec.$boolField -is [bool])) {
                throw "Historical Gate B record '$recPath' missing strict boolean '$boolField'."
            }
        }
        if (-not (Test-HasProp $dec 'scorecard') -or $null -eq $dec.scorecard -or $dec.scorecard -is [bool] -or $dec.scorecard -is [string] -or $dec.scorecard -is [ValueType] -or $dec.scorecard -is [System.Array]) {
            throw "Historical Gate B record '$recPath' missing valid object 'scorecard'."
        }
        foreach ($ax in $CanonicalAxes) {
            if (-not (Test-HasProp $dec.scorecard $ax)) {
                throw "Historical Gate B record '$recPath' scorecard missing required axis '$ax'."
            }
            $sval = $dec.scorecard.$ax
            if ($sval -is [bool] -or $sval -is [string] -or -not ($sval -is [int] -or $sval -is [long] -or $sval -is [double] -or $sval -is [decimal])) {
                throw "Historical Gate B record '$recPath' scorecard axis '$ax' must be numeric."
            }
            $sdv = [double]$sval
            if ([double]::IsNaN($sdv) -or [double]::IsInfinity($sdv) -or $sdv -lt 0.0 -or $sdv -gt 10.0) {
                throw "Historical Gate B record '$recPath' scorecard axis '$ax' out of finite range [0, 10]."
            }
        }
        if ($dec.promotion_cleared -and (-not (Test-ExactString $dec.verdict 'APPROVE') -or -not $dec.legality_verified -or -not $dec.holdouts_verified)) {
            throw "Historical Gate B record '$recPath' has contradictory promotion_cleared=true."
        }
        if ((Test-ExactString $dec.verdict 'APPROVE') -and (-not $dec.promotion_cleared -or -not $dec.legality_verified -or -not $dec.holdouts_verified)) {
            throw "Historical Gate B record '$recPath' has contradictory APPROVE verdict."
        }
    }

    # R4-B4 (P01), R5-B1/M1/M6, R6-M2 (R11) & R7-M3: For non-REJECT Gate B rounds, verify physical containment from checkout root, bound Gate A design_sha256, FULL static evidence schema & exact Git diff!
    if ($GateName -eq 'B' -and -not $isHistReject) {
        $snapPath = Join-Path $ResolvedCycleDir "evidence\round-$RoundNum-evidence-pack.json"
        $snapPatchPath = Join-Path $ResolvedCycleDir "evidence\round-$RoundNum-candidate.patch"
        Assert-PhysicalPathInsideRoot -BaseRoot $CheckoutRoot -TargetPath $snapPath -Label "Gate B R$RoundNum evidence snapshot"
        Assert-PhysicalPathInsideRoot -BaseRoot $CheckoutRoot -TargetPath $snapPatchPath -Label "Gate B R$RoundNum patch snapshot"
        if (-not (Test-Path -LiteralPath $snapPath -PathType Leaf)) {
            throw "Missing immutable Gate B Round $RoundNum evidence snapshot: $snapPath"
        }
        if (-not (Test-Path -LiteralPath $snapPatchPath -PathType Leaf)) {
            throw "Missing immutable Gate B Round $RoundNum patch snapshot: $snapPatchPath"
        }
        if (-not (Test-HasProp $dec 'evidence_sha256') -or -not (Test-HexString $dec.evidence_sha256 64) -or
            -not (Test-HasProp $dec 'candidate_sha') -or -not (Test-HexString $dec.candidate_sha 40) -or
            -not (Test-HasProp $dec 'base_sha') -or -not (Test-HexString $dec.base_sha 40) -or
            -not (Test-HasProp $dec 'design_sha256') -or -not (Test-HexString $dec.design_sha256 64) -or
            -not (Test-HasProp $dec 'stage3_sha256') -or -not (Test-HexString $dec.stage3_sha256 64) -or
            -not (Test-HasProp $dec 'gate_a_record_sha256') -or -not (Test-HexString $dec.gate_a_record_sha256 64)) {
            throw "Historical Gate B Round $RoundNum missing valid candidate/design/evidence/stage3/gate_a hashes."
        }
        $histGaRound = [AetherFlywheelGuardV17]::AssertExactIntAtPath($wrapperDecisionJson, @('gate_a_round'))
        $boundGaHist = $null
        if ($null -ne $VerifiedHistoryA) {
            if ($histGaRound -lt 1 -or $histGaRound -gt $VerifiedHistoryA.MaxRound) {
                throw "Historical Gate B Round $RoundNum references out-of-range Gate A round $histGaRound."
            }
            $boundGaHist = $VerifiedHistoryA.Records[$histGaRound - 1]
            if (-not (Test-ExactString $boundGaHist.Record.decision.verdict 'APPROVE')) {
                throw "Historical Gate B Round $RoundNum references non-approved Gate A R$histGaRound."
            }
            if ($dec.gate_a_record_sha256.ToUpperInvariant() -ne $boundGaHist.RecordSha256) {
                throw "Historical Gate B Round $RoundNum gate_a_record_sha256 mismatch vs Gate A R$histGaRound."
            }
            # R7-M3: Historical Gate B design_sha256 MUST equal its bound Gate A design_sha256!
            if ($dec.design_sha256.ToUpperInvariant() -ne $boundGaHist.Record.decision.design_sha256.ToUpperInvariant()) {
                throw "Historical Gate B Round $RoundNum design_sha256 ($($dec.design_sha256)) disagrees with bound Gate A R$histGaRound design_sha256 ($($boundGaHist.Record.decision.design_sha256))."
            }
        }
        $snapSha = Get-FileSha256Strict -FilePath $snapPath
        if ($snapSha -ne $dec.evidence_sha256.ToUpperInvariant()) {
            throw "Snapshot mismatch: '$snapPath' SHA-256 ($snapSha) != Gate B Round $RoundNum evidence_sha256 ($($dec.evidence_sha256))."
        }
        $snapEvRaw = Get-Content -LiteralPath $snapPath -Raw -Encoding UTF8
        $snapEv = Parse-JsonStrict -JsonText $snapEvRaw -Label $snapPath
        $snapMeta = Assert-EvidencePackSchemaStatic -CheckoutRoot $CheckoutRoot -Cycle $Cycle -Ev $snapEv -EvRawJson $snapEvRaw -Label $snapPath -GateAHistRecord $boundGaHist -ExpectedDesignSha $dec.design_sha256 -ExpectedCandidateSha $dec.candidate_sha -ExpectedStage3Sha $dec.stage3_sha256
        $recRecordedUtc = Parse-UtcTimestamp $rec.provenance.recorded_at_utc
        if ($snapMeta.GeneratedAtUtc -gt $recRecordedUtc) {
            throw "Chronology violation: historical Gate B R$RoundNum evidence generated_at_utc ($($snapMeta.GeneratedAtUtc.ToString('o'))) postdates review authorization ($($recRecordedUtc.ToString('o')))."
        }
        $snapPatchSha = Get-FileSha256Strict -FilePath $snapPatchPath
        if ($snapPatchSha -ne $snapEv.patch_sha256.ToUpperInvariant()) {
            throw "Historical patch snapshot tampering detected: '$snapPatchPath' SHA-256 ($snapPatchSha) != snapshot evidence patch_sha256 ($($snapEv.patch_sha256))."
        }
        $tmpSnapCanon = Join-Path ([System.IO.Path]::GetTempPath()) ("aether_snap_diff_$PID.$([guid]::NewGuid().ToString('N')).patch")
        try {
            $null = Invoke-GitStrict -Root $CheckoutRoot -GitArgs @('diff', '--binary', "--output=$tmpSnapCanon", "$($dec.base_sha)..$($dec.candidate_sha)")
            $canonSnapSha = Get-FileSha256Strict -FilePath $tmpSnapCanon
            if ($snapPatchSha -ne $canonSnapSha) {
                throw "Historical patch snapshot '$snapPatchPath' ($snapPatchSha) != canonical Git diff $($dec.base_sha)..$($dec.candidate_sha) ($canonSnapSha)."
            }
        } finally {
            if (Test-Path -LiteralPath $tmpSnapCanon) { Remove-Item -LiteralPath $tmpSnapCanon -Force -ErrorAction SilentlyContinue }
        }
    }

    return [pscustomobject]@{
        Round           = $RoundNum
        RecordPath      = $recPath
        RecordSha256    = (Get-FileSha256Strict -FilePath $recPath)
        RawPath         = $rawFile
        Record          = $rec
        DecisionRawJson = $wrapperDecisionJson
        RecordedAtUtc   = (Parse-UtcTimestamp $rec.provenance.recorded_at_utc)
        HasObjected     = $false
    }
}

# R3-B1, R4-B2 & R6-m2 (R07): Independently enumerate contiguous persisted review history from disk & enforce FULL-severity finding identity + closures!
function Get-VerifiedReviewHistory {
    param([string]$CheckoutRoot, [string]$ResolvedCycleDir, $Cycle, [string]$GateName, $VerifiedHistoryA = $null)
    $revDir = Join-Path $ResolvedCycleDir 'reviews'
    $gLow = $GateName.ToLowerInvariant()
    $foundRounds = New-Object 'System.Collections.Generic.HashSet[int]'
    if (Test-Path -LiteralPath $revDir -PathType Container) {
        Assert-PhysicalPathInsideRoot -BaseRoot $CheckoutRoot -TargetPath $revDir -Label 'reviews directory'
        # R5-M4 (Q15) & R8-m1: Use -Force so Hidden files never evade detection, enforce canonical exact-case positive numerals without leading zeros, and reject duplicate (round, ext) artifacts!
        $seenArtifactKeys = New-Object 'System.Collections.Generic.HashSet[string]' ([System.StringComparer]::OrdinalIgnoreCase)
        $files = @(Get-ChildItem -LiteralPath $revDir -File -Force | Where-Object { $_.Name -like "gate-$gLow-round-*" })
        foreach ($f in $files) {
            Assert-PhysicalPathInsideRoot -BaseRoot $CheckoutRoot -TargetPath $f.FullName -Label "review file '$($f.Name)'"
            if ($f.Name -cmatch "^gate-$gLow-round-([1-9]\d*)\.(json|raw\.txt|md)$") {
                $rn = [int]$Matches[1]
                $ext = $Matches[2]
                if (-not $seenArtifactKeys.Add("$rn|$ext")) {
                    throw "Duplicate review artifact for Gate $GateName round $rn (.$ext): '$($f.Name)'."
                }
                $null = $foundRounds.Add($rn)
            } else {
                throw "Noncanonical/malformed review artifact in reviews/: '$($f.Name)'."
            }
        }
    }
    $maxR = 0
    foreach ($rn in $foundRounds) { if ($rn -gt $maxR) { $maxR = $rn } }

    $records = New-Object System.Collections.Generic.List[object]
    $openSet = New-Object 'System.Collections.Generic.HashSet[string]' ([System.StringComparer]::Ordinal)
    # R6-m2 (R07): Track canonical exact-case finding ID across ALL 4 severities & OPEN/CLOSED statuses separately from open blocking findings!
    $canonicalIdByCI = New-Object 'System.Collections.Generic.Dictionary[string,string]' ([System.StringComparer]::OrdinalIgnoreCase)

    for ($r = 1; $r -le $maxR; $r++) {
        if (-not $foundRounds.Contains($r)) {
            throw "Non-contiguous Gate $GateName review history: round $r is missing while round $maxR exists."
        }
        $hist = Verify-HistoricalReviewRecord -CheckoutRoot $CheckoutRoot -ResolvedCycleDir $ResolvedCycleDir -Cycle $Cycle -GateName $GateName -RoundNum $r -VerifiedHistoryA $VerifiedHistoryA
        $dec = $hist.Record.decision

        $roundSeenCI = New-Object 'System.Collections.Generic.HashSet[string]' ([System.StringComparer]::OrdinalIgnoreCase)
        $openB = @(Assert-FindingsArray -ParentObj $dec -FieldName 'blockers' -ExpectedSeverity 'Blocker' -SeenIdsCI $roundSeenCI)
        $openM = @(Assert-FindingsArray -ParentObj $dec -FieldName 'majors' -ExpectedSeverity 'Major' -SeenIdsCI $roundSeenCI)
        $null = Assert-FindingsArray -ParentObj $dec -FieldName 'minors' -ExpectedSeverity 'Minor' -SeenIdsCI $roundSeenCI
        $null = Assert-FindingsArray -ParentObj $dec -FieldName 'suggestions' -ExpectedSeverity 'Suggestion' -SeenIdsCI $roundSeenCI

        foreach ($fid in @(Get-AllFindingIds -Decision $dec)) {
            if ($canonicalIdByCI.ContainsKey($fid)) {
                if (-not (Test-ExactString $canonicalIdByCI[$fid] $fid)) {
                    throw "Case-colliding finding ID '$fid' conflicts with historical finding '$($canonicalIdByCI[$fid])' across Gate $GateName rounds."
                }
            } else {
                $canonicalIdByCI[$fid] = $fid
            }
        }

        $clRes = Apply-RoundClosuresStrict -Decision $dec -GateName $GateName -RoundNum $r -OpenBlockerIds $openB -OpenMajorIds $openM -OpenInheritedSet $openSet -MutateInheritedSet
        if ((Test-ExactString $dec.verdict 'APPROVE') -and ($openB.Count -gt 0 -or $openM.Count -gt 0 -or $clRes.UnresolvedInherited -gt 0)) {
            throw "Historical Gate $GateName Round $r has contradictory APPROVE with open/unresolved findings (blockers=$($openB.Count), majors=$($openM.Count), unresolved=$($clRes.UnresolvedInherited))."
        }
        $hist.HasObjected = $clRes.HasObjected
        $records.Add($hist)
    }

    return [pscustomobject]@{
        MaxRound        = $maxR
        Records         = $records.ToArray()
        OpenInherited   = $openSet
        CanonicalIdByCI = $canonicalIdByCI
    }
}

# R3-B1, R4-B1, R6-B7 (R04), R6-B8 (R13), R6-M5 (R17): Master ledger + full chronological state-machine replay + durable promotion-attempts & disjoint receipt check!
function Assert-FullCycleIntegrity {
    param(
        [string]$CheckoutRoot,
        [string]$ResolvedCycleDir,
        $State,
        $Cycle,
        [switch]$CheckLiveBranch,
        [switch]$AllowReconcileFailedPromotion,
        [switch]$AllowActiveInProgressPromotion
    )
    Assert-CrossLedgerConsistency -State $State -Cycle $Cycle -CheckoutRoot $CheckoutRoot -CheckLiveBranch:$CheckLiveBranch

    # R9-B5: Always re-derive rollback anchor from committed base_sha:bin/aether.exe so coordinated dual-ledger edits can NEVER replace prior_binary_sha256!
    $authBasePriorSha = Assert-PriorBinaryPreserved -CheckoutRoot $CheckoutRoot -CommitSha $Cycle.base_sha
    if ($Cycle.prior_binary_sha256.ToUpperInvariant() -ne $authBasePriorSha -or $State.active_cycle.prior_binary_sha256.ToUpperInvariant() -ne $authBasePriorSha) {
        throw "Rollback anchor tampering detected: ledger prior_binary_sha256 (cycle=$($Cycle.prior_binary_sha256), state=$($State.active_cycle.prior_binary_sha256)) disagrees with authoritative base_sha ($($Cycle.base_sha):bin/aether.exe) SHA-256 ($authBasePriorSha)."
    }

    $histA = Get-VerifiedReviewHistory -CheckoutRoot $CheckoutRoot -ResolvedCycleDir $ResolvedCycleDir -Cycle $Cycle -GateName 'A'
    $histB = Get-VerifiedReviewHistory -CheckoutRoot $CheckoutRoot -ResolvedCycleDir $ResolvedCycleDir -Cycle $Cycle -GateName 'B' -VerifiedHistoryA $histA

    if ([long]$Cycle.gate_a_round -ne $histA.MaxRound) {
        throw "History mismatch: Gate A persisted rounds ($($histA.MaxRound)) != ledger gate_a_round ($($Cycle.gate_a_round)). Possible ledger rollback/tampering."
    }
    if ([long]$Cycle.gate_b_round -ne $histB.MaxRound) {
        throw "History mismatch: Gate B persisted rounds ($($histB.MaxRound)) != ledger gate_b_round ($($Cycle.gate_b_round)). Possible ledger rollback/tampering."
    }

    $expectedGaV = if ($histA.MaxRound -eq 0) { 'PENDING' } else { [string]$histA.Records[$histA.MaxRound - 1].Record.decision.verdict }
    $expectedGbV = if ($histB.MaxRound -eq 0) { 'PENDING' } else { [string]$histB.Records[$histB.MaxRound - 1].Record.decision.verdict }

    if (-not (Test-ExactString $Cycle.gate_a_verdict $expectedGaV)) {
        throw "History mismatch: ledger gate_a_verdict ('$($Cycle.gate_a_verdict)') != persisted Gate A R$($histA.MaxRound) verdict ('$expectedGaV')."
    }
    if (-not (Test-ExactString $Cycle.gate_b_verdict $expectedGbV)) {
        throw "History mismatch: ledger gate_b_verdict ('$($Cycle.gate_b_verdict)') != persisted Gate B R$($histB.MaxRound) verdict ('$expectedGbV')."
    }

    # R5-B6 (Q13): Enforce unique T3 task/thread/run provenance across ALL persisted Gate A & Gate B rounds in this cycle!
    $seenTaskIds = New-Object 'System.Collections.Generic.HashSet[string]' ([System.StringComparer]::Ordinal)
    $seenThreadIds = New-Object 'System.Collections.Generic.HashSet[string]' ([System.StringComparer]::Ordinal)
    $seenRunIds = New-Object 'System.Collections.Generic.HashSet[string]' ([System.StringComparer]::Ordinal)
    foreach ($hr in (@($histA.Records) + @($histB.Records))) {
        $pv = $hr.Record.provenance
        $lbl = "Gate $($hr.Record.decision.gate) R$($hr.Round)"
        if (-not $seenTaskIds.Add([string]$pv.t3_task_id)) {
            throw "Duplicate T3 provenance detected: t3_task_id '$($pv.t3_task_id)' reused by $lbl (each review/re-review must use a fresh delegate_task)."
        }
        if (-not $seenThreadIds.Add([string]$pv.t3_child_thread_id)) {
            throw "Duplicate T3 provenance detected: t3_child_thread_id '$($pv.t3_child_thread_id)' reused by $lbl (each review/re-review must use a fresh delegate_task)."
        }
        if (-not $seenRunIds.Add([string]$pv.t3_child_run_id)) {
            throw "Duplicate T3 provenance detected: t3_child_run_id '$($pv.t3_child_run_id)' reused by $lbl (each review/re-review must use a fresh delegate_task)."
        }
    }

    # R8-m1 & R9-m1: Reject noncanonical, duplicate, AND orphan evidence round snapshot filenames (only non-REJECT Gate B rounds may own snapshots!)
    $expectedSnapRounds = New-Object 'System.Collections.Generic.HashSet[int]'
    foreach ($hrB in $histB.Records) {
        if (-not (Test-ExactString $hrB.Record.decision.verdict 'REJECT')) {
            $null = $expectedSnapRounds.Add([int]$hrB.Round)
        }
    }
    $evDirCheck = Join-Path $ResolvedCycleDir 'evidence'
    if (Test-Path -LiteralPath $evDirCheck -PathType Container) {
        Assert-PhysicalPathInsideRoot -BaseRoot $CheckoutRoot -TargetPath $evDirCheck -Label 'evidence directory'
        $seenSnapKeys = New-Object 'System.Collections.Generic.HashSet[string]' ([System.StringComparer]::OrdinalIgnoreCase)
        $snapFiles = @(Get-ChildItem -LiteralPath $evDirCheck -File -Force | Where-Object { $_.Name -like 'round-*' })
        foreach ($sf in $snapFiles) {
            Assert-PhysicalPathInsideRoot -BaseRoot $CheckoutRoot -TargetPath $sf.FullName -Label "evidence snapshot '$($sf.Name)'"
            if ($sf.Name -cmatch '^round-([1-9]\d*)-(evidence-pack\.json|candidate\.patch)$') {
                $snapRnd = [int]$Matches[1]
                if (-not $expectedSnapRounds.Contains($snapRnd)) {
                    throw "Orphan Gate B evidence snapshot artifact in evidence/: '$($sf.Name)' (round $snapRnd has no snapshot-bearing non-REJECT Gate B review)."
                }
                if (-not $seenSnapKeys.Add("$snapRnd|$($Matches[2])")) {
                    throw "Duplicate Gate B evidence snapshot artifact for round ${snapRnd}: '$($sf.Name)'."
                }
            } else {
                throw "Noncanonical/malformed Gate B evidence snapshot artifact in evidence/: '$($sf.Name)'."
            }
        }
    }

    # R6-B7 (R04) & R6-B8 (R13): Load & strictly validate durable promotion-attempts.json bound to exact Gate B rounds!
    $attempts = @(Read-PromotionAttemptsStrict -CheckoutRoot $CheckoutRoot -ResolvedCycleDir $ResolvedCycleDir -Cycle $Cycle)
    $attemptByGbRound = @{}
    foreach ($att in $attempts) {
        $attGb = [long]$att.gate_b_round
        if ($attGb -lt 1 -or $attGb -gt $histB.MaxRound) {
            throw "Malformed promotion-attempts.json: attempt #$($att.attempt_id) references out-of-range Gate B round $attGb (max=$($histB.MaxRound))."
        }
        $gbRef = $histB.Records[$attGb - 1]
        if (-not (Test-ExactString $gbRef.Record.decision.verdict 'APPROVE')) {
            throw "Malformed promotion-attempts.json: attempt #$($att.attempt_id) binds to non-approved Gate B R$attGb ($($gbRef.Record.decision.verdict))."
        }
        if ($att.gate_b_record_sha256.ToUpperInvariant() -ne $gbRef.RecordSha256) {
            throw "Malformed promotion-attempts.json: attempt #$($att.attempt_id) gate_b_record_sha256 mismatch vs Gate B R$attGb."
        }
        if ($att.candidate_sha.ToLowerInvariant() -ne $gbRef.Record.decision.candidate_sha.ToLowerInvariant() -or
            $att.attempted_sha256.ToUpperInvariant() -ne $gbRef.Record.decision.stage3_sha256.ToUpperInvariant()) {
            throw "Malformed promotion-attempts.json: attempt #$($att.attempt_id) candidate/stage3 hash disagrees with Gate B R$attGb."
        }
        $attStartTs = Parse-UtcTimestamp $att.started_at_utc
        if ($attStartTs -lt $gbRef.RecordedAtUtc) {
            throw "Chronology violation: promotion attempt #$($att.attempt_id) started_at_utc ($($attStartTs.ToString('o'))) predates Gate B R$attGb ($($gbRef.RecordedAtUtc.ToString('o')))."
        }
        $attemptByGbRound[$attGb] = $att
    }

    # Check promotion-result.json containment from checkout root, disjoint schema & binding to latest durable attempt BEFORE replay consumes recoveries (R6-B8 / R13, R6-M5 / R17, R7-M1, R7-M2, R7-M4, R8-M1)!
    Assert-PhysicalPathInsideRoot -BaseRoot $CheckoutRoot -TargetPath $ResolvedCycleDir -Label 'cycle directory'
    $promoDirPath = Join-Path $ResolvedCycleDir 'promotion'
    if (Test-Path -LiteralPath $promoDirPath) {
        Assert-PhysicalPathInsideRoot -BaseRoot $CheckoutRoot -TargetPath $promoDirPath -Label 'promotion directory'
    }
    $promoPath = Join-Path $promoDirPath 'promotion-result.json'
    $promo = $null
    $promoRaw = $null
    $promoTime = $null
    $interruptedPreSwapReceipt = $false
    $interruptedPrevAttemptId = [long]0
    if (Test-Path -LiteralPath $promoPath -PathType Container) {
        throw "Corrupt promotion receipt path: '$promoPath' is a directory, not a file."
    }
    if (Test-Path -LiteralPath $promoPath -PathType Leaf) {
        Assert-PhysicalPathInsideRoot -BaseRoot $CheckoutRoot -TargetPath $promoPath -Label 'promotion-result.json'
        $promoRaw = Get-Content -LiteralPath $promoPath -Raw -Encoding UTF8
        $promo = Parse-JsonStrict -JsonText $promoRaw -Label $promoPath
        if ($attempts.Count -lt 1) {
            throw "Corrupt promotion state: promotion-result.json exists without a matching durable entry in promotion-attempts.json."
        }
        $latestAttForReceipt = $attempts[$attempts.Count - 1]
        $prevAttCandidate = if ($attempts.Count -ge 2) { $attempts[$attempts.Count - 2] } else { $null }
        $isPreSwapPair = $AllowReconcileFailedPromotion -and
                         ($null -ne $prevAttCandidate) -and
                         (Test-ExactString $latestAttForReceipt.outcome 'IN_PROGRESS') -and
                         (Test-StringIn $prevAttCandidate.outcome @('FAILED_RESTORED', 'FAILED_RESTORED_RECEIPT_UNPERSISTED')) -and
                         (Test-HasProp $promo 'status') -and (Test-ExactString $promo.status 'FAILED_RESTORED') -and
                         (Test-HasProp $promo 'attempt_id') -and (Test-StrictInt $promo.attempt_id) -and ([long]$promo.attempt_id -eq [long]$prevAttCandidate.attempt_id) -and
                         (Test-HasProp $promo 'gate_b_round') -and (Test-StrictInt $promo.gate_b_round) -and ([long]$promo.gate_b_round -eq [long]$prevAttCandidate.gate_b_round)
        if ($isPreSwapPair) {
            # R8-M1: Fresh-process crash between writing Attempt K IN_PROGRESS and replacing Attempt K-1 FAILED_RESTORED receipt — validate Attempt K-1 receipt with FULL strict identity checks!
            $gbForPrevReceipt = $histB.Records[[long]$prevAttCandidate.gate_b_round - 1]
            $promoTime = Assert-PromotionReceiptDisjointStrict -Promo $promo -PromoRawJson $promoRaw -Cycle $Cycle -GbHistRecord $gbForPrevReceipt -Attempt $prevAttCandidate
            $interruptedPreSwapReceipt = $true
            $interruptedPrevAttemptId = [long]$prevAttCandidate.attempt_id
        } else {
            $gbForReceipt = $histB.Records[[long]$latestAttForReceipt.gate_b_round - 1]
            $promoTime = Assert-PromotionReceiptDisjointStrict -Promo $promo -PromoRawJson $promoRaw -Cycle $Cycle -GbHistRecord $gbForReceipt -Attempt $latestAttForReceipt
            # R7-M4 & R7-M1: Strict exact-case ordinal status agreement; allow verified partial rollback pair ONLY for human recover reconciliation!
            $attOut = [string]$latestAttForReceipt.outcome
            $pSt = [string]$promo.status
            $exactMatch = (Test-ExactString $attOut $pSt) -or ((Test-ExactString $attOut 'FAILED_RESTORED_RECEIPT_UNPERSISTED') -and (Test-ExactString $pSt 'FAILED_RESTORED'))
            $isRecoverablePartialRollback = $AllowReconcileFailedPromotion -and (
                ((Test-ExactString $attOut 'FAILED_RESTORED_RECEIPT_UNPERSISTED') -and (Test-ExactString $pSt 'IN_PROGRESS')) -or
                ((Test-ExactString $attOut 'IN_PROGRESS') -and (Test-ExactString $pSt 'FAILED_RESTORED'))
            )
            if (-not $exactMatch -and -not $isRecoverablePartialRollback) {
                throw "Promotion state mismatch: promotion-result.json status '$pSt' disagrees with durable attempt #$($latestAttForReceipt.attempt_id) outcome '$attOut'."
            }
        }
    } elseif ($AllowReconcileFailedPromotion -and $attempts.Count -eq 1 -and (Test-ExactString $attempts[0].outcome 'IN_PROGRESS') -and (Test-ExactString $Cycle.phase 'phase-6-ready-for-promotion')) {
        # R9-M1: Attempt-1 pre-swap crash window (journal persisted IN_PROGRESS + prior backup created, process exited before writing first promotion-result.json)
        $interruptedPreSwapReceipt = $true
    }

    # R4-B1 (P29): Validate EVERY recovery entry counter against actual persisted round counts!
    $recLog = @(Read-RecoveryLogStrict -CheckoutRoot $CheckoutRoot -ResolvedCycleDir $ResolvedCycleDir)
    foreach ($re in $recLog) {
        if ([long]$re.gate_a_round_at_recovery -gt $histA.MaxRound -or [long]$re.gate_b_round_at_recovery -gt $histB.MaxRound) {
            throw "Malformed recovery-log.json: recovery counters (gate_a=$($re.gate_a_round_at_recovery), gate_b=$($re.gate_b_round_at_recovery)) exceed persisted review history (A=$($histA.MaxRound), B=$($histB.MaxRound))."
        }
    }

    # R4-B1 (P06), R5-M4 (Q07) & R6-B8 (R13): Replay complete legal phase, round-budget, exact round-bound promotion-attempt recovery & monotonic chronology!
    $simPhase = 'phase-1-neon-design'
    $simGa = 0
    $simGb = 0
    $simGaMax = 2
    $simGbMax = 3
    $recIdx = 0
    $lastGaVerdict = 'PENDING'
    $lastEventTs = Parse-UtcTimestamp $Cycle.created_at_utc
    $consumedAttemptIds = New-Object 'System.Collections.Generic.HashSet[long]'
    $guardSteps = 0

    while ($simGa -lt $histA.MaxRound -or $simGb -lt $histB.MaxRound -or $recIdx -lt $recLog.Count) {
        $guardSteps++
        if ($guardSteps -gt 1000) { throw "State-machine replay exceeded maximum step limit." }

        if ($recIdx -lt $recLog.Count -and [long]$recLog[$recIdx].gate_a_round_at_recovery -eq $simGa -and [long]$recLog[$recIdx].gate_b_round_at_recovery -eq $simGb) {
            $re = $recLog[$recIdx]
            $reTs = Parse-UtcTimestamp $re.timestamp_utc
            if ($reTs -lt $lastEventTs) {
                throw "Chronology violation at recovery entry [$recIdx]: recovery timestamp ($($reTs.ToString('o'))) predates preceding cycle/review event ($($lastEventTs.ToString('o')))."
            }
            if ((Test-ExactString $simPhase 'escalated-to-user') -and (Test-ExactString $re.from_phase 'escalated-to-user')) {
                # Valid escalation recovery — NEVER consumes any promotion attempt!
            } elseif ((Test-ExactString $simPhase 'phase-6-ready-for-promotion') -and (Test-ExactString $re.from_phase 'promotion-failed-restored')) {
                # R6-B8 (R13): Must match an unconsumed failed/interrupted promotion attempt bound to THIS exact Gate B round ($simGb)!
                if (-not $attemptByGbRound.ContainsKey([long]$simGb)) {
                    throw "Illegal persisted recovery transition at entry [$recIdx]: promotion-failed-restored recovery at Gate B R$simGb has no matching durable promotion attempt."
                }
                $mAtt = $attemptByGbRound[[long]$simGb]
                if ($consumedAttemptIds.Contains([long]$mAtt.attempt_id)) {
                    throw "Illegal persisted recovery transition at entry [$recIdx]: promotion attempt #$($mAtt.attempt_id) (Gate B R$simGb) was already recovered."
                }
                if (-not (Test-StringIn $mAtt.outcome @('FAILED_RESTORED', 'FAILED_RESTORED_RECEIPT_UNPERSISTED'))) {
                    throw "Illegal persisted recovery transition at entry [$recIdx]: promotion attempt #$($mAtt.attempt_id) outcome '$($mAtt.outcome)' is not finalized/recoverable (expected FAILED_RESTORED)."
                }
                $mAttStartTs = Parse-UtcTimestamp $mAtt.started_at_utc
                if ($reTs -lt $mAttStartTs) {
                    throw "Chronology violation at recovery entry [$recIdx]: recovery timestamp ($($reTs.ToString('o'))) predates promotion attempt #$($mAtt.attempt_id) ($($mAttStartTs.ToString('o')))."
                }
                if ((Test-HasProp $mAtt 'finished_at_utc')) {
                    $mAttFinTs = Parse-UtcTimestamp $mAtt.finished_at_utc
                    if ($reTs -lt $mAttFinTs) {
                        throw "Chronology violation at recovery entry [$recIdx]: recovery timestamp ($($reTs.ToString('o'))) predates promotion attempt #$($mAtt.attempt_id) finish ($($mAttFinTs.ToString('o')))."
                    }
                }
                if ($null -ne $promo -and [long]$promo.attempt_id -eq [long]$mAtt.attempt_id -and $reTs -lt $promoTime) {
                    throw "Chronology violation at recovery entry [$recIdx]: recovery timestamp ($($reTs.ToString('o'))) predates promotion receipt ($($promoTime.ToString('o')))."
                }
                $null = $consumedAttemptIds.Add([long]$mAtt.attempt_id)
            } else {
                throw "Illegal persisted recovery transition at entry [$recIdx]: from_phase='$($re.from_phase)' invalid from replayed phase '$simPhase'."
            }
            if ((Test-ExactString $re.recovery_action 'reopen-rework') -and ($simGa -lt 1 -or -not (Test-ExactString $lastGaVerdict 'APPROVE'))) {
                throw "Illegal persisted recovery transition at entry [$recIdx]: reopen-rework without approved Gate A."
            }
            if (Test-ExactString $re.recovery_action 'reopen-design') {
                $simGaMax += 1
                if ($simGb -ge $simGbMax) { $simGbMax = $simGb + 1 }
            } elseif (Test-ExactString $re.recovery_action 'reopen-rework') {
                if ($simGb -ge $simGbMax) { $simGbMax = $simGb + 1 }
            }
            $simPhase = $re.to_phase
            $lastEventTs = $reTs
            $recIdx++
            continue
        }

        if ((Test-StringIn $simPhase @('phase-1-neon-design', 'phase-1-neon-design-revision')) -and $simGa -lt $histA.MaxRound) {
            $nextGa = $simGa + 1
            if ($nextGa -gt $simGaMax) {
                throw "Illegal persisted Gate A R${nextGa}: exceeds authorized gate_a_max_rounds ($simGaMax) without recovery."
            }
            $hrA = $histA.Records[$nextGa - 1]
            if ($hrA.RecordedAtUtc -lt $lastEventTs) {
                throw "Chronology violation at Gate A R${nextGa}: recorded_at_utc ($($hrA.RecordedAtUtc.ToString('o'))) predates preceding event ($($lastEventTs.ToString('o')))."
            }
            $vA = $hrA.Record.decision.verdict
            $simGa = $nextGa
            $lastGaVerdict = $vA
            $lastEventTs = $hrA.RecordedAtUtc
            if ($hrA.HasObjected -or (Test-ExactString $vA 'REJECT')) {
                $simPhase = 'escalated-to-user'
            } elseif (Test-ExactString $vA 'APPROVE') {
                $simPhase = 'phase-3-neon-implementation'
            } elseif ((Test-ExactString $vA 'REVISE') -and $simGa -lt $simGaMax) {
                $simPhase = 'phase-1-neon-design-revision'
            } else {
                $simPhase = 'escalated-to-user'
            }
            continue
        }

        if ((Test-StringIn $simPhase @('phase-3-neon-implementation', 'phase-5-neon-rework')) -and $simGb -lt $histB.MaxRound) {
            $nextGb = $simGb + 1
            if ($nextGb -gt $simGbMax) {
                throw "Illegal persisted Gate B R${nextGb}: exceeds authorized gate_b_max_rounds ($simGbMax) without recovery."
            }
            $hrB = $histB.Records[$nextGb - 1]
            if ($hrB.RecordedAtUtc -lt $lastEventTs) {
                throw "Chronology violation at Gate B R${nextGb}: recorded_at_utc ($($hrB.RecordedAtUtc.ToString('o'))) predates preceding event ($($lastEventTs.ToString('o')))."
            }
            $vB = $hrB.Record.decision.verdict
            # R7-M3: Historical non-REJECT Gate B round MUST bind to the exact Gate A round active at this replay event ($simGa)!
            if (-not (Test-ExactString $vB 'REJECT')) {
                $histBGaR = [AetherFlywheelGuardV17]::AssertExactIntAtPath($hrB.DecisionRawJson, @('gate_a_round'))
                if ($histBGaR -ne $simGa) {
                    throw "Historical Gate B R${nextGb} references gate_a_round=$histBGaR, but active Gate A round at that replay event was R${simGa}."
                }
                if ($simGa -lt 1 -or $hrB.Record.decision.gate_a_record_sha256.ToUpperInvariant() -ne $histA.Records[$simGa - 1].RecordSha256) {
                    throw "Historical Gate B R${nextGb} gate_a_record_sha256 disagrees with active Gate A R${simGa}."
                }
            }
            $simGb = $nextGb
            $lastEventTs = $hrB.RecordedAtUtc
            if ($hrB.HasObjected -or (Test-ExactString $vB 'REJECT')) {
                $simPhase = 'escalated-to-user'
            } elseif (Test-ExactString $vB 'APPROVE') {
                $simPhase = 'phase-6-ready-for-promotion'
            } elseif ((Test-ExactString $vB 'CHANGES_REQUESTED') -and $simGb -lt $simGbMax) {
                $simPhase = 'phase-5-neon-rework'
            } else {
                $simPhase = 'escalated-to-user'
            }
            continue
        }

        throw "Illegal persisted state sequence: cannot advance from replayed phase '$simPhase' (simGa=$simGa/$($histA.MaxRound), simGb=$simGb/$($histB.MaxRound), recIdx=$recIdx/$($recLog.Count)). Possible unauthorized ledger phase edit."
    }

    if ([long]$Cycle.gate_a_max_rounds -ne $simGaMax -or [long]$Cycle.gate_b_max_rounds -ne $simGbMax) {
        throw "Ledger budget tampering detected: cycle max rounds (A=$($Cycle.gate_a_max_rounds), B=$($Cycle.gate_b_max_rounds)) != replayed authorized budgets (A=$simGaMax, B=$simGbMax)."
    }

    # Apply durable promotion-attempts.json + promotion-result.json after replay (R6-B7 / R04, R6-B8 / R13, R6-M5 / R17)!
    $pendingFailedAttempt = $null
    $pendingFailedPromoRec = $null
    $pendingFailedPromoRaw = $null
    if ($attempts.Count -gt 0) {
        for ($ai = 0; $ai -lt ($attempts.Count - 1); $ai++) {
            $priorAtt = $attempts[$ai]
            if (-not $consumedAttemptIds.Contains([long]$priorAtt.attempt_id)) {
                throw "Corrupt promotion history: earlier attempt #$($priorAtt.attempt_id) (Gate B R$($priorAtt.gate_b_round)) was never resolved by a matching promotion-failed-restored recovery."
            }
        }
        if ($interruptedPreSwapReceipt -and $interruptedPrevAttemptId -gt 0 -and -not $consumedAttemptIds.Contains($interruptedPrevAttemptId)) {
            throw "Corrupt pre-swap recovery state: previous attempt #$interruptedPrevAttemptId receipt is still unrecovered."
        }
        $lastAtt = $attempts[$attempts.Count - 1]
        $lastAttStartTs = Parse-UtcTimestamp $lastAtt.started_at_utc
        if ($lastAttStartTs -gt $lastEventTs) { $lastEventTs = $lastAttStartTs }
        if ((Test-HasProp $lastAtt 'finished_at_utc')) {
            $lastAttFinTs = Parse-UtcTimestamp $lastAtt.finished_at_utc
            if ($lastAttFinTs -gt $lastEventTs) { $lastEventTs = $lastAttFinTs }
        }
        if ($null -ne $promoTime -and $promoTime -gt $lastEventTs) { $lastEventTs = $promoTime }

        if (-not $consumedAttemptIds.Contains([long]$lastAtt.attempt_id)) {
            if ([long]$lastAtt.gate_b_round -ne $histB.MaxRound) {
                throw "History mismatch: unrecovered promotion attempt #$($lastAtt.attempt_id) belongs to Gate B R$($lastAtt.gate_b_round) while latest Gate B is R$($histB.MaxRound)."
            }
            if (-not (Test-ExactString $simPhase 'phase-6-ready-for-promotion')) {
                throw "History mismatch: active promotion attempt #$($lastAtt.attempt_id) ($($lastAtt.outcome)) exists while replayed phase is '$simPhase'."
            }
            if (Test-ExactString $lastAtt.outcome 'PROMOTED') {
                if ($null -eq $promo -or -not (Test-ExactString $promo.status 'PROMOTED')) {
                    throw "Corrupt promotion state: attempt #$($lastAtt.attempt_id) recorded PROMOTED without a matching PROMOTED receipt."
                }
                $simPhase = 'promoted-awaiting-user-merge'
            } elseif (Test-ExactString $lastAtt.outcome 'FAILED_RESTORE_CORRUPT') {
                $simPhase = 'promotion-restore-corrupt'
            } elseif (Test-StringIn $lastAtt.outcome @('FAILED_RESTORED', 'FAILED_RESTORED_RECEIPT_UNPERSISTED', 'IN_PROGRESS')) {
                if ($AllowActiveInProgressPromotion -and (Test-ExactString $lastAtt.outcome 'IN_PROGRESS') -and $null -ne $promo -and (Test-ExactString $promo.status 'IN_PROGRESS')) {
                    $pendingFailedAttempt = $lastAtt
                    $pendingFailedPromoRec = $promo
                    $pendingFailedPromoRaw = $promoRaw
                } else {
                    $pendingFailedAttempt = $lastAtt
                    $pendingFailedPromoRec = $promo
                    $pendingFailedPromoRaw = $promoRaw
                    $simPhase = 'promotion-failed-restored'
                }
            } else {
                # R7-M4: Always fail closed on any unhandled or non-canonical attempt outcome!
                throw "Corrupt promotion state: unhandled attempt #$($lastAtt.attempt_id) outcome '$($lastAtt.outcome)'."
            }
        }
    }

    $phaseMatches = Test-ExactString $Cycle.phase $simPhase
    # R4-M1 (P04), R5-M2 (Q05) & R6-B7 (R04): Allow recover to reconcile a durable failed/interrupted promotion attempt when ledgers stayed at phase-6-ready-for-promotion
    if (-not $phaseMatches -and $AllowReconcileFailedPromotion -and $null -ne $pendingFailedAttempt -and (Test-ExactString $Cycle.phase 'phase-6-ready-for-promotion')) {
        $phaseMatches = $true
    }
    if (-not $phaseMatches) {
        throw "History phase mismatch: ledger phase '$($Cycle.phase)' != replayed authoritative phase '$simPhase'. Possible ledger tampering or unsynchronized promotion failure."
    }

    return [pscustomobject]@{
        HistoryA              = $histA
        HistoryB              = $histB
        ReplayedPhase         = $simPhase
        PromotionAttempts     = $attempts
        PendingFailedAttempt  = $pendingFailedAttempt
        PendingFailedPromoRec = $pendingFailedPromoRec
        PendingFailedPromoRaw = $pendingFailedPromoRaw
        IsPreSwapInterrupted  = $interruptedPreSwapReceipt
        LastEventTs           = $lastEventTs
    }
}

# R3-B3, R3-B4, R5-B1 (Q01), R5-M6 (Q12), R6-M1 (R14), R6-M2 (R11) & R6-M3 (R12): Shared live evidence validator!
function Test-EvidencePackStrict {
    param(
        [string]$CheckoutRoot,
        $Cycle,
        [string]$ResolvedCycleDir,
        [string]$EvidencePath,
        $GateAHistRecord,
        [string]$ExplicitPatchPath = ''
    )
    if (-not (Test-Path -LiteralPath $EvidencePath -PathType Leaf)) {
        throw "Evidence pack missing: $EvidencePath"
    }
    if ([string]::IsNullOrWhiteSpace($ExplicitPatchPath)) {
        Assert-PhysicalPathInsideRoot -BaseRoot $CheckoutRoot -TargetPath $EvidencePath -Label 'evidence-pack.json'
    }
    $rawEv = Get-Content -LiteralPath $EvidencePath -Raw -Encoding UTF8
    $ev = Parse-JsonStrict -JsonText $rawEv -Label $EvidencePath

    $designFile = Join-Path $ResolvedCycleDir '01-design-neon.md'
    Assert-PhysicalPathInsideRoot -BaseRoot $CheckoutRoot -TargetPath $designFile -Label '01-design-neon.md'
    $liveDesignHash = Get-FileSha256Strict -FilePath $designFile

    $evMeta = Assert-EvidencePackSchemaStatic -CheckoutRoot $CheckoutRoot -Cycle $Cycle -Ev $ev -EvRawJson $rawEv -Label $EvidencePath -GateAHistRecord $GateAHistRecord -ExpectedDesignSha $liveDesignHash
    $gitCommitTimeUtc = $evMeta.CommitTimeUtc
    $evGenUtc = $evMeta.GeneratedAtUtc
    $nowUtcEv = (Get-Date).ToUniversalTime()
    if ($evGenUtc -gt $nowUtcEv) {
        throw "Chronology violation in '$EvidencePath': generated_at_utc ($($evGenUtc.ToString('o'))) is in the future relative to current UTC clock ($($nowUtcEv.ToString('o')))."
    }

    # Re-hash canonical patch file AND verify byte-exact equality with freshly regenerated canonical full Git binary diff (R3-B4, R5-M6)!
    $patchFull = if (-not [string]::IsNullOrWhiteSpace($ExplicitPatchPath)) {
        $ExplicitPatchPath
    } else {
        $canonP = Join-Path $ResolvedCycleDir 'evidence\candidate.patch'
        Assert-PhysicalPathInsideRoot -BaseRoot $CheckoutRoot -TargetPath $canonP -Label 'evidence/candidate.patch'
        if (-not (Test-Path -LiteralPath $canonP -PathType Leaf)) {
            throw "Missing required canonical patch artifact: $canonP"
        }
        $canonP
    }
    if ((Get-Item -LiteralPath $patchFull).Length -le 0) {
        throw "Evidence patch file is empty: $patchFull"
    }
    $livePatchSha = Get-FileSha256Strict -FilePath $patchFull
    if ($livePatchSha -ne $ev.patch_sha256.ToUpperInvariant()) {
        throw "Evidence drift: patch '$patchFull' hash ($livePatchSha) != recorded ($($ev.patch_sha256))."
    }
    $tmpCanonPatch = Join-Path ([System.IO.Path]::GetTempPath()) ("aether_canon_diff_$PID.$([guid]::NewGuid().ToString('N')).patch")
    try {
        $null = Invoke-GitStrict -Root $CheckoutRoot -GitArgs @('diff', '--binary', "--output=$tmpCanonPatch", "$($Cycle.base_sha)..$($ev.candidate_sha)")
        $canonPatchSha = Get-FileSha256Strict -FilePath $tmpCanonPatch
        if ($livePatchSha -ne $canonPatchSha) {
            throw "Incomplete/mismatched candidate patch: '$patchFull' ($livePatchSha) != canonical full Git diff $($Cycle.base_sha)..$($ev.candidate_sha) ($canonPatchSha)."
        }
    } finally {
        if (Test-Path -LiteralPath $tmpCanonPatch) { Remove-Item -LiteralPath $tmpCanonPatch -Force -ErrorAction SilentlyContinue }
    }

    # Validate Stage-2 & Stage-3: external bootstrap binaries allowed (-AllowExternalPath), distinct NTFS file identities, valid PE64, fresh mtime, equal SHA-256!
    $s2Full = Resolve-ArtifactPathStrict -Root $CheckoutRoot -ResolvedCycleDir $ResolvedCycleDir -RelOrAbs $ev.stage2.path -Label 'stage2_binary' -AllowExternalPath
    $s3Full = Resolve-ArtifactPathStrict -Root $CheckoutRoot -ResolvedCycleDir $ResolvedCycleDir -RelOrAbs $ev.stage3.path -Label 'stage3_binary' -AllowExternalPath
    if (Test-SameNormalizedPath -PathA $s2Full -PathB $s3Full) {
        throw "Invalid fixed-point evidence: stage2_binary and stage3_binary are aliased to the same path '$s2Full'."
    }
    $s2Fid = [AetherFlywheelGuardV17]::GetWindowsFileIdentity($s2Full)
    $s3Fid = [AetherFlywheelGuardV17]::GetWindowsFileIdentity($s3Full)
    if ($s2Fid -eq $s3Fid) {
        throw "Invalid fixed-point evidence: stage2_binary and stage3_binary alias the same underlying file identity ($s2Fid) via hard link or symlink."
    }
    [AetherFlywheelGuardV17]::AssertValidPe64($s2Full)
    [AetherFlywheelGuardV17]::AssertValidPe64($s3Full)

    $s2Item = Get-Item -LiteralPath $s2Full
    $s3Item = Get-Item -LiteralPath $s3Full
    if ($s2Item.LastWriteTimeUtc -lt $gitCommitTimeUtc -or $s3Item.LastWriteTimeUtc -lt $gitCommitTimeUtc) {
        throw "Stale fixed-point binaries: Stage-2 or Stage-3 binary predates authoritative Git commit timestamp."
    }
    if ($s2Item.Length -ne [long]$ev.stage2.size -or $s3Item.Length -ne [long]$ev.stage3.size) {
        throw "Evidence drift: Stage-2/Stage-3 file size changed after recording."
    }
    $s2Live = Get-FileSha256Strict -FilePath $s2Full
    $s3Live = Get-FileSha256Strict -FilePath $s3Full
    if ($s2Live -ne $ev.stage2.sha256.ToUpperInvariant() -or $s3Live -ne $ev.stage3.sha256.ToUpperInvariant() -or $s2Live -ne $s3Live) {
        throw "Evidence drift or fixed-point violation between Stage-2 ($s2Live) and Stage-3 ($s3Live)."
    }
    # R10-M2: Apply the exact same upper bound <= generated_at_utc on live replay!
    if ($s2Item.LastWriteTimeUtc -gt $evGenUtc -or $s3Item.LastWriteTimeUtc -gt $evGenUtc) {
        throw "Post-evidence/future fixed-point binaries: Stage-2 or Stage-3 binary mtime postdates evidence generated_at_utc ($($evGenUtc.ToString('o')))."
    }

    # R9-M4: Resolve ALL mandatory run logs and detect shared physical files across leak tracks!
    $resolvedRunLogs = @{}
    $leakFileIdCounts = @{}
    foreach ($rk in $RequiredRunKeys) {
        $r = $ev.runs.$rk
        $lp = Resolve-ArtifactPathStrict -Root $CheckoutRoot -ResolvedCycleDir $ResolvedCycleDir -RelOrAbs $r.log_path -Label "runs.$rk.log_path"
        $lItem = Get-Item -LiteralPath $lp
        if ($lItem.Length -le 0) {
            throw "Evidence run '$rk' log is empty: $lp"
        }
        # R9-M3: Reject stale log files whose filesystem mtime predates the candidate commit (F00)!
        if ($lItem.LastWriteTimeUtc -lt $gitCommitTimeUtc) {
            throw "Stale verification log for '$rk': file mtime ($($lItem.LastWriteTimeUtc.ToString('o'))) predates candidate commit ($($gitCommitTimeUtc.ToString('o')))."
        }
        $liveLogSha = Get-FileSha256Strict -FilePath $lp
        if ($liveLogSha -ne $r.log_sha256.ToUpperInvariant()) {
            throw "Evidence drift: run '$rk' log '$lp' hash ($liveLogSha) != recorded ($($r.log_sha256))."
        }
        # R10-M2: Reject log files modified after evidence publication (> generated_at_utc)!
        if ($lItem.LastWriteTimeUtc -gt $evGenUtc) {
            throw "Post-evidence/future verification log for '$rk': file mtime ($($lItem.LastWriteTimeUtc.ToString('o'))) postdates evidence generated_at_utc ($($evGenUtc.ToString('o')))."
        }
        $resolvedRunLogs[$rk] = $lp
        if ($rk -like 'leak_*') {
            $lfid = [AetherFlywheelGuardV17]::GetWindowsFileIdentity($lp)
            $leakFileIdCounts[$lfid] = $(if ($leakFileIdCounts.ContainsKey($lfid)) { $leakFileIdCounts[$lfid] + 1 } else { 1 })
        }
    }
    foreach ($rk in $RequiredRunKeys) {
        $lp = $resolvedRunLogs[$rk]
        if ($rk -ceq 'bootstrap_dry_run') {
            Assert-VerificationTrackLogPassed -TrackName $rk -LogPath $lp -ExpectedStage2Sha $s2Live -ExpectedStage3Sha $s3Live -ExpectedStage2Size $s2Item.Length -ExpectedStage3Size $s3Item.Length
        } elseif ($rk -like 'leak_*') {
            $lfid = [AetherFlywheelGuardV17]::GetWindowsFileIdentity($lp)
            $isSharedLeak = ($leakFileIdCounts[$lfid] -gt 1)
            Assert-VerificationTrackLogPassed -TrackName $rk -LogPath $lp -RequireExplicitNamedPass:$isSharedLeak
        } else {
            Assert-VerificationTrackLogPassed -TrackName $rk -LogPath $lp
        }
    }

    # R9-M4: Resolve ALL holdout logs and detect shared physical files across holdouts!
    $resolvedHoldLogs = New-Object System.Collections.Generic.List[object]
    $holdFileIdCounts = @{}
    foreach ($hr in $ev.holdout_results) {
        $hlp = Resolve-ArtifactPathStrict -Root $CheckoutRoot -ResolvedCycleDir $ResolvedCycleDir -RelOrAbs $hr.log_path -Label "holdout:$($hr.name).log_path"
        $hItem = Get-Item -LiteralPath $hlp
        if ($hItem.Length -le 0) {
            throw "Evidence holdout '$($hr.name)' log is empty: $hlp"
        }
        if ($hItem.LastWriteTimeUtc -lt $gitCommitTimeUtc) {
            throw "Stale holdout log for '$($hr.name)': file mtime ($($hItem.LastWriteTimeUtc.ToString('o'))) predates candidate commit ($($gitCommitTimeUtc.ToString('o')))."
        }
        $liveHSha = Get-FileSha256Strict -FilePath $hlp
        if ($liveHSha -ne $hr.log_sha256.ToUpperInvariant()) {
            throw "Evidence drift: holdout '$($hr.name)' log '$hlp' hash mismatch."
        }
        # R10-M2: Reject holdout logs modified after evidence publication (> generated_at_utc)!
        if ($hItem.LastWriteTimeUtc -gt $evGenUtc) {
            throw "Post-evidence/future holdout log for '$($hr.name)': file mtime ($($hItem.LastWriteTimeUtc.ToString('o'))) postdates evidence generated_at_utc ($($evGenUtc.ToString('o')))."
        }
        $hfid = [AetherFlywheelGuardV17]::GetWindowsFileIdentity($hlp)
        $holdFileIdCounts[$hfid] = $(if ($holdFileIdCounts.ContainsKey($hfid)) { $holdFileIdCounts[$hfid] + 1 } else { 1 })
        $resolvedHoldLogs.Add([pscustomobject]@{ Name = $hr.name; Path = $hlp; FileId = $hfid })
    }
    foreach ($rh in $resolvedHoldLogs) {
        $isSharedHold = ($holdFileIdCounts[$rh.FileId] -gt 1)
        Assert-VerificationTrackLogPassed -TrackName "holdout:$($rh.Name)" -LogPath $rh.Path -RequireExplicitNamedPass:$isSharedHold
    }

    # Validate benchmarks: physical containment (R6-M3), freshness >= commit time & <= generated_at_utc + exact persisted mtime_utc equality (R10-M2), re-hash, strict production schema!
    foreach ($bk in @('micro_bench_json', 'app_bench_json')) {
        $bo = $ev.benchmarks.$bk
        $bp = Resolve-ArtifactPathStrict -Root $CheckoutRoot -ResolvedCycleDir $ResolvedCycleDir -RelOrAbs $bo.path -Label "benchmarks.$bk"
        $bItem = Get-Item -LiteralPath $bp
        if ($bItem.LastWriteTimeUtc -lt $gitCommitTimeUtc) {
            throw "Stale benchmark artifact '$bk' ($bp) predates candidate commit."
        }
        $liveBSha = Get-FileSha256Strict -FilePath $bp
        if ($liveBSha -ne $bo.sha256.ToUpperInvariant()) {
            throw "Evidence drift: benchmark '$bk' ($bp) hash mismatch."
        }
        if ($bItem.LastWriteTimeUtc -gt $evGenUtc) {
            throw "Post-evidence/future benchmark artifact '$bk' ($bp) postdates evidence generated_at_utc ($($evGenUtc.ToString('o')))."
        }
        $recBenchMtimeUtc = Parse-UtcTimestamp $bo.mtime_utc
        if ($bItem.LastWriteTimeUtc -ne $recBenchMtimeUtc) {
            throw "Evidence drift: benchmark '$bk' ($bp) live mtime ($($bItem.LastWriteTimeUtc.ToString('o'))) != recorded mtime_utc ($($recBenchMtimeUtc.ToString('o')))."
        }
        Assert-BenchmarkSchemaValid -Kind $bk -BenchPath $bp
    }

    # Verify binary patch still cleanly reverse-applies against candidate checkout
    $null = Invoke-GitStrict -Root $CheckoutRoot -GitArgs @('apply', '--check', '--reverse', $patchFull)

    return $ev
}

function Validate-ReviewDecisionSchema {
    param(
        $Decision,
        [string]$DecisionRawJson,
        [string]$ExpectedGate,
        $Cycle,
        [string]$ResolvedCycleDir,
        [string]$CheckoutRoot,
        [int]$ExpectedRound,
        $VerifiedHistoryA,
        $VerifiedHistoryB,
        [switch]$RequireApprove,
        [switch]$CheckLiveGitAndDigests,
        [switch]$AllowPrecheckReject,
        [switch]$IsRecordingNewRound
    )

    if (-not (Test-HasProp $Decision 'schema_version') -or -not (Test-ExactString $Decision.schema_version '2.0.0')) {
        throw "Review JSON schema_version must be strict string '2.0.0'."
    }
    if (-not (Test-HasProp $Decision 'gate') -or -not (Test-ExactString $Decision.gate $ExpectedGate)) {
        throw "Review JSON gate mismatch: expected strict string '$ExpectedGate', got '$($Decision.gate)'."
    }
    if (-not (Test-HasProp $Decision 'cycle_id') -or -not (Test-ExactString $Decision.cycle_id $Cycle.id)) {
        throw "Review JSON cycle_id mismatch: expected strict string '$($Cycle.id)', got '$($Decision.cycle_id)'."
    }
    # R3-M4: Exact JSON integer check (rejects fractional 1.1, string "1", bool true!)
    $exactRound = [AetherFlywheelGuardV17]::AssertExactIntAtPath($DecisionRawJson, @('round'))
    if ($exactRound -ne $ExpectedRound) {
        throw "Review JSON round mismatch: expected integer $ExpectedRound, got $exactRound."
    }
    # R4-B2 (P21): Strict JSON string identity validation (blocks boolean true coercing to 'codex' / 'gpt-6.3-astra' / 'xhigh'!)
    if (-not (Test-HasProp $Decision 'reviewer_provider') -or -not (Test-ExactString $Decision.reviewer_provider 'codex')) {
        throw "Review JSON reviewer_provider must be strict string 'codex'."
    }
    if (-not (Test-HasProp $Decision 'reviewer_model') -or -not (Test-ExactString $Decision.reviewer_model 'gpt-6.3-astra')) {
        throw "Review JSON reviewer_model must be strict string 'gpt-6.3-astra'."
    }
    if (-not (Test-HasProp $Decision 'reasoning_effort') -or -not (Test-ExactString $Decision.reasoning_effort 'xhigh')) {
        throw "Review JSON reasoning_effort must be strict string 'xhigh' (got '$(if (Test-HasProp $Decision 'reasoning_effort') { $Decision.reasoning_effort } else { '<missing>' })')."
    }
    if (-not (Test-HasProp $Decision 'executive_summary') -or -not (Test-NonEmptyString $Decision.executive_summary)) {
        throw "Review JSON executive_summary must be a non-empty string."
    }

    if (-not (Test-HasProp $Decision 'verdict') -or -not (Test-NonEmptyString $Decision.verdict)) {
        throw "Review JSON verdict must be a non-empty string."
    }
    $isPrecheckReject = ($AllowPrecheckReject -and (Test-ExactString $Decision.verdict 'REJECT'))

    if (-not $isPrecheckReject) {
        if (-not (Test-HasProp $Decision 'checkout_root') -or -not (Test-NonEmptyString $Decision.checkout_root)) {
            throw "Review JSON missing strict string checkout_root."
        }
        if (-not (Test-SameNormalizedPath -PathA $Decision.checkout_root -PathB $CheckoutRoot -VerifyExistingDirIdentity)) {
            throw "Review JSON checkout_root '$($Decision.checkout_root)' does not match target checkout '$CheckoutRoot'."
        }
        if (-not (Test-HasProp $Decision 'base_sha') -or -not (Test-HexString $Decision.base_sha 40) -or $Decision.base_sha.ToLowerInvariant() -ne $Cycle.base_sha.ToLowerInvariant()) {
            throw "Review JSON base_sha '$($Decision.base_sha)' does not match frozen cycle base_sha '$($Cycle.base_sha)'."
        }
        if (-not (Test-HasProp $Decision 'design_sha256') -or -not (Test-HexString $Decision.design_sha256 64)) {
            throw "Review JSON design_sha256 must be a valid 64-hex SHA-256 string."
        }
        $designFileVal = Join-Path $ResolvedCycleDir '01-design-neon.md'
        # R9-M2: Enforce physical containment BEFORE reading or hashing 01-design-neon.md!
        Assert-PhysicalPathInsideRoot -BaseRoot $CheckoutRoot -TargetPath $designFileVal -Label '01-design-neon.md'
        $liveDesignHash = Get-FileSha256Strict -FilePath $designFileVal
        if ($Decision.design_sha256.ToUpperInvariant() -ne $liveDesignHash) {
            throw "Stale approval: design_sha256 ($($Decision.design_sha256)) != live 01-design-neon.md ($liveDesignHash)."
        }
    }

    # R3-B2: OrdinalIgnoreCase uniqueness prevents case-colliding IDs within round!
    $seenIdsCI = New-Object 'System.Collections.Generic.HashSet[string]' ([System.StringComparer]::OrdinalIgnoreCase)
    $openBlockerIds = @(Assert-FindingsArray -ParentObj $Decision -FieldName 'blockers' -ExpectedSeverity 'Blocker' -SeenIdsCI $seenIdsCI)
    $openMajorIds = @(Assert-FindingsArray -ParentObj $Decision -FieldName 'majors' -ExpectedSeverity 'Major' -SeenIdsCI $seenIdsCI)
    $null = Assert-FindingsArray -ParentObj $Decision -FieldName 'minors' -ExpectedSeverity 'Minor' -SeenIdsCI $seenIdsCI
    $null = Assert-FindingsArray -ParentObj $Decision -FieldName 'suggestions' -ExpectedSeverity 'Suggestion' -SeenIdsCI $seenIdsCI

    $openBlockers = $openBlockerIds.Count
    $openMajors = $openMajorIds.Count

    # R4-B2 (P07), R5-M5 (Q08) & R6-m2 (R07): Recompute inherited open blocking set AND full-severity historical finding-ID map via the EXACT SAME rules as replay!
    $priorHist = if ($ExpectedGate -eq 'A') { $VerifiedHistoryA } else { $VerifiedHistoryB }
    $inheritedOpen = New-Object 'System.Collections.Generic.HashSet[string]' ([System.StringComparer]::Ordinal)
    $priorCanonicalByCI = New-Object 'System.Collections.Generic.Dictionary[string,string]' ([System.StringComparer]::OrdinalIgnoreCase)
    foreach ($pr in $priorHist.Records) {
        if ($pr.Round -ge $ExpectedRound) { break }
        $pdec = $pr.Record.decision
        $pSeen = New-Object 'System.Collections.Generic.HashSet[string]' ([System.StringComparer]::OrdinalIgnoreCase)
        $pOpenB = @(Assert-FindingsArray -ParentObj $pdec -FieldName 'blockers' -ExpectedSeverity 'Blocker' -SeenIdsCI $pSeen)
        $pOpenM = @(Assert-FindingsArray -ParentObj $pdec -FieldName 'majors' -ExpectedSeverity 'Major' -SeenIdsCI $pSeen)
        foreach ($prevFid in @(Get-AllFindingIds -Decision $pdec)) {
            if (-not $priorCanonicalByCI.ContainsKey($prevFid)) {
                $priorCanonicalByCI[$prevFid] = $prevFid
            }
        }
        $null = Apply-RoundClosuresStrict -Decision $pdec -GateName $ExpectedGate -RoundNum $pr.Round -OpenBlockerIds $pOpenB -OpenMajorIds $pOpenM -OpenInheritedSet $inheritedOpen -MutateInheritedSet
    }
    foreach ($nid in @(Get-AllFindingIds -Decision $Decision)) {
        if ($priorCanonicalByCI.ContainsKey($nid) -and -not (Test-ExactString $priorCanonicalByCI[$nid] $nid)) {
            throw "Case-colliding finding ID '$nid' conflicts with historical finding '$($priorCanonicalByCI[$nid])' across Gate $ExpectedGate rounds."
        }
    }

    $clRes = Apply-RoundClosuresStrict -Decision $Decision -GateName $ExpectedGate -RoundNum $ExpectedRound -OpenBlockerIds $openBlockerIds -OpenMajorIds $openMajorIds -OpenInheritedSet $inheritedOpen
    $unresolvedInherited = $clRes.UnresolvedInherited
    $hasObjected = $clRes.HasObjected

    if ($ExpectedGate -eq 'A') {
        if (-not (Test-StringIn $Decision.verdict @('APPROVE', 'REVISE', 'REJECT'))) {
            throw "Gate A verdict must be APPROVE, REVISE, or REJECT (got '$($Decision.verdict)')."
        }
        if (-not (Test-HasProp $Decision 'adversarial_tests') -or -not ($Decision.adversarial_tests -is [System.Array])) {
            throw "Gate A review missing required array 'adversarial_tests'."
        }
        if (-not (Test-HasProp $Decision 'holdout_workloads') -or -not ($Decision.holdout_workloads -is [System.Array])) {
            throw "Gate A review missing required array 'holdout_workloads'."
        }
        # R3-B3 & R10-M3: Enforce distinct (case-insensitive collision-free) non-empty strict string adversarial_tests & holdout_workloads!
        $advSet = New-Object 'System.Collections.Generic.HashSet[string]' ([System.StringComparer]::OrdinalIgnoreCase)
        foreach ($at in $Decision.adversarial_tests) {
            if (-not (Test-NonEmptyString $at)) { throw "Gate A adversarial_tests contains an empty or non-string entry." }
            if (-not $advSet.Add($at)) { throw "Gate A adversarial_tests contains duplicate or case-colliding entry '$at'." }
        }
        $holdSet = New-Object 'System.Collections.Generic.HashSet[string]' ([System.StringComparer]::OrdinalIgnoreCase)
        foreach ($hw in $Decision.holdout_workloads) {
            if (-not (Test-NonEmptyString $hw)) { throw "Gate A holdout_workloads contains an empty or non-string entry." }
            if (-not $holdSet.Add($hw)) { throw "Gate A holdout_workloads contains duplicate or case-colliding entry '$hw'." }
        }
        if (Test-ExactString $Decision.verdict 'APPROVE') {
            if ($openBlockers -gt 0 -or $openMajors -gt 0 -or $unresolvedInherited -gt 0) {
                throw "Contradictory Gate A APPROVE: openBlockers=$openBlockers, openMajors=$openMajors, unresolvedInherited=$unresolvedInherited."
            }
            if ($advSet.Count -lt 2) {
                throw "Gate A APPROVE requires at least 2 distinct concrete adversarial_tests (found $($advSet.Count))."
            }
            if ($holdSet.Count -lt 1) {
                throw "Gate A APPROVE requires at least 1 distinct concrete holdout_workloads entry (found $($holdSet.Count))."
            }
        }
        if ($RequireApprove -and -not (Test-ExactString $Decision.verdict 'APPROVE')) {
            throw "Gate A verdict is '$($Decision.verdict)' (must be APPROVE)."
        }
    } else {
        if (-not (Test-StringIn $Decision.verdict @('APPROVE', 'CHANGES_REQUESTED', 'REJECT'))) {
            throw "Gate B verdict must be APPROVE, CHANGES_REQUESTED, or REJECT (got '$($Decision.verdict)')."
        }
        foreach ($boolField in @('promotion_cleared', 'legality_verified', 'holdouts_verified')) {
            if (-not (Test-HasProp $Decision $boolField) -or -not ($Decision.$boolField -is [bool])) {
                throw "Gate B missing required boolean '$boolField'."
            }
        }
        if (-not (Test-HasProp $Decision 'scorecard') -or $null -eq $Decision.scorecard -or $Decision.scorecard -is [bool] -or $Decision.scorecard -is [string] -or $Decision.scorecard -is [ValueType] -or $Decision.scorecard -is [System.Array]) {
            throw "Gate B missing required 6-axis object 'scorecard'."
        }
        foreach ($ax in $CanonicalAxes) {
            if (-not (Test-HasProp $Decision.scorecard $ax)) {
                throw "Gate B scorecard missing required axis '$ax'."
            }
            $val = $Decision.scorecard.$ax
            if ($val -is [bool] -or $val -is [string] -or -not ($val -is [int] -or $val -is [long] -or $val -is [double] -or $val -is [decimal])) {
                throw "Gate B scorecard axis '$ax' must be numeric."
            }
            $dv = [double]$val
            if ([double]::IsNaN($dv) -or [double]::IsInfinity($dv) -or $dv -lt 0.0 -or $dv -gt 10.0) {
                throw "Gate B scorecard axis '$ax' out of finite range [0, 10] (got $val)."
            }
        }

        if (-not $isPrecheckReject) {
            if (-not (Test-HasProp $Decision 'candidate_sha') -or -not (Test-HexString $Decision.candidate_sha 40)) {
                throw "Gate B 'candidate_sha' must be a full 40-hex commit SHA string."
            }
            foreach ($hashField in @('evidence_sha256', 'stage3_sha256', 'gate_a_record_sha256')) {
                if (-not (Test-HasProp $Decision $hashField) -or -not (Test-HexString $Decision.$hashField 64)) {
                    throw "Gate B '$hashField' must be a full 64-hex SHA-256 string."
                }
            }
            # R3-M4: Exact JSON integer check for gate_a_round!
            $gaRoundVal = [AetherFlywheelGuardV17]::AssertExactIntAtPath($DecisionRawJson, @('gate_a_round'))
            if ($gaRoundVal -lt 1 -or $gaRoundVal -ne $VerifiedHistoryA.MaxRound) {
                throw "Gate B references superseded/invalid Gate A round $gaRoundVal (current Gate A round is $($VerifiedHistoryA.MaxRound))."
            }
            $latestGaHist = $VerifiedHistoryA.Records[$VerifiedHistoryA.MaxRound - 1]
            if ($Decision.gate_a_record_sha256.ToUpperInvariant() -ne $latestGaHist.RecordSha256) {
                throw "Gate B gate_a_record_sha256 mismatch vs live verified Gate A record ($($latestGaHist.RecordSha256))."
            }
            if (-not (Test-ExactString $latestGaHist.Record.decision.verdict 'APPROVE')) {
                throw "Gate B references Gate A round $gaRoundVal whose verdict is '$($latestGaHist.Record.decision.verdict)' (must be APPROVE)."
            }
            # Verify live 01-design-neon.md still matches approved Gate A design_sha256!
            if ($latestGaHist.Record.decision.design_sha256.ToUpperInvariant() -ne $Decision.design_sha256.ToUpperInvariant()) {
                throw "Gate B design_sha256 disagrees with approved Gate A design_sha256."
            }

            # R4-M2 (P10): On mandatory rework (round > 1), forbid reusing candidate_sha OR evidence_sha256 from ANY prior Gate B round carrying valid bindings (INCLUDING prior REJECT rounds)!
            if ($ExpectedRound -gt 1) {
                foreach ($pr in $VerifiedHistoryB.Records) {
                    if ($pr.Round -ge $ExpectedRound) { break }
                    $pdec = $pr.Record.decision
                    if ((Test-HasProp $pdec 'candidate_sha') -and (Test-HexString $pdec.candidate_sha 40)) {
                        if ($Decision.candidate_sha.ToLowerInvariant() -eq $pdec.candidate_sha.ToLowerInvariant()) {
                            throw "Rework violation: Gate B Round $ExpectedRound reuses unchanged candidate_sha ($($Decision.candidate_sha)) from Round $($pr.Round) ($($pdec.verdict)). Commit fresh rework before re-review."
                        }
                    }
                    if ((Test-HasProp $pdec 'evidence_sha256') -and (Test-HexString $pdec.evidence_sha256 64)) {
                        if ($Decision.evidence_sha256.ToUpperInvariant() -eq $pdec.evidence_sha256.ToUpperInvariant()) {
                            throw "Rework violation: Gate B Round $ExpectedRound reuses unchanged evidence_sha256 from Round $($pr.Round) ($($pdec.verdict))."
                        }
                    }
                }
            }

            # Full evidence pack revalidation (R3-B3, R3-B4, R9-M2, R9-M3)
            $evPath = Join-Path $ResolvedCycleDir 'evidence\evidence-pack.json'
            # R9-M2: Enforce physical containment BEFORE reading or hashing evidence-pack.json (prevents leaking external hash!)
            Assert-PhysicalPathInsideRoot -BaseRoot $CheckoutRoot -TargetPath $evPath -Label 'evidence-pack.json'
            $liveEvHash = Get-FileSha256Strict -FilePath $evPath
            if ($Decision.evidence_sha256.ToUpperInvariant() -ne $liveEvHash) {
                throw "Stale approval: Gate B evidence_sha256 ($($Decision.evidence_sha256)) != live evidence-pack.json ($liveEvHash)."
            }
            $ev = Test-EvidencePackStrict -CheckoutRoot $CheckoutRoot -Cycle $Cycle -ResolvedCycleDir $ResolvedCycleDir -EvidencePath $evPath -GateAHistRecord $latestGaHist
            $evGenUtcVal = Parse-UtcTimestamp $ev.generated_at_utc
            if ($Decision.candidate_sha.ToLowerInvariant() -ne $ev.candidate_sha.ToLowerInvariant()) {
                throw "Gate B candidate_sha ($($Decision.candidate_sha)) != evidence-pack candidate_sha ($($ev.candidate_sha))."
            }
            if ($Decision.stage3_sha256.ToUpperInvariant() -ne $ev.stage3.sha256.ToUpperInvariant()) {
                throw "Gate B stage3_sha256 ($($Decision.stage3_sha256)) != evidence-pack stage3.sha256 ($($ev.stage3.sha256))."
            }

            if ($CheckLiveGitAndDigests) {
                $liveHead = Invoke-GitStrict -Root $CheckoutRoot -GitArgs @('rev-parse', 'HEAD')
                if ($liveHead.ToLowerInvariant() -ne $Decision.candidate_sha.ToLowerInvariant()) {
                    throw "Candidate drift detected: checkout HEAD ($liveHead) != Astra-reviewed candidate_sha ($($Decision.candidate_sha))."
                }
                $dirty = @(Get-NonCycleDirtyFiles -Root $CheckoutRoot -CycleId $Cycle.id)
                if ($dirty.Count -gt 0) {
                    throw "Checkout '$CheckoutRoot' has uncommitted/untracked changes outside cycle metadata: $($dirty -join '; ')"
                }
            }
        }

        if ($Decision.promotion_cleared -and ($Decision.verdict -ne 'APPROVE' -or $openBlockers -gt 0 -or $openMajors -gt 0 -or $unresolvedInherited -gt 0 -or -not $Decision.legality_verified -or -not $Decision.holdouts_verified)) {
            throw "Contradictory Gate B: promotion_cleared=true requires verdict=APPROVE, 0 open/inherited Blockers/Majors, legality_verified=true, holdouts_verified=true."
        }
        if ($Decision.verdict -eq 'APPROVE') {
            if (-not $Decision.promotion_cleared) {
                throw "Contradictory Gate B: verdict=APPROVE cannot coexist with promotion_cleared=false."
            }
            if ($openBlockers -gt 0 -or $openMajors -gt 0 -or $unresolvedInherited -gt 0) {
                throw "Contradictory Gate B: verdict=APPROVE with openBlockers=$openBlockers, openMajors=$openMajors, unresolvedInherited=$unresolvedInherited."
            }
            if (-not $Decision.legality_verified -or -not $Decision.holdouts_verified) {
                throw "Contradictory Gate B: verdict=APPROVE requires legality_verified=true and holdouts_verified=true."
            }
        }
        if ($RequireApprove -and ($Decision.verdict -ne 'APPROVE' -or -not $Decision.promotion_cleared)) {
            throw "Gate B is not approved for promotion (verdict=$($Decision.verdict), promotion_cleared=$($Decision.promotion_cleared))."
        }
    }

    return [pscustomobject]@{
        OpenBlockers        = $openBlockers
        OpenMajors          = $openMajors
        UnresolvedInherited = $unresolvedInherited
        HasObjected         = $hasObjected
        EvidenceGenUtc      = $(if (Get-Variable -Name evGenUtcVal -ErrorAction SilentlyContinue) { $evGenUtcVal } else { $null })
    }
}

function Verify-RecordedGate {
    param(
        [string]$CheckoutRoot,
        [string]$ResolvedCycleDir,
        $State,
        [string]$GateName,
        [switch]$CheckLiveGitAndDigests,
        [switch]$CheckLiveBranch,
        [switch]$AllowActiveInProgressPromotion
    )
    $cycle = Read-CycleStrict -CheckoutRoot $CheckoutRoot -ResolvedCycleDir $ResolvedCycleDir
    $histAll = Assert-FullCycleIntegrity -CheckoutRoot $CheckoutRoot -ResolvedCycleDir $ResolvedCycleDir -State $State -Cycle $cycle -CheckLiveBranch:$CheckLiveBranch -AllowActiveInProgressPromotion:$AllowActiveInProgressPromotion

    # R10-m1: Share current-time chronology check across check-gate (-Gate A|B|Promote) and promote!
    $nowGateCheckUtc = (Get-Date).ToUniversalTime()
    if ($nowGateCheckUtc -lt $histAll.LastEventTs) {
        throw "Chronology violation: current UTC clock ($($nowGateCheckUtc.ToString('o'))) predates latest persisted cycle event ($($histAll.LastEventTs.ToString('o')))."
    }

    $targetHist = if ($GateName -eq 'A') { $histAll.HistoryA } else { $histAll.HistoryB }
    if ($targetHist.MaxRound -lt 1) {
        throw "No Gate $GateName review has been recorded for cycle '$($cycle.id)'."
    }
    $latest = $targetHist.Records[$targetHist.MaxRound - 1]

    if ($GateName -eq 'B') {
        if ($histAll.HistoryA.MaxRound -lt 1) {
            throw "Gate B requires an approved Gate A review."
        }
        $latestA = $histAll.HistoryA.Records[$histAll.HistoryA.MaxRound - 1]
        $null = Validate-ReviewDecisionSchema -Decision $latestA.Record.decision -DecisionRawJson $latestA.DecisionRawJson -ExpectedGate 'A' -Cycle $cycle -ResolvedCycleDir $ResolvedCycleDir -CheckoutRoot $CheckoutRoot -ExpectedRound $latestA.Round -VerifiedHistoryA $histAll.HistoryA -VerifiedHistoryB $histAll.HistoryB -RequireApprove
    }

    $counts = Validate-ReviewDecisionSchema -Decision $latest.Record.decision -DecisionRawJson $latest.DecisionRawJson -ExpectedGate $GateName -Cycle $cycle -ResolvedCycleDir $ResolvedCycleDir -CheckoutRoot $CheckoutRoot -ExpectedRound $latest.Round -VerifiedHistoryA $histAll.HistoryA -VerifiedHistoryB $histAll.HistoryB -RequireApprove -CheckLiveGitAndDigests:$CheckLiveGitAndDigests
    if ($GateName -eq 'B' -and $null -ne $counts.EvidenceGenUtc -and $counts.EvidenceGenUtc -gt $latest.RecordedAtUtc) {
        throw "Chronology violation: live evidence generated_at_utc ($($counts.EvidenceGenUtc.ToString('o'))) postdates Gate B R$($latest.Round) authorization ($($latest.RecordedAtUtc.ToString('o')))."
    }
    return [pscustomobject]@{
        Cycle             = $cycle
        Record            = $latest.Record
        RecordPath        = $latest.RecordPath
        RecordSha256      = $latest.RecordSha256
        DecisionRawJson   = $latest.DecisionRawJson
        Round             = $latest.Round
        Counts            = $counts
        HistoryA          = $histAll.HistoryA
        HistoryB          = $histAll.HistoryB
        PromotionAttempts = $histAll.PromotionAttempts
        LastEventTs       = $histAll.LastEventTs
    }
}

function Render-ReviewMarkdown {
    param($Record, [string]$DecisionRawJson)
    $d = $Record.decision
    $p = $Record.provenance
    $bt = '`'
    $execSumRaw = [AetherFlywheelGuardV17]::GetRawStringProperty($DecisionRawJson, 'executive_summary')
    $lines = @(
        "# Flywheel $($d.cycle_id) — Gate $($d.gate) Review (Round $($d.round), Rendered from Immutable JSON)",
        "",
        "> **Source of Truth**: Immutable JSON record + verbatim raw response ($bt$($Record.raw_response_file)$bt, SHA-256 $bt$($Record.raw_response_sha256)$bt). Do NOT edit this view to alter gate status.",
        "",
        "- **Verdict**: $bt$($d.verdict)$bt",
        "- **Reviewer**: $bt$($d.reviewer_provider)/$($d.reviewer_model)$bt ($bt$($d.reasoning_effort)$bt)",
        "- **T3 Provenance**: task=$bt$($p.t3_task_id)$bt · thread=$bt$($p.t3_child_thread_id)$bt · run=$bt$($p.t3_child_run_id)$bt",
        "- **Checkout Root**: $bt$(if (Test-HasProp $d 'checkout_root') { $d.checkout_root } else { 'N/A' })$bt",
        "- **Base SHA**: $bt$(if (Test-HasProp $d 'base_sha') { $d.base_sha } else { 'N/A' })$bt",
        "- **Design SHA-256**: $bt$(if (Test-HasProp $d 'design_sha256') { $d.design_sha256 } else { 'N/A' })$bt"
    )
    if ($d.gate -eq 'B') {
        $lines += @(
            "- **Candidate SHA**: $bt$(if (Test-HasProp $d 'candidate_sha') { $d.candidate_sha } else { 'N/A' })$bt",
            "- **Evidence SHA-256**: $bt$(if (Test-HasProp $d 'evidence_sha256') { $d.evidence_sha256 } else { 'N/A' })$bt",
            "- **Stage-3 SHA-256**: $bt$(if (Test-HasProp $d 'stage3_sha256') { $d.stage3_sha256 } else { 'N/A' })$bt",
            "- **Promotion Cleared**: $bt$($d.promotion_cleared)$bt | Legality: $bt$($d.legality_verified)$bt | Holdouts: $bt$($d.holdouts_verified)$bt"
        )
    }
    $lines += @("", "## Executive Summary", "", "$execSumRaw", "")
    foreach ($sec in @(
        @{ Title = 'Blockers'; Items = $d.blockers },
        @{ Title = 'Majors'; Items = $d.majors },
        @{ Title = 'Minors'; Items = $d.minors },
        @{ Title = 'Suggestions'; Items = $d.suggestions }
    )) {
        $lines += "### $($sec.Title)"
        if (@($sec.Items).Count -eq 0) {
            $lines += "- None."
        } else {
            foreach ($it in $sec.Items) {
                $lines += "- $bt[$($it.id)] ($($it.status))$bt $($it.summary) ($bt$($it.location)$bt)"
            }
        }
        $lines += ""
    }
    if ($d.gate -eq 'B') {
        $lines += @("## 6-Axis Scorecard", "", "| Axis | Score |", "|---|---:|")
        foreach ($ax in $CanonicalAxes) {
            $lines += "| $bt$ax$bt | $($d.scorecard.$ax) |"
        }
        $lines += ""
    }
    return ($lines -join "`n") + "`n"
}

# R3-B5 & R4-M3 (P26): Verify tests/audit_25.ps1 is a clean regular file matching committed candidate blob (supporting clean Windows i/lf w/crlf checkouts while ALWAYS executing exact committed blob bytes!)
function Get-VerifiedCommittedAudit {
    param([string]$CheckoutRoot, [string]$CandidateSha)
    $auditRel = 'tests/audit_25.ps1'
    $auditFull = Join-Path $CheckoutRoot 'tests\audit_25.ps1'
    # R9-M2: Enforce full ancestor + leaf physical containment BEFORE touching tests/audit_25.ps1!
    Assert-PhysicalPathInsideRoot -BaseRoot $CheckoutRoot -TargetPath $auditFull -Label 'tests/audit_25.ps1'
    if (-not (Test-Path -LiteralPath $auditFull -PathType Leaf)) {
        throw "Designated post-promotion audit script missing: $auditFull"
    }
    Assert-NoHiddenGitIndexFlags -Root $CheckoutRoot
    $auditStatus = Invoke-GitStrict -Root $CheckoutRoot -GitArgs @('status', '--porcelain=v1', '--', $auditRel)
    if (-not [string]::IsNullOrWhiteSpace($auditStatus)) {
        throw "Audit script dirty in working tree: $auditStatus"
    }
    $treeEntry = Invoke-GitStrict -Root $CheckoutRoot -GitArgs @('ls-tree', $CandidateSha, '--', $auditRel)
    if ([string]::IsNullOrWhiteSpace($treeEntry) -or $treeEntry -notmatch '^(100644|100755)\s+blob\s+[0-9a-f]{40}\s+') {
        throw "Designated audit script '$auditRel' is not a regular committed blob at candidate $CandidateSha."
    }
    $committedBytes = Invoke-GitRawBytes -Root $CheckoutRoot -GitArgs @('show', "${CandidateSha}:$auditRel")
    if ($committedBytes.Length -le 0) {
        throw "Committed audit script '${CandidateSha}:$auditRel' is empty."
    }
    $committedSha = Get-BytesSha256 -Bytes $committedBytes
    $diskBytes = [System.IO.File]::ReadAllBytes($auditFull)
    $diskSha = Get-BytesSha256 -Bytes $diskBytes
    if ($diskSha -ne $committedSha) {
        # R4-M3 (P26): Handle clean Windows core.autocrlf=true checkout (`i/lf w/crlf`) ONLY when Git confirms clean EOL translation AND LF-normalized bytes match committed blob bit-for-bit!
        $eolInfo = Invoke-GitStrict -Root $CheckoutRoot -GitArgs @('ls-files', '--eol', '--', $auditRel)
        $eolMatch = $false
        if ($eolInfo -match 'i/lf\s+w/crlf') {
            $ms = New-Object System.IO.MemoryStream
            for ($bi = 0; $bi -lt $diskBytes.Length; $bi++) {
                if ($diskBytes[$bi] -eq 0x0D -and ($bi + 1) -lt $diskBytes.Length -and $diskBytes[$bi + 1] -eq 0x0A) {
                    continue
                }
                $ms.WriteByte($diskBytes[$bi])
            }
            $normSha = Get-BytesSha256 -Bytes ($ms.ToArray())
            $eolMatch = ($normSha -eq $committedSha)
        }
        if (-not $eolMatch) {
            throw "Audit script tampering/drift detected: on-disk '$auditFull' ($diskSha) != committed candidate blob '${CandidateSha}:$auditRel' ($committedSha)."
        }
    }
    return [pscustomobject]@{
        RelPath        = $auditRel
        FullPath       = $auditFull
        CommittedBytes = $committedBytes
        CommittedSha   = $committedSha
    }
}

# ============================================================================
# Main Action Dispatch
# ============================================================================
$Root = Resolve-CheckoutRoot -RequestedPath $RepoPath
$FlywheelDir = Join-Path $Root 'docs\flywheel'
$StatePath = Join-Path $FlywheelDir 'STATE.json'
$CyclesDir = Join-Path $FlywheelDir 'cycles'
$TemplateDir = Join-Path $CyclesDir '_TEMPLATE'
$LockFile = Join-Path $FlywheelDir '.flywheel.lock'

switch ($Action) {
    'status' {
        Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $FlywheelDir -Label 'docs/flywheel'
        if (Test-Path -LiteralPath $CyclesDir) {
            Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $CyclesDir -Label 'docs/flywheel/cycles'
        }
        $branch = Invoke-GitStrict -Root $Root -GitArgs @('rev-parse', '--abbrev-ref', 'HEAD')
        $head = Invoke-GitStrict -Root $Root -GitArgs @('rev-parse', 'HEAD')
        $dirtyEntries = @(Get-PorcelainEntriesZ -Root $Root)
        $state = Read-StateStrict -Root $Root -Path $StatePath

        Write-Output "=== Aether Flywheel Status (Neon <-> Astra, Schema $($state.schema_version)) ==="
        Write-Output "CheckoutRoot : $Root"
        Write-Output "Git Branch   : $branch @ $head"
        Write-Output "Dirty Files  : $($dirtyEntries.Count)"
        $lockStatusStr = if (Test-FlywheelLockActivelyHeld -Root $Root -LockFile $LockFile) {
            'LOCKED'
        } elseif (Test-Path -LiteralPath $LockFile -PathType Leaf) {
            'unlocked (stale lock file present)'
        } else {
            'unlocked'
        }
        Write-Output "FlywheelLock : $lockStatusStr"

        $presenceDir = Join-Path $env:USERPROFILE '.gemini\antigravity\presence'
        if (Test-Path -LiteralPath $presenceDir) {
            $cutoff = (Get-Date).AddHours(-12)
            $locks = @(Get-ChildItem -LiteralPath $presenceDir -Filter '*.lock' -ErrorAction SilentlyContinue | Where-Object { $_.LastWriteTime -ge $cutoff } | Sort-Object LastWriteTime -Descending)
            if ($locks.Count -gt 0) {
                Write-Output "Recent Antigravity Locks (last 12h):"
                foreach ($lk in $locks) {
                    $sid = [System.IO.Path]::GetFileNameWithoutExtension($lk.Name)
                    $tx = Join-Path $env:USERPROFILE ".gemini\antigravity\brain\$sid\.system_generated\logs\transcript.jsonl"
                    $txInfo = if (Test-Path -LiteralPath $tx) { " | transcript mtime: $((Get-Item -LiteralPath $tx).LastWriteTime.ToString('yyyy-MM-dd HH:mm:ss'))" } else { "" }
                    Write-Output ("  - {0} (lock: {1}{2})" -f $sid, $lk.LastWriteTime.ToString('yyyy-MM-dd HH:mm:ss'), $txInfo)
                }
            }
        }

        Write-Output ("Promoted     : {0} ({1})" -f $state.baseline.promoted_version, $state.baseline.promoted_commit)
        if ($null -ne $state.active_cycle) {
            Write-Output ("ActiveCycle  : {0} (phase={1}, branch={2}, base={3})" -f $state.active_cycle.id, $state.active_cycle.phase, $state.active_cycle.branch, $state.active_cycle.base_sha)
        } else {
            Write-Output "ActiveCycle  : none"
        }
        if ((Test-HasProp $state 'external_active_work') -and $null -ne $state.external_active_work) {
            Write-Output ("External     : session {0} - {1}" -f $state.external_active_work.session_id, $state.external_active_work.note)
        }

        if (Test-Path -LiteralPath $CyclesDir) {
            $dirs = @(Get-ChildItem -LiteralPath $CyclesDir -Directory -Force | Where-Object { $_.Name -ne '_TEMPLATE' } | Sort-Object Name)
            Write-Output "Cycles       : $($dirs.Count)"
            foreach ($d in $dirs) {
                $cPath = Join-Path $d.FullName 'cycle.json'
                if (Test-Path -LiteralPath $cPath) {
                    $c = Read-CycleStrict -CheckoutRoot $Root -ResolvedCycleDir $d.FullName
                    Write-Output ("  - {0} | phase={1} | GateA R{2}({3}) | GateB R{4}({5})" -f $c.id, $c.phase, $c.gate_a_round, $c.gate_a_verdict, $c.gate_b_round, $c.gate_b_verdict)
                } else {
                    Write-Output ("  - {0} | INVALID (missing cycle.json)" -f $d.Name)
                }
            }
        }
        exit 0
    }

    'init' {
        if ($Gen -le 0 -or [string]::IsNullOrWhiteSpace($Version) -or [string]::IsNullOrWhiteSpace($Title)) {
            throw "init requires -Gen <int> -Version <vX.Y.Z> -Title '<Title>'."
        }
        if ($Version -notmatch '^v\d+\.\d+\.\d+$') {
            throw "Version must match semantic pattern vX.Y.Z (got '$Version')."
        }

        $cycleId = "gen-$Gen-$Version"
        $expectedBranch = "flywheel/$cycleId"
        $targetDir = Join-Path $CyclesDir $cycleId
        $baseSha = Invoke-GitStrict -Root $Root -GitArgs @('rev-parse', 'HEAD')
        $liveBranch = Invoke-GitStrict -Root $Root -GitArgs @('rev-parse', '--abbrev-ref', 'HEAD')
        if ([string]::IsNullOrWhiteSpace($liveBranch) -or $liveBranch -eq 'HEAD') {
            throw "Cannot initialize cycle on detached HEAD; create and check out dedicated branch '$expectedBranch' first."
        }
        $dateStr = (Get-Date).ToString('yyyy-MM-dd')
        $nextGen = $Gen + 1

        $lock = $null
        if ($DryRun) {
            Assert-UnlockedForDryRun -Root $Root -LockFile $LockFile
        } else {
            $lock = Enter-FlywheelLock -Root $Root -LockFile $LockFile
        }

        $createdDir = $false
        $beforeImages = $null
        try {
            # R3-M3 & R8-M2: Shared validation path between -DryRun and real execution with physical containment!
            $state = Read-StateStrict -Root $Root -Path $StatePath
            if ($null -ne $state.active_cycle) {
                throw "Cannot initialize '$cycleId': active cycle '$($state.active_cycle.id)' (phase=$($state.active_cycle.phase)) is already open."
            }
            # R4-M5 (P09) & R6-B4 (R05): Enforce dedicated generation branch contract (`flywheel/gen-<N>-v<X.Y.Z>`) using strict Ordinal comparison!
            if (-not (Test-ExactString $liveBranch $expectedBranch)) {
                throw "Dedicated branch contract violated: init for '$cycleId' must run on branch '$expectedBranch' (current branch is '$liveBranch'). Create an isolated worktree on '$expectedBranch' first."
            }
            # R8-B5: Validate and freeze known-good valid PE64 prior binary at frozen base_sha BEFORE DryRun exit or creation!
            $priorBinarySha = Assert-PriorBinaryPreserved -CheckoutRoot $Root -CommitSha $baseSha -CheckLiveTarget
            # R5-M1 (Q11a): Verify physical containment & zero reparse points on ALL existing ancestors BEFORE DryRun or creation!
            Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $StatePath -Label 'STATE.json'
            Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $CyclesDir -Label 'cycles directory'
            Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $targetDir -Label "cycle directory '$cycleId'"
            Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $TemplateDir -Label '_TEMPLATE directory'
            if (Test-Path -LiteralPath $targetDir) {
                throw "Cycle directory already exists: $targetDir"
            }
            if (-not (Test-Path -LiteralPath $TemplateDir -PathType Container)) {
                throw "Template directory missing: $TemplateDir"
            }
            $renderedTemplates = @{}
            foreach ($tplName in @('01-design-neon.md', '03-impl-report-neon.md')) {
                $tplPath = Join-Path $TemplateDir $tplName
                # R9-M2: Enforce physical containment BEFORE reading or copying ANY template file!
                Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $tplPath -Label "template '$tplName'"
                if (-not (Test-Path -LiteralPath $tplPath -PathType Leaf)) {
                    throw "Required template missing: $tplPath"
                }
                $rawTpl = Get-Content -LiteralPath $tplPath -Raw -Encoding UTF8
                $renderedTemplates[$tplName] = $rawTpl.Replace('{{GEN}}', "$Gen").Replace('{{NEXT_GEN}}', "$nextGen").Replace('{{VERSION}}', $Version).Replace('{{TITLE}}', $Title).Replace('{{BASE_SHA}}', $baseSha).Replace('{{HEAD_SHA}}', 'UNCOMMITTED').Replace('{{CHECKOUT_ROOT}}', $Root).Replace('{{DATE}}', $dateStr)
            }
            $verTplPath = Join-Path $TemplateDir 'verification-input.template.json'
            Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $verTplPath -Label "template 'verification-input.template.json'"
            if (-not (Test-Path -LiteralPath $verTplPath -PathType Leaf)) {
                throw "Required template missing: $verTplPath"
            }
            $verTplBytes = [System.IO.File]::ReadAllBytes($verTplPath)

            if ($DryRun) {
                Write-Output "[DRY-RUN] Would initialize $cycleId at $targetDir (branch=$liveBranch, base_sha=$baseSha, prior_binary_sha256=$priorBinarySha, checkout_root=$Root)"
                exit 0
            }

            $beforeImages = Capture-BeforeImages -Paths @($StatePath)
            New-Item -ItemType Directory -Path $targetDir -Force | Out-Null
            $createdDir = $true
            New-Item -ItemType Directory -Path (Join-Path $targetDir 'evidence\logs') -Force | Out-Null
            New-Item -ItemType Directory -Path (Join-Path $targetDir 'reviews') -Force | Out-Null
            New-Item -ItemType Directory -Path (Join-Path $targetDir 'promotion') -Force | Out-Null

            foreach ($tplName in @('01-design-neon.md', '03-impl-report-neon.md')) {
                Write-TextAtomic -Path (Join-Path $targetDir $tplName) -Content $renderedTemplates[$tplName]
            }
            Write-BytesAtomic -Path (Join-Path $targetDir 'evidence\verification-input.template.json') -Bytes $verTplBytes

            $createdIso = (Get-Date).ToUniversalTime().ToString('o')
            $cycleObj = [ordered]@{
                schema_version      = '2.0.0'
                id                  = $cycleId
                gen                 = $Gen
                version             = $Version
                title               = $Title
                checkout_root       = $Root
                base_sha            = $baseSha
                prior_binary_sha256 = $priorBinarySha
                branch              = $liveBranch
                phase               = 'phase-1-neon-design'
                gate_a_round        = 0
                gate_a_max_rounds   = 2
                gate_a_verdict      = 'PENDING'
                gate_b_round        = 0
                gate_b_max_rounds   = 3
                gate_b_verdict      = 'PENDING'
                created_at_utc      = $createdIso
            }
            Write-JsonAtomic -Path (Join-Path $targetDir 'cycle.json') -Obj $cycleObj

            $state.active_cycle = [ordered]@{
                id                  = $cycleId
                gen                 = $Gen
                version             = $Version
                title               = $Title
                checkout_root       = $Root
                base_sha            = $baseSha
                prior_binary_sha256 = $priorBinarySha
                branch              = $liveBranch
                phase               = 'phase-1-neon-design'
                gate_a_round        = 0
                gate_a_verdict      = 'PENDING'
                gate_b_round        = 0
                gate_b_verdict      = 'PENDING'
                created_at_utc      = $createdIso
            }
            Write-JsonAtomic -Path $StatePath -Obj $state
            Write-Output "[OK] Initialized cycle $cycleId at $targetDir (branch=$liveBranch, base_sha=$baseSha, prior_binary_sha256=$priorBinarySha)"
        } catch {
            if ($createdDir -and (Test-Path -LiteralPath $targetDir)) {
                Remove-Item -LiteralPath $targetDir -Recurse -Force -ErrorAction SilentlyContinue
            }
            Restore-TransactionState -BeforeImages $beforeImages -CreatedNewFiles $null
            throw
        } finally {
            Exit-FlywheelLock -LockStream $lock -LockFile $LockFile
        }
        exit 0
    }

    'evidence' {
        $resolvedCycle = Resolve-CyclePath -Root $Root -DirArg $CycleDir
        if ([string]::IsNullOrWhiteSpace($VerificationJson)) {
            throw "evidence requires an existing -VerificationJson manifest file."
        }
        # R8-M2: Enforce full physical containment from frozen checkout root on -VerificationJson BEFORE DryRun exit or read!
        $verJsonResolved = Resolve-ArtifactPathStrict -Root $Root -ResolvedCycleDir $resolvedCycle -RelOrAbs $VerificationJson -Label 'VerificationJson'

        $lock = $null
        if ($DryRun) {
            Assert-UnlockedForDryRun -Root $Root -LockFile $LockFile
        } else {
            $lock = Enter-FlywheelLock -Root $Root -LockFile $LockFile
        }
        $tmpPatch = Join-Path ([System.IO.Path]::GetTempPath()) ("aether_patch_$PID.$([guid]::NewGuid().ToString('N')).patch")
        $tmpEv = Join-Path ([System.IO.Path]::GetTempPath()) ("aether_ev_$PID.$([guid]::NewGuid().ToString('N')).json")
        $patchDest = Join-Path $resolvedCycle 'evidence\candidate.patch'
        $evDest = Join-Path $resolvedCycle 'evidence\evidence-pack.json'
        $beforeImages = $null
        try {
            $state = Read-StateStrict -Root $Root -Path $StatePath
            $cycle = Read-CycleStrict -CheckoutRoot $Root -ResolvedCycleDir $resolvedCycle
            $histAll = Assert-FullCycleIntegrity -CheckoutRoot $Root -ResolvedCycleDir $resolvedCycle -State $state -Cycle $cycle -CheckLiveBranch

            if (-not (Test-StringIn $cycle.phase @('phase-3-neon-implementation', 'phase-5-neon-rework'))) {
                throw "Cannot generate evidence in phase '$($cycle.phase)' (requires approved Gate A in phase-3-neon-implementation or phase-5-neon-rework)."
            }
            $gaRes = Verify-RecordedGate -CheckoutRoot $Root -ResolvedCycleDir $resolvedCycle -State $state -GateName 'A' -CheckLiveBranch
            $latestGaHist = $gaRes.HistoryA.Records[$gaRes.HistoryA.MaxRound - 1]

            $dirty = @(Get-NonCycleDirtyFiles -Root $Root -CycleId $cycle.id)
            if ($dirty.Count -gt 0) {
                throw "Refusing to build Gate B evidence on dirty checkout '$Root'. Commit or clean all candidate changes first: $($dirty -join '; ')"
            }

            $candidateSha = Invoke-GitStrict -Root $Root -GitArgs @('rev-parse', 'HEAD')
            if ($candidateSha.ToLowerInvariant() -eq $cycle.base_sha.ToLowerInvariant()) {
                throw "Candidate commit equals frozen base_sha ($candidateSha); no committed candidate changes to review."
            }
            # R4-M2 (P10) & R5-m1 (Q10): Forbid reusing candidate_sha from ANY prior Gate B round carrying a valid candidate binding (even across phase-3 re-entry after reopen-design)!
            if ($histAll.HistoryB.MaxRound -ge 1) {
                foreach ($pr in $histAll.HistoryB.Records) {
                    $pdec = $pr.Record.decision
                    if ((Test-HasProp $pdec 'candidate_sha') -and (Test-HexString $pdec.candidate_sha 40)) {
                        if ($candidateSha.ToLowerInvariant() -eq $pdec.candidate_sha.ToLowerInvariant()) {
                            throw "Rework violation: HEAD ($candidateSha) is unchanged since Gate B Round $($pr.Round) ($($pdec.verdict)). Commit fresh rework before regenerating evidence."
                        }
                    }
                }
            }
            # R5-M1 (Q11) & R9-M2: Enforce physical containment from frozen checkout root on evidence/ destinations before reading/writing!
            Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath (Join-Path $resolvedCycle 'evidence') -Label 'evidence directory'
            Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $patchDest -Label 'evidence/candidate.patch'
            Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $evDest -Label 'evidence/evidence-pack.json'
            $null = Invoke-GitStrict -Root $Root -GitArgs @('merge-base', '--is-ancestor', $cycle.base_sha, $candidateSha)
            # R8-B5 & R9-B5: Authoritative base_sha prior binary + candidate commit & live target preservation!
            $authBasePriorSha = Assert-PriorBinaryPreserved -CheckoutRoot $Root -CommitSha $cycle.base_sha -ExpectedPriorSha $cycle.prior_binary_sha256
            $null = Assert-PriorBinaryPreserved -CheckoutRoot $Root -CommitSha $candidateSha -ExpectedPriorSha $authBasePriorSha -CheckLiveTarget
            $commitIso = Invoke-GitStrict -Root $Root -GitArgs @('show', '-s', '--format=%cI', $candidateSha)
            $commitTimeUtc = Parse-UtcTimestamp $commitIso
            $evGenUtc = (Get-Date).ToUniversalTime()
            if ($evGenUtc -lt $histAll.LastEventTs) {
                throw "Chronology violation: current UTC clock ($($evGenUtc.ToString('o'))) predates latest persisted cycle event ($($histAll.LastEventTs.ToString('o'))). Refusing to publish out-of-order evidence."
            }
            if ($evGenUtc -lt $commitTimeUtc) {
                throw "Chronology violation: current UTC clock ($($evGenUtc.ToString('o'))) predates candidate commit timestamp ($($commitTimeUtc.ToString('o')))."
            }

            $null = Invoke-GitStrict -Root $Root -GitArgs @('diff', '--binary', "--output=$tmpPatch", "$($cycle.base_sha)..$candidateSha")
            if (-not (Test-Path -LiteralPath $tmpPatch -PathType Leaf) -or (Get-Item -LiteralPath $tmpPatch).Length -le 0) {
                throw "Empty binary diff between $($cycle.base_sha) and $candidateSha."
            }
            $null = Invoke-GitStrict -Root $Root -GitArgs @('apply', '--check', '--reverse', $tmpPatch)
            $patchBytes = [System.IO.File]::ReadAllBytes($tmpPatch)
            $patchSha = Get-BytesSha256 -Bytes $patchBytes

            $nameStatusRaw = Invoke-GitStrict -Root $Root -GitArgs @('diff', '--name-status', "$($cycle.base_sha)..$candidateSha")
            $changedFiles = @(
                if (-not [string]::IsNullOrWhiteSpace($nameStatusRaw)) {
                    $nameStatusRaw -split "`r?`n"
                }
            )
            if ($changedFiles.Count -lt 1) {
                throw "No changed files detected between $($cycle.base_sha) and $candidateSha."
            }

            $verRaw = Get-Content -LiteralPath $verJsonResolved -Raw -Encoding UTF8
            $ver = Parse-JsonStrict -JsonText $verRaw -Label $verJsonResolved
            foreach ($req in @('schema_version', 'stage2_binary', 'stage3_binary', 'runs', 'holdout_results', 'benchmarks')) {
                if (-not (Test-HasProp $ver $req)) { throw "VerificationJson missing required field '$req'." }
            }
            # R5-B1 (Q01): Zero-coercion strict string checks on verification-input.json!
            if (-not (Test-ExactString $ver.schema_version '2.0.0')) {
                throw "VerificationJson schema_version must be strict string '2.0.0'."
            }
            if (-not (Test-NonEmptyString $ver.stage2_binary) -or -not (Test-NonEmptyString $ver.stage3_binary)) {
                throw "VerificationJson stage2_binary and stage3_binary must be non-empty strings."
            }

            $s2Path = Resolve-ArtifactPathStrict -Root $Root -ResolvedCycleDir $resolvedCycle -RelOrAbs $ver.stage2_binary -Label 'stage2_binary' -AllowExternalPath
            $s3Path = Resolve-ArtifactPathStrict -Root $Root -ResolvedCycleDir $resolvedCycle -RelOrAbs $ver.stage3_binary -Label 'stage3_binary' -AllowExternalPath
            if (Test-SameNormalizedPath -PathA $s2Path -PathB $s3Path) {
                throw "Invalid fixed-point evidence: stage2_binary and stage3_binary are aliased to the same file '$s2Path'."
            }
            $s2Fid = [AetherFlywheelGuardV17]::GetWindowsFileIdentity($s2Path)
            $s3Fid = [AetherFlywheelGuardV17]::GetWindowsFileIdentity($s3Path)
            if ($s2Fid -eq $s3Fid) {
                throw "Invalid fixed-point evidence: stage2_binary and stage3_binary alias the same underlying file identity ($s2Fid) via hard link or symlink."
            }
            [AetherFlywheelGuardV17]::AssertValidPe64($s2Path)
            [AetherFlywheelGuardV17]::AssertValidPe64($s3Path)

            $s2Item = Get-Item -LiteralPath $s2Path
            $s3Item = Get-Item -LiteralPath $s3Path
            $s2Size = $s2Item.Length
            $s3Size = $s3Item.Length
            if ($s2Size -le 0 -or $s3Size -le 0) {
                throw "Stage-2 ($s2Size B) and Stage-3 ($s3Size B) binaries must be non-empty."
            }
            if ($s2Item.LastWriteTimeUtc -lt $commitTimeUtc -or $s3Item.LastWriteTimeUtc -lt $commitTimeUtc) {
                throw "Stale fixed-point binaries: Stage-2 or Stage-3 binary predates candidate commit."
            }
            if ($s2Item.LastWriteTimeUtc -gt $evGenUtc -or $s3Item.LastWriteTimeUtc -gt $evGenUtc) {
                throw "Future fixed-point binaries: Stage-2 or Stage-3 binary mtime postdates evidence generation time ($($evGenUtc.ToString('o')))."
            }
            $s2Hash = Get-FileSha256Strict -FilePath $s2Path
            $s3Hash = Get-FileSha256Strict -FilePath $s3Path
            if ($s2Hash -ne $s3Hash) {
                throw "3-stage fixed point violated: Stage-2 ($s2Hash) != Stage-3 ($s3Hash)."
            }

            $runsRecord = [ordered]@{}
            $evResolvedRunLogs = @{}
            $evLeakFileIdCounts = @{}
            foreach ($rk in $RequiredRunKeys) {
                if (-not (Test-HasProp $ver.runs $rk)) {
                    throw "VerificationJson.runs missing required track '$rk'."
                }
                $r = $ver.runs.$rk
                foreach ($rp in @('command', 'exit_code', 'timestamp_utc', 'log_path')) {
                    if (-not (Test-HasProp $r $rp)) { throw "VerificationJson.runs.$rk missing '$rp'." }
                }
                if (-not (Test-NonEmptyString $r.command) -or -not (Test-NonEmptyString $r.timestamp_utc) -or -not (Test-NonEmptyString $r.log_path)) {
                    throw "VerificationJson.runs.$rk has empty or non-string command/timestamp_utc/log_path."
                }
                $exInt = [AetherFlywheelGuardV17]::AssertExactIntAtPath($verRaw, @('runs', $rk, 'exit_code'))
                if ($exInt -ne 0) {
                    throw "Verification track '$rk' must have strict integer exit_code=0 (got $exInt)."
                }
                $runTime = Parse-UtcTimestamp $r.timestamp_utc
                if ($runTime -lt $commitTimeUtc) {
                    throw "Stale verification track '$rk': timestamp $($runTime.ToString('o')) predates candidate commit $($commitTimeUtc.ToString('o'))."
                }
                if ($runTime -gt $evGenUtc) {
                    throw "Future/post-publication timestamp on verification track '$rk': timestamp $($runTime.ToString('o')) exceeds evidence generation time ($($evGenUtc.ToString('o')))."
                }
                # R6-M3 (R12) & R9-M3: Enforce physical containment AND log file mtime freshness >= commit_time_utc & <= evGenUtc!
                $lp = Resolve-ArtifactPathStrict -Root $Root -ResolvedCycleDir $resolvedCycle -RelOrAbs $r.log_path -Label "runs.$rk.log_path"
                $lItem = Get-Item -LiteralPath $lp
                if ($lItem.Length -le 0) {
                    throw "Verification track '$rk' log file is empty: $lp"
                }
                if ($lItem.LastWriteTimeUtc -lt $commitTimeUtc) {
                    throw "Stale verification log for '$rk': file mtime ($($lItem.LastWriteTimeUtc.ToString('o'))) predates candidate commit ($($commitTimeUtc.ToString('o')))."
                }
                if ($lItem.LastWriteTimeUtc -gt $evGenUtc) {
                    throw "Future verification log for '$rk': file mtime ($($lItem.LastWriteTimeUtc.ToString('o'))) postdates evidence generation time ($($evGenUtc.ToString('o')))."
                }
                $evResolvedRunLogs[$rk] = $lp
                if ($rk -like 'leak_*') {
                    $lfid = [AetherFlywheelGuardV17]::GetWindowsFileIdentity($lp)
                    $evLeakFileIdCounts[$lfid] = $(if ($evLeakFileIdCounts.ContainsKey($lfid)) { $evLeakFileIdCounts[$lfid] + 1 } else { 1 })
                }
                $entry = [ordered]@{
                    command       = $r.command
                    exit_code     = 0
                    timestamp_utc = $runTime.ToString('o')
                    log_path      = $r.log_path
                    log_sha256    = (Get-FileSha256Strict -FilePath $lp)
                }
                if ($rk -eq 'adversarial_tests') {
                    # R5-B1 (Q01): Reject nested arrays [["t1"],["t2"]] or non-string entries in covered_tests!
                    if (-not (Test-HasProp $r 'covered_tests') -or -not (Test-FlatNonEmptyStringArray $r.covered_tests)) {
                        throw "VerificationJson.runs.adversarial_tests.covered_tests must be a flat array of non-empty strings."
                    }
                    $entry['covered_tests'] = @($r.covered_tests)
                }
                $runsRecord[$rk] = $entry
            }
            foreach ($rk in $RequiredRunKeys) {
                $lp = $evResolvedRunLogs[$rk]
                if ($rk -ceq 'bootstrap_dry_run') {
                    Assert-VerificationTrackLogPassed -TrackName $rk -LogPath $lp -ExpectedStage2Sha $s2Hash -ExpectedStage3Sha $s3Hash -ExpectedStage2Size $s2Size -ExpectedStage3Size $s3Size
                } elseif ($rk -like 'leak_*') {
                    $lfid = [AetherFlywheelGuardV17]::GetWindowsFileIdentity($lp)
                    $isSharedLeak = ($evLeakFileIdCounts[$lfid] -gt 1)
                    Assert-VerificationTrackLogPassed -TrackName $rk -LogPath $lp -RequireExplicitNamedPass:$isSharedLeak
                } else {
                    Assert-VerificationTrackLogPassed -TrackName $rk -LogPath $lp
                }
            }

            if (-not ($ver.holdout_results -is [System.Array]) -or @($ver.holdout_results).Count -lt 1) {
                throw "VerificationJson.holdout_results must contain at least 1 executed holdout workload."
            }
            $holdoutRecords = New-Object System.Collections.Generic.List[object]
            $evResolvedHoldLogs = New-Object System.Collections.Generic.List[object]
            $evHoldFileIdCounts = @{}
            $evSeenHoldNames = New-Object 'System.Collections.Generic.HashSet[string]' ([System.StringComparer]::OrdinalIgnoreCase)
            foreach ($hr in $ver.holdout_results) {
                foreach ($hp in @('name', 'command', 'exit_code', 'timestamp_utc', 'log_path')) {
                    if (-not (Test-HasProp $hr $hp)) { throw "holdout_results entry missing '$hp'." }
                }
                if (-not (Test-NonEmptyString $hr.name) -or -not (Test-NonEmptyString $hr.command) -or -not (Test-NonEmptyString $hr.timestamp_utc) -or -not (Test-NonEmptyString $hr.log_path)) {
                    throw "holdout_results entry has empty or non-string name/command/timestamp_utc/log_path."
                }
                if (-not $evSeenHoldNames.Add($hr.name)) {
                    throw "VerificationJson.holdout_results contains duplicate or case-colliding workload '$($hr.name)'."
                }
                if (-not (Test-StrictIntZero $hr.exit_code)) {
                    throw "Holdout workload '$($hr.name)' must have strict integer exit_code=0."
                }
                $ht = Parse-UtcTimestamp $hr.timestamp_utc
                if ($ht -lt $commitTimeUtc) {
                    throw "Stale holdout workload '$($hr.name)': timestamp predates candidate commit."
                }
                if ($ht -gt $evGenUtc) {
                    throw "Future/post-publication timestamp on holdout workload '$($hr.name)': timestamp $($ht.ToString('o')) exceeds evidence generation time ($($evGenUtc.ToString('o')))."
                }
                # R6-M3 (R12) & R9-M3: Enforce physical containment AND log file mtime freshness!
                $hlp = Resolve-ArtifactPathStrict -Root $Root -ResolvedCycleDir $resolvedCycle -RelOrAbs $hr.log_path -Label "holdout:$($hr.name).log_path"
                $hItem = Get-Item -LiteralPath $hlp
                if ($hItem.Length -le 0) {
                    throw "Holdout workload '$($hr.name)' log is empty: $hlp"
                }
                if ($hItem.LastWriteTimeUtc -lt $commitTimeUtc) {
                    throw "Stale holdout log for '$($hr.name)': file mtime ($($hItem.LastWriteTimeUtc.ToString('o'))) predates candidate commit ($($commitTimeUtc.ToString('o')))."
                }
                if ($hItem.LastWriteTimeUtc -gt $evGenUtc) {
                    throw "Future holdout log for '$($hr.name)': file mtime ($($hItem.LastWriteTimeUtc.ToString('o'))) postdates evidence generation time ($($evGenUtc.ToString('o')))."
                }
                $hfid = [AetherFlywheelGuardV17]::GetWindowsFileIdentity($hlp)
                $evHoldFileIdCounts[$hfid] = $(if ($evHoldFileIdCounts.ContainsKey($hfid)) { $evHoldFileIdCounts[$hfid] + 1 } else { 1 })
                $evResolvedHoldLogs.Add([pscustomobject]@{ Name = $hr.name; Path = $hlp; FileId = $hfid })
                $holdoutRecords.Add([ordered]@{
                    name          = $hr.name
                    command       = $hr.command
                    exit_code     = 0
                    timestamp_utc = $ht.ToString('o')
                    log_path      = $hr.log_path
                    log_sha256    = (Get-FileSha256Strict -FilePath $hlp)
                })
            }
            foreach ($rh in $evResolvedHoldLogs) {
                $isSharedHold = ($evHoldFileIdCounts[$rh.FileId] -gt 1)
                Assert-VerificationTrackLogPassed -TrackName "holdout:$($rh.Name)" -LogPath $rh.Path -RequireExplicitNamedPass:$isSharedHold
            }

            $benchRecord = [ordered]@{}
            foreach ($bk in @('micro_bench_json', 'app_bench_json')) {
                if (-not (Test-HasProp $ver.benchmarks $bk) -or -not (Test-NonEmptyString $ver.benchmarks.$bk)) { throw "VerificationJson.benchmarks missing non-empty string '$bk'." }
                $bp = Resolve-ArtifactPathStrict -Root $Root -ResolvedCycleDir $resolvedCycle -RelOrAbs $ver.benchmarks.$bk -Label "benchmarks.$bk"
                $bItem = Get-Item -LiteralPath $bp
                if ($bItem.LastWriteTimeUtc -lt $commitTimeUtc) {
                    throw "Stale benchmark artifact '$bk' ($bp) predates candidate commit ($commitIso)."
                }
                if ($bItem.LastWriteTimeUtc -gt $evGenUtc) {
                    throw "Future benchmark artifact '$bk' ($bp) mtime postdates evidence generation time ($($evGenUtc.ToString('o')))."
                }
                Assert-BenchmarkSchemaValid -Kind $bk -BenchPath $bp
                $benchRecord[$bk] = [ordered]@{
                    path      = [string]$ver.benchmarks.$bk
                    mtime_utc = $bItem.LastWriteTimeUtc.ToString('o')
                    sha256    = (Get-FileSha256Strict -FilePath $bp)
                }
            }

            $compilerDir = Join-Path $Root 'compiler'
            $compilerLoc = [ordered]@{}
            if (Test-Path -LiteralPath $compilerDir -PathType Container) {
                Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $compilerDir -Label 'compiler directory'
                foreach ($cf in @(Get-ChildItem -LiteralPath $compilerDir -Filter '*.ae' | Sort-Object Name)) {
                    Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $cf.FullName -Label "compiler/$($cf.Name)"
                    $compilerLoc["compiler/$($cf.Name)"] = @(Get-Content -LiteralPath $cf.FullName).Count
                }
            }

            $designFileEv = Join-Path $resolvedCycle '01-design-neon.md'
            Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $designFileEv -Label '01-design-neon.md'
            $designSha = Get-FileSha256Strict -FilePath $designFileEv
            $evidenceObj = [ordered]@{
                schema_version          = '2.0.0'
                generated_at_utc        = $evGenUtc.ToString('o')
                cycle_id                = $cycle.id
                checkout_root           = $Root
                base_sha                = $cycle.base_sha
                prior_binary_sha256     = $authBasePriorSha
                candidate_sha           = $candidateSha
                commit_time_utc         = $commitTimeUtc.ToString('o')
                design_sha256           = $designSha
                gate_a_round            = $latestGaHist.Round
                gate_a_record_sha256    = $latestGaHist.RecordSha256
                patch_file              = 'evidence/candidate.patch'
                patch_sha256            = $patchSha
                changed_files           = @($changedFiles)
                untracked_outside_cycle = @()
                stage2                  = [ordered]@{ path = $ver.stage2_binary; size = $s2Size; sha256 = $s2Hash }
                stage3                  = [ordered]@{ path = $ver.stage3_binary; size = $s3Size; sha256 = $s3Hash }
                runs                    = $runsRecord
                holdout_results         = @($holdoutRecords.ToArray())
                benchmarks              = $benchRecord
                compiler_loc            = $compilerLoc
            }

            # Validate through shared validator BEFORE publishing ANY file to cycle evidence dir!
            Write-JsonAtomic -Path $tmpEv -Obj $evidenceObj
            $null = Test-EvidencePackStrict -CheckoutRoot $Root -Cycle $cycle -ResolvedCycleDir $resolvedCycle -EvidencePath $tmpEv -GateAHistRecord $latestGaHist -ExplicitPatchPath $tmpPatch
            if ($DryRun) {
                Write-Output "[DRY-RUN] Evidence validation PASSED (candidate_sha=$candidateSha, stage3_sha256=$s3Hash)"
                exit 0
            }

            # R3-M1: Snapshot before-images of candidate.patch & evidence-pack.json so partial write restores BOTH!
            $beforeImages = Capture-BeforeImages -Paths @($patchDest, $evDest)
            Write-BytesAtomic -Path $patchDest -Bytes $patchBytes
            Write-JsonAtomic -Path $evDest -Obj $evidenceObj
            $null = Test-EvidencePackStrict -CheckoutRoot $Root -Cycle $cycle -ResolvedCycleDir $resolvedCycle -EvidencePath $evDest -GateAHistRecord $latestGaHist

            $evHash = Get-FileSha256Strict -FilePath $evDest
            Write-Output "[OK] Wrote evidence pack: $evDest"
            Write-Output "candidate_sha   : $candidateSha"
            Write-Output "evidence_sha256 : $evHash"
            Write-Output "stage3_sha256   : $s3Hash"
        } catch {
            Restore-TransactionState -BeforeImages $beforeImages -CreatedNewFiles $null
            throw
        } finally {
            if (Test-Path -LiteralPath $tmpPatch) { Remove-Item -LiteralPath $tmpPatch -Force -ErrorAction SilentlyContinue }
            if (Test-Path -LiteralPath $tmpEv) { Remove-Item -LiteralPath $tmpEv -Force -ErrorAction SilentlyContinue }
            Exit-FlywheelLock -LockStream $lock -LockFile $LockFile
        }
        exit 0
    }

    'record-review' {
        if (-not (Test-StringIn $Gate @('A', 'B'))) {
            throw "record-review requires explicit -Gate A or -Gate B."
        }
        if ([string]::IsNullOrWhiteSpace($RawResponsePath) -or -not (Test-Path -LiteralPath $RawResponsePath -PathType Leaf)) {
            throw "record-review requires an existing -RawResponsePath containing Astra's verbatim response."
        }
        foreach ($pCheck in @(
            @{ Name = '-T3TaskId'; Val = $T3TaskId },
            @{ Name = '-T3ChildThreadId'; Val = $T3ChildThreadId },
            @{ Name = '-T3ChildRunId'; Val = $T3ChildRunId }
        )) {
            if ([string]::IsNullOrWhiteSpace($pCheck.Val)) {
                throw "record-review requires non-empty $($pCheck.Name) for independent provenance."
            }
        }

        $resolvedCycle = Resolve-CyclePath -Root $Root -DirArg $CycleDir
        $cyclePath = Join-Path $resolvedCycle 'cycle.json'
        $lock = $null
        if ($DryRun) {
            Assert-UnlockedForDryRun -Root $Root -LockFile $LockFile
        } else {
            $lock = Enter-FlywheelLock -Root $Root -LockFile $LockFile
        }
        $writtenNewFiles = New-Object System.Collections.Generic.List[string]
        $beforeImages = $null
        try {
            $state = Read-StateStrict -Root $Root -Path $StatePath
            $cycle = Read-CycleStrict -CheckoutRoot $Root -ResolvedCycleDir $resolvedCycle
            $histAll = Assert-FullCycleIntegrity -CheckoutRoot $Root -ResolvedCycleDir $resolvedCycle -State $state -Cycle $cycle -CheckLiveBranch

            # R5-B6 (Q13): Reject reusing T3 task/thread/run provenance from ANY prior review round across Gate A & Gate B!
            foreach ($hr in (@($histAll.HistoryA.Records) + @($histAll.HistoryB.Records))) {
                $pv = $hr.Record.provenance
                $lbl = "Gate $($hr.Record.decision.gate) R$($hr.Round)"
                if (Test-ExactString $pv.t3_task_id $T3TaskId) {
                    throw "Duplicate T3 provenance rejected: -T3TaskId '$T3TaskId' was already used by $lbl (each review/re-review must use a fresh delegate_task)."
                }
                if (Test-ExactString $pv.t3_child_thread_id $T3ChildThreadId) {
                    throw "Duplicate T3 provenance rejected: -T3ChildThreadId '$T3ChildThreadId' was already used by $lbl (each review/re-review must use a fresh delegate_task)."
                }
                if (Test-ExactString $pv.t3_child_run_id $T3ChildRunId) {
                    throw "Duplicate T3 provenance rejected: -T3ChildRunId '$T3ChildRunId' was already used by $lbl (each review/re-review must use a fresh delegate_task)."
                }
            }

            # R5-M1 & R9-M2: Verify physical containment of reviews/ and evidence/ from frozen checkout root before reading or writing!
            Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath (Join-Path $resolvedCycle 'reviews') -Label 'reviews directory'
            Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath (Join-Path $resolvedCycle 'evidence') -Label 'evidence directory'

            # Read & parse Astra's verbatim response FIRST so auditable precheck REJECT is recognized before approval prerequisites (R4-M6 / P14)!
            $rawBytes = [System.IO.File]::ReadAllBytes($RawResponsePath)
            $rawHash = Get-BytesSha256 -Bytes $rawBytes
            $decodedRaw = Decode-Utf8PreservingBom -Bytes $rawBytes
            $jsonStr = Extract-SingleJsonBlock -RawText $decodedRaw
            $decision = Parse-JsonStrict -JsonText $jsonStr -Label $RawResponsePath
            $isAuditableReject = ((Test-HasProp $decision 'verdict') -and (Test-ExactString $decision.verdict 'REJECT'))

            if ($Gate -eq 'A') {
                if (-not (Test-StringIn $cycle.phase @('phase-1-neon-design', 'phase-1-neon-design-revision'))) {
                    throw "Cannot record Gate A review in terminal/ineligible phase '$($cycle.phase)'."
                }
            } else {
                if (-not (Test-StringIn $cycle.phase @('phase-3-neon-implementation', 'phase-5-neon-rework'))) {
                    throw "Cannot record Gate B review in terminal/ineligible phase '$($cycle.phase)'."
                }
                if (-not $isAuditableReject) {
                    # R3-B4: Re-verify current Gate A full raw integrity & live design digest before accepting non-REJECT Gate B recording!
                    $null = Verify-RecordedGate -CheckoutRoot $Root -ResolvedCycleDir $resolvedCycle -State $state -GateName 'A' -CheckLiveBranch
                } else {
                    # R4-M6 (P14): Auditable Gate B REJECT persists even after design/evidence drift (Gate A history still verified by Assert-FullCycleIntegrity above!)
                    if ($histAll.HistoryA.MaxRound -lt 1 -or -not (Test-ExactString $cycle.gate_a_verdict 'APPROVE')) {
                        throw "Cannot record Gate B review without prior approved Gate A."
                    }
                }
            }

            $prevRound = if ($Gate -eq 'A') { $histAll.HistoryA.MaxRound } else { $histAll.HistoryB.MaxRound }
            $maxRounds = if ($Gate -eq 'A') { [int]$cycle.gate_a_max_rounds } else { [int]$cycle.gate_b_max_rounds }
            $nextRound = $prevRound + 1
            if ($nextRound -gt $maxRounds) {
                throw "Gate $Gate round limit ($maxRounds) already exhausted for cycle '$($cycle.id)'. Escalate to User."
            }

            $gLow = $Gate.ToLowerInvariant()
            $rawRel = "reviews/gate-$gLow-round-$nextRound.raw.txt"
            $jsonRel = "reviews/gate-$gLow-round-$nextRound.json"
            $mdRel = "reviews/gate-$gLow-round-$nextRound.md"
            $rawDest = Join-Path $resolvedCycle $rawRel
            $jsonDest = Join-Path $resolvedCycle $jsonRel
            $mdDest = Join-Path $resolvedCycle $mdRel
            $evSnap = Join-Path $resolvedCycle "evidence\round-$nextRound-evidence-pack.json"
            $patchSnap = Join-Path $resolvedCycle "evidence\round-$nextRound-candidate.patch"

            foreach ($dest in @($rawDest, $jsonDest, $mdDest)) {
                if (Test-Path -LiteralPath $dest) {
                    throw "Refusing to overwrite existing review round artifact: $dest"
                }
            }
            if ($Gate -eq 'B') {
                foreach ($sdest in @($evSnap, $patchSnap)) {
                    if (Test-Path -LiteralPath $sdest) {
                        throw "Refusing to overwrite existing Gate B evidence snapshot artifact: $sdest"
                    }
                }
            }

            $valRes = Validate-ReviewDecisionSchema -Decision $decision -DecisionRawJson $jsonStr -ExpectedGate $Gate -Cycle $cycle -ResolvedCycleDir $resolvedCycle -CheckoutRoot $Root -ExpectedRound $nextRound -VerifiedHistoryA $histAll.HistoryA -VerifiedHistoryB $histAll.HistoryB -CheckLiveGitAndDigests:($Gate -eq 'B') -AllowPrecheckReject -IsRecordingNewRound

            # R3-M4, R6-M4 (R06) & R9-M3: Validate proposed event timestamp against LastEventTs AND evidence generated_at_utc BEFORE publishing or exiting -DryRun!
            $recordedAtUtc = (Get-Date).ToUniversalTime()
            if ($recordedAtUtc -lt $histAll.LastEventTs) {
                throw "Chronology violation: current UTC clock ($($recordedAtUtc.ToString('o'))) predates latest persisted cycle event ($($histAll.LastEventTs.ToString('o'))). Refusing to publish out-of-order review."
            }
            if ($Gate -eq 'B' -and $null -ne $valRes.EvidenceGenUtc -and $recordedAtUtc -lt $valRes.EvidenceGenUtc) {
                throw "Chronology violation: current UTC clock ($($recordedAtUtc.ToString('o'))) predates evidence generated_at_utc ($($valRes.EvidenceGenUtc.ToString('o'))). Refusing to publish review predating evidence."
            }
            $recordedAt = $recordedAtUtc.ToString('o')
            $wrapperJsonText = [AetherFlywheelGuardV17]::BuildReviewWrapperJson($rawRel, $rawHash, $T3TaskId, $T3ChildThreadId, $T3ChildRunId, $recordedAt, $jsonStr)

            # Verify CanonicalEqual of serialized wrapper BEFORE publishing a single byte!
            $serDecJson = [AetherFlywheelGuardV17]::ExtractPropertyRawJson($wrapperJsonText, 'decision')
            if (-not [AetherFlywheelGuardV17]::CanonicalEqual($jsonStr, $serDecJson)) {
                throw "Internal serialization invariant violated: serialized wrapper decision differs from raw extracted decision."
            }

            $wrapperObj = Parse-JsonStrict -JsonText $wrapperJsonText -Label 'serialized-wrapper'
            $renderedMd = Render-ReviewMarkdown -Record $wrapperObj -DecisionRawJson $jsonStr

            $newPhase = $cycle.phase
            if ($Gate -eq 'A') {
                if ($valRes.HasObjected -or $decision.verdict -eq 'REJECT') {
                    $newPhase = 'escalated-to-user'
                } elseif ($decision.verdict -eq 'APPROVE') {
                    $newPhase = 'phase-3-neon-implementation'
                } elseif ($decision.verdict -eq 'REVISE' -and $nextRound -lt $maxRounds) {
                    $newPhase = 'phase-1-neon-design-revision'
                } else {
                    $newPhase = 'escalated-to-user'
                }
            } else {
                if ($valRes.HasObjected -or $decision.verdict -eq 'REJECT') {
                    $newPhase = 'escalated-to-user'
                } elseif ($decision.verdict -eq 'APPROVE') {
                    $newPhase = 'phase-6-ready-for-promotion'
                } elseif ($decision.verdict -eq 'CHANGES_REQUESTED' -and $nextRound -lt $maxRounds) {
                    $newPhase = 'phase-5-neon-rework'
                } else {
                    $newPhase = 'escalated-to-user'
                }
            }

            if ($DryRun) {
                Write-Output "[DRY-RUN] Would record Gate $Gate Round $nextRound -> verdict=$($decision.verdict) | next_phase=$newPhase | raw_sha256=$rawHash"
                exit 0
            }

            # R3-M1: Capture before-images of BOTH ledgers before any mutation!
            $beforeImages = Capture-BeforeImages -Paths @($cyclePath, $StatePath)

            Write-BytesAtomic -Path $rawDest -Bytes $rawBytes
            $writtenNewFiles.Add($rawDest)
            (Get-Item -LiteralPath $rawDest).IsReadOnly = $true

            Write-TextAtomic -Path $jsonDest -Content $wrapperJsonText
            $writtenNewFiles.Add($jsonDest)
            (Get-Item -LiteralPath $jsonDest).IsReadOnly = $true

            Write-TextAtomic -Path $mdDest -Content $renderedMd
            $writtenNewFiles.Add($mdDest)

            if ($Gate -eq 'B' -and $decision.verdict -ne 'REJECT') {
                $evSrc = Join-Path $resolvedCycle 'evidence\evidence-pack.json'
                $patchSrc = Join-Path $resolvedCycle 'evidence\candidate.patch'
                Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $evSrc -Label 'evidence/evidence-pack.json'
                Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $patchSrc -Label 'evidence/candidate.patch'
                $evBytes = [System.IO.File]::ReadAllBytes($evSrc)
                $patchBytes = [System.IO.File]::ReadAllBytes($patchSrc)
                $evLiveSha = Get-BytesSha256 -Bytes $evBytes
                $patchLiveSha = Get-BytesSha256 -Bytes $patchBytes
                if ($evLiveSha -ne $decision.evidence_sha256.ToUpperInvariant()) {
                    throw "Evidence pack drifted during Gate B recording ($evLiveSha != $($decision.evidence_sha256))."
                }
                $evCheckObj = Parse-JsonStrict -JsonText ([System.Text.Encoding]::UTF8.GetString($evBytes)) -Label $evSrc
                if (-not (Test-HexString $evCheckObj.patch_sha256 64) -or $patchLiveSha -ne $evCheckObj.patch_sha256.ToUpperInvariant()) {
                    throw "Archived patch integrity mismatch during Gate B recording ($patchLiveSha != $($evCheckObj.patch_sha256))."
                }
                Write-BytesAtomic -Path $evSnap -Bytes $evBytes
                $writtenNewFiles.Add($evSnap)
                (Get-Item -LiteralPath $evSnap).IsReadOnly = $true

                Write-BytesAtomic -Path $patchSnap -Bytes $patchBytes
                $writtenNewFiles.Add($patchSnap)
                (Get-Item -LiteralPath $patchSnap).IsReadOnly = $true

                # R5-M6 (Q12): Verify BOTH archived snapshots match validated digests BEFORE advancing ledgers!
                if ((Get-FileSha256Strict -FilePath $evSnap) -ne $evLiveSha -or (Get-FileSha256Strict -FilePath $patchSnap) -ne $patchLiveSha) {
                    throw "Snapshot post-write digest verification failed for Gate B Round $nextRound."
                }
            }

            if ($Gate -eq 'A') {
                $cycle.gate_a_round = $nextRound
                $cycle.gate_a_verdict = $decision.verdict
            } else {
                $cycle.gate_b_round = $nextRound
                $cycle.gate_b_verdict = $decision.verdict
            }
            $cycle.phase = $newPhase
            Write-JsonAtomic -Path $cyclePath -Obj $cycle

            $state.active_cycle.phase = $newPhase
            $state.active_cycle.gate_a_round = $cycle.gate_a_round
            $state.active_cycle.gate_a_verdict = $cycle.gate_a_verdict
            $state.active_cycle.gate_b_round = $cycle.gate_b_round
            $state.active_cycle.gate_b_verdict = $cycle.gate_b_verdict
            Write-JsonAtomic -Path $StatePath -Obj $state

            $recSha = Get-FileSha256Strict -FilePath $jsonDest
            Write-Output "[OK] Recorded Gate $Gate Round $nextRound -> verdict=$($decision.verdict) | next_phase=$newPhase"
            Write-Output "record_sha256 : $recSha"
            Write-Output "raw_sha256    : $rawHash"
        } catch {
            # R3-M1: Roll back ALL newly created artifacts AND restore BOTH ledgers on failure!
            Restore-TransactionState -BeforeImages $beforeImages -CreatedNewFiles $writtenNewFiles
            throw
        } finally {
            Exit-FlywheelLock -LockStream $lock -LockFile $LockFile
        }
        exit 0
    }

    'inspect-review' {
        if (-not (Test-StringIn $Gate @('A', 'B')) -or $Round -lt 1) {
            throw "inspect-review requires explicit -Gate A|B and -Round <int >= 1>."
        }
        $resolvedCycle = Resolve-CyclePath -Root $Root -DirArg $CycleDir
        $recPath = Join-Path $resolvedCycle ("reviews\gate-{0}-round-{1}.json" -f $Gate.ToLowerInvariant(), $Round)
        Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $recPath -Label 'inspect-review record'
        if (-not (Test-Path -LiteralPath $recPath -PathType Leaf)) {
            throw "Historical review record not found: $recPath"
        }
        $rec = Parse-JsonStrict -JsonText (Get-Content -LiteralPath $recPath -Raw -Encoding UTF8) -Label $recPath
        Write-Output "[INSPECT ONLY - NO CLEARANCE GRANTED] $recPath"
        Write-Output ("Gate={0} Round={1} Verdict={2} Model={3}/{4} RawSha256={5}" -f $rec.decision.gate, $rec.decision.round, $rec.decision.verdict, $rec.decision.reviewer_provider, $rec.decision.reviewer_model, $rec.raw_response_sha256)
        exit 0
    }

    'check-gate' {
        if (-not (Test-StringIn $Gate @('A', 'B', 'Promote'))) {
            throw "check-gate requires an explicit -Gate parameter: A, B, or Promote (no implicit default)."
        }
        if ($Round -gt 0) {
            throw "check-gate enforces latest-round authority only and rejects historical -Round selection. Use 'inspect-review' to view historical rounds."
        }
        $resolvedCycle = Resolve-CyclePath -Root $Root -DirArg $CycleDir
        $state = Read-StateStrict -Root $Root -Path $StatePath
        if ($Gate -eq 'A') {
            $res = Verify-RecordedGate -CheckoutRoot $Root -ResolvedCycleDir $resolvedCycle -State $state -GateName 'A' -CheckLiveBranch
            # R3-M2: Phase-strict Gate A clearance (blocks escalated, promotion-failed-restored, reopen-design, aborted!)
            if (-not (Test-StringIn $res.Cycle.phase @('phase-3-neon-implementation', 'phase-5-neon-rework', 'phase-6-ready-for-promotion', 'promoted-awaiting-user-merge', 'closed'))) {
                throw "Gate A clearance invalid in phase '$($res.Cycle.phase)' (fresh Gate A approval required)."
            }
            Write-Output "[GATE A PASSED] cycle=$($res.Cycle.id) round=$($res.Round) design_sha256=$($res.Record.decision.design_sha256)"
            exit 0
        } elseif ($Gate -eq 'B') {
            $res = Verify-RecordedGate -CheckoutRoot $Root -ResolvedCycleDir $resolvedCycle -State $state -GateName 'B' -CheckLiveGitAndDigests -CheckLiveBranch
            # R3-M2: Phase-strict Gate B clearance (blocks phase-5-neon-rework after reopen-rework, escalated, failed-restored!)
            if (-not (Test-StringIn $res.Cycle.phase @('phase-6-ready-for-promotion', 'promoted-awaiting-user-merge', 'closed'))) {
                throw "Gate B clearance invalid in phase '$($res.Cycle.phase)' (fresh Gate B approval required)."
            }
            Write-Output "[GATE B PASSED] cycle=$($res.Cycle.id) round=$($res.Round) candidate_sha=$($res.Record.decision.candidate_sha) stage3_sha256=$($res.Record.decision.stage3_sha256)"
            exit 0
        } else {
            $res = Verify-RecordedGate -CheckoutRoot $Root -ResolvedCycleDir $resolvedCycle -State $state -GateName 'B' -CheckLiveGitAndDigests -CheckLiveBranch
            if (-not (Test-ExactString $res.Cycle.phase 'phase-6-ready-for-promotion')) {
                throw "Promotion blocked: cycle phase is '$($res.Cycle.phase)' (must be 'phase-6-ready-for-promotion')."
            }
            if (-not [string]::IsNullOrWhiteSpace($Stage3Binary)) {
                $s3Path = Resolve-ArtifactPathStrict -Root $Root -ResolvedCycleDir $resolvedCycle -RelOrAbs $Stage3Binary -Label 'stage3_binary' -AllowExternalPath
                [AetherFlywheelGuardV17]::AssertValidPe64($s3Path)
                $liveS3 = Get-FileSha256Strict -FilePath $s3Path
                if ($liveS3 -ne $res.Record.decision.stage3_sha256.ToUpperInvariant()) {
                    throw "Stage-3 binary drift: live SHA-256 ($liveS3) != Astra-approved stage3_sha256 ($($res.Record.decision.stage3_sha256))."
                }
            }
            Write-Output "[PROMOTE GATE PASSED] cycle=$($res.Cycle.id) GateA=R$($res.Record.decision.gate_a_round) GateB=R$($res.Round) candidate_sha=$($res.Record.decision.candidate_sha)"
            exit 0
        }
    }

    'promote' {
        if ([string]::IsNullOrWhiteSpace($Stage3Binary)) {
            throw "promote requires -Stage3Binary <path to verified Stage-3 binary>."
        }
        if ($Round -gt 0) {
            throw "promote enforces latest-round authority only and rejects historical -Round selection."
        }
        $resolvedCycle = Resolve-CyclePath -Root $Root -DirArg $CycleDir
        $s3Full = Resolve-ArtifactPathStrict -Root $Root -ResolvedCycleDir $resolvedCycle -RelOrAbs $Stage3Binary -Label 'stage3_binary' -AllowExternalPath
        $tgtFull = Join-Path $Root 'bin\aether.exe'

        $lock = $null
        if ($DryRun) {
            Assert-UnlockedForDryRun -Root $Root -LockFile $LockFile
        } else {
            $lock = Enter-FlywheelLock -Root $Root -LockFile $LockFile
        }

        $swapped = $false
        $restoredOk = $true
        $priorHash = ''
        $priorBytes = $null
        $backupPath = ''
        $approvedS3 = ''
        $candidateShaForRec = ''
        $attemptId = 0
        $attemptGbRound = 0
        $attemptGbRecordSha = ''
        $attemptStartedIso = ''
        $attemptsPath = Join-Path $resolvedCycle 'promotion-attempts.json'
        $existingAttempts = @()
        $promoDir = Join-Path $resolvedCycle 'promotion'
        $promoResultPath = Join-Path $promoDir 'promotion-result.json'
        $preSwapIntentBefore = $null
        $auditExit = 1
        $tmpSwap = ''
        $tmpRestore = ''
        $tmpAuditScript = Join-Path ([System.IO.Path]::GetTempPath()) ("aether_verified_audit_$PID.$([guid]::NewGuid().ToString('N')).ps1")
        $protectedBackupPath = Join-Path ([System.IO.Path]::GetTempPath()) ("aether_protected_prior_$PID.$([guid]::NewGuid().ToString('N')).bak")

        try {
            $state = Read-StateStrict -Root $Root -Path $StatePath
            $res = Verify-RecordedGate -CheckoutRoot $Root -ResolvedCycleDir $resolvedCycle -State $state -GateName 'B' -CheckLiveGitAndDigests -CheckLiveBranch
            if (-not (Test-ExactString $res.Cycle.phase 'phase-6-ready-for-promotion')) {
                throw "Promotion blocked: cycle phase is '$($res.Cycle.phase)' (must be 'phase-6-ready-for-promotion')."
            }
            # R6-M4 (R06): Pre-publication chronology check before -DryRun exit or swap!
            $promoNowUtc = (Get-Date).ToUniversalTime()
            if ($promoNowUtc -lt $res.LastEventTs) {
                throw "Chronology violation: current UTC clock ($($promoNowUtc.ToString('o'))) predates latest persisted cycle event ($($res.LastEventTs.ToString('o'))). Refusing to start promotion."
            }

            [AetherFlywheelGuardV17]::AssertValidPe64($s3Full)
            $liveS3 = Get-FileSha256Strict -FilePath $s3Full
            $approvedS3 = $res.Record.decision.stage3_sha256.ToUpperInvariant()
            $candidateShaForRec = $res.Record.decision.candidate_sha
            $attemptGbRound = [int]$res.Round
            $attemptGbRecordSha = [string]$res.RecordSha256
            if ($liveS3 -ne $approvedS3) {
                throw "Stage-3 binary SHA-256 ($liveS3) != Astra-approved stage3_sha256 ($approvedS3)."
            }
            if (-not (Test-Path -LiteralPath $tgtFull -PathType Leaf)) {
                throw "Designated target binary missing: $tgtFull"
            }
            # R8-B5 & R8-M3: Verify committed candidate & live bin/aether.exe are valid PE64 matching frozen prior_binary_sha256 AND tracked Git index is intact BEFORE DryRun exit or intent writes!
            $null = Assert-PriorBinaryPreserved -CheckoutRoot $Root -CommitSha $candidateShaForRec -ExpectedPriorSha $res.Cycle.prior_binary_sha256 -CheckLiveTarget
            Assert-TargetBinaryIndexIntact -Root $Root -CandidateSha $candidateShaForRec
            # R5-M1 (Q11b), R5-M2 (Q05) & R6-B7 (R04): Preflight physical containment, destination file types & durable attempt uniqueness BEFORE swap!
            Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $tgtFull -Label 'bin/aether.exe'
            Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $attemptsPath -Label 'promotion-attempts.json'
            if (Test-Path -LiteralPath $attemptsPath -PathType Container) {
                throw "Corrupt promotion-attempts.json path: '$attemptsPath' is a directory."
            }
            $existingAttempts = @($res.PromotionAttempts)
            foreach ($ea in $existingAttempts) {
                if ([long]$ea.gate_b_round -eq $attemptGbRound) {
                    throw "Promotion blocked: Gate B Round $attemptGbRound already has a recorded promotion attempt (#$($ea.attempt_id), outcome=$($ea.outcome)). Fresh recovery + Gate B approval required."
                }
            }
            $attemptId = $existingAttempts.Count + 1

            Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $promoDir -Label 'promotion directory'
            if ((Test-Path -LiteralPath $promoDir) -and -not (Test-Path -LiteralPath $promoDir -PathType Container)) {
                throw "Corrupt promotion path: '$promoDir' exists as a file, not a directory."
            }
            foreach ($destName in @('promotion-result.json', 'prior-aether.exe.bak', 'post-promotion-audit.log')) {
                $dp = Join-Path $promoDir $destName
                Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $dp -Label "promotion/$destName"
                if (Test-Path -LiteralPath $dp -PathType Container) {
                    throw "Promotion destination conflict: '$dp' is a directory, not a regular file."
                }
            }
            # R3-B5 & R4-M3: Verify audit script is clean & matches committed candidate blob!
            $verifiedAudit = Get-VerifiedCommittedAudit -CheckoutRoot $Root -CandidateSha $candidateShaForRec

            $priorBytes = [System.IO.File]::ReadAllBytes($tgtFull)
            [AetherFlywheelGuardV17]::AssertValidPe64Bytes($priorBytes, $tgtFull)
            $priorHash = Get-BytesSha256 -Bytes $priorBytes
            if ($priorHash -ne $res.Cycle.prior_binary_sha256.ToUpperInvariant()) {
                throw "Prior binary violation: live bin/aether.exe ($priorHash) != frozen prior_binary_sha256 ($($res.Cycle.prior_binary_sha256))."
            }
            if ($DryRun) {
                Write-Output "[DRY-RUN] Promotion prechecks PASSED for $($res.Cycle.id): target=$tgtFull (prior=$priorHash -> stage3=$approvedS3), verified_audit_sha256=$($verifiedAudit.CommittedSha)"
                exit 0
            }

            # R4-B5 (P20): Capture exact pre-swap ledger digests so any mid-audit ledger mutation triggers rollback!
            $cycleJsonPath = Join-Path $resolvedCycle 'cycle.json'
            $preSwapStateSha = Get-FileSha256Strict -FilePath $StatePath
            $preSwapCycleSha = Get-FileSha256Strict -FilePath $cycleJsonPath

            New-Item -ItemType Directory -Path $promoDir -Force | Out-Null
            Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $promoDir -Label 'promotion directory'
            $backupPath = Join-Path $promoDir 'prior-aether.exe.bak'

            # R8-M1: Snapshot before-images of backup, promotion-attempts.json & promotion-result.json so ANY pre-swap I/O failure (e.g. read handle on Round 1 receipt!) restores the exact prior pair atomically!
            $preSwapIntentBefore = Capture-BeforeImages -Paths @($backupPath, $attemptsPath, $promoResultPath)

            # R5-B4 (Q04): Persist BOTH an isolated out-of-tree protected backup AND the canonical in-cycle backup, verifying BOTH hashes!
            Write-BytesAtomic -Path $protectedBackupPath -Bytes $priorBytes
            if ((Get-FileSha256Strict -FilePath $protectedBackupPath) -ne $priorHash) {
                throw "Protected backup integrity verification failed. Aborting before swap."
            }
            Write-BytesAtomic -Path $backupPath -Bytes $priorBytes
            $backupHash = Get-FileSha256Strict -FilePath $backupPath
            if ($backupHash -ne $priorHash) {
                throw "Backup integrity verification failed ($backupHash != $priorHash). Aborting before swap."
            }

            # R5-M2 (Q05), R6-B7 (R04), R6-B8 (R13) & R6-M5 (R17): Persist independently durable cycle-root attempt entry AND disjoint IN_PROGRESS receipt BEFORE touching bin/aether.exe!
            $attemptStartedIso = (Get-Date).ToUniversalTime().ToString('o')
            $inProgAttempt = [ordered]@{
                schema_version       = '2.0.0'
                attempt_id           = $attemptId
                cycle_id             = $res.Cycle.id
                gate_b_round         = $attemptGbRound
                gate_b_record_sha256 = $attemptGbRecordSha
                candidate_sha        = $candidateShaForRec
                attempted_sha256     = $approvedS3
                prior_sha256         = $priorHash
                started_at_utc       = $attemptStartedIso
                outcome              = 'IN_PROGRESS'
            }
            $attListPre = New-Object System.Collections.Generic.List[object]
            foreach ($ea in $existingAttempts) { $attListPre.Add($ea) }
            $attListPre.Add($inProgAttempt)
            Write-JsonAtomic -Path $attemptsPath -Obj @($attListPre.ToArray())
            $inProgAttemptsSha = Get-FileSha256Strict -FilePath $attemptsPath

            $inProgRec = [ordered]@{
                schema_version       = '2.0.0'
                status               = 'IN_PROGRESS'
                timestamp_utc        = $attemptStartedIso
                cycle_id             = $res.Cycle.id
                attempt_id           = $attemptId
                gate_b_round         = $attemptGbRound
                gate_b_record_sha256 = $attemptGbRecordSha
                candidate_sha        = $candidateShaForRec
                attempted_sha256     = $approvedS3
                prior_sha256         = $priorHash
            }
            Write-JsonAtomic -Path $promoResultPath -Obj $inProgRec
            $inProgReceiptSha = Get-FileSha256Strict -FilePath $promoResultPath

            # Write verified committed audit bytes to isolated temp script so executed bytes == committed bytes!
            Write-BytesAtomic -Path $tmpAuditScript -Bytes $verifiedAudit.CommittedBytes

            # === BEGIN TRANSACTIONAL SWAP INTERVAL (R2-B6, R3-B5, R4-B5, R4-M4, R5-B3..B5, R6-B2, R6-B4..B8, R6-m1, R8-M1..M3) ===
            $preSwapIntentBefore = $null
            $tmpSwap = "$tgtFull.swap.$PID.$([guid]::NewGuid().ToString('N'))"
            Copy-Item -LiteralPath $s3Full -Destination $tmpSwap -Force
            [System.IO.File]::Move($tmpSwap, $tgtFull, $true)
            $tmpSwap = '' # Consumed cleanly by atomic Move!
            $swapped = $true

            $swappedHash = Get-FileSha256Strict -FilePath $tgtFull
            if ($swappedHash -ne $approvedS3) {
                throw "Post-swap hash mismatch ($swappedHash != $approvedS3)."
            }

            $auditLog = Join-Path $promoDir 'post-promotion-audit.log'
            $auditText = ''
            Push-Location $Root
            try {
                $prevEap = $ErrorActionPreference
                $ErrorActionPreference = 'Continue'
                try {
                    $auditOut = & pwsh -NoProfile -ExecutionPolicy Bypass -File $tmpAuditScript 2>&1
                    $auditExit = if ($null -eq $LASTEXITCODE) { 1 } else { [int]$LASTEXITCODE }
                    $auditText = ($auditOut | Out-String)
                } catch {
                    $auditExit = 1
                    $auditText = "Post-promotion audit threw exception: $_`n"
                } finally {
                    $ErrorActionPreference = $prevEap
                }
            } finally {
                Pop-Location
            }
            # R7-M2: Revalidate physical containment from FROZEN checkout root ($Root) BEFORE writing post-promotion-audit.log (blocks redirected docs/flywheel/cycles ancestor!)
            Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $resolvedCycle -Label 'post-audit cycle directory'
            Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $promoDir -Label 'post-audit promotion directory'
            Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $auditLog -Label 'promotion/post-promotion-audit.log'
            Write-TextAtomic -Path $auditLog -Content $auditText

            if ($auditExit -ne 0) {
                throw "Post-promotion audit failed with exit code $auditExit."
            }
            # R4-M4 (P05), R5-B3 (Q03), R6-B2 (R01) & R7-B2: Require anchored whole-line positive audit verdict with ZERO failure tokens!
            $auditSummary = Assert-PostAuditLogPassed -AuditText $auditText -Label $auditLog

            # R5-M1 (Q11b), R5-B4 (Q04) & R7-M2: Re-verify physical containment from frozen checkout root AND intact canonical prior-aether.exe.bak BEFORE publishing PROMOTED!
            Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $tgtFull -Label 'bin/aether.exe'
            Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $resolvedCycle -Label 'post-audit cycle directory'
            Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $promoDir -Label 'promotion directory'
            Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $backupPath -Label 'promotion/prior-aether.exe.bak'
            if (-not (Test-Path -LiteralPath $backupPath -PathType Leaf)) {
                throw "Post-audit prior backup missing: '$backupPath'."
            }
            $postBackupHash = Get-FileSha256Strict -FilePath $backupPath
            if ($postBackupHash -ne $priorHash) {
                throw "Post-audit prior backup tampering detected ($postBackupHash != $priorHash)."
            }

            # R3-B5, R4-B5 (P03, P20), R5-B5 (Q09) & R6-B4 (R05): Post-audit checkout, target binary, HEAD, ordinal branch, audit-script, dirty-tree & ledger invariance!
            $postAuditHash = Get-FileSha256Strict -FilePath $tgtFull
            if ($postAuditHash -ne $approvedS3) {
                throw "Post-audit target binary drift detected ($postAuditHash != $approvedS3)."
            }
            $postHead = Invoke-GitStrict -Root $Root -GitArgs @('rev-parse', 'HEAD')
            if ($postHead.ToLowerInvariant() -ne $candidateShaForRec.ToLowerInvariant()) {
                throw "Post-audit HEAD drift detected: HEAD ($postHead) != approved candidate_sha ($candidateShaForRec)."
            }
            $expectedBranchPost = "flywheel/$($res.Cycle.id)"
            $postBranch = Invoke-GitStrict -Root $Root -GitArgs @('rev-parse', '--abbrev-ref', 'HEAD')
            if (-not (Test-ExactString $postBranch $expectedBranchPost)) {
                throw "Post-audit branch drift detected: branch '$postBranch' != required '$expectedBranchPost'."
            }
            $null = Get-VerifiedCommittedAudit -CheckoutRoot $Root -CandidateSha $candidateShaForRec
            # R8-M3: Verify tracked Git index entry for bin/aether.exe survived audit intact (blocks git rm --cached!)
            Assert-TargetBinaryIndexIntact -Root $Root -CandidateSha $candidateShaForRec
            $postDirty = @(Get-NonCycleDirtyFiles -Root $Root -CycleId $res.Cycle.id -AllowPromotedTargetBinary)
            if ($postDirty.Count -gt 0) {
                throw "Post-audit unexpected source modification detected: $($postDirty -join '; ')"
            }
            # R4-B5 (P20) & R8-M2: Verify physical containment from frozen checkout root BEFORE reading ledgers, AND verify zero mutation during audit!
            Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $StatePath -Label 'post-audit STATE.json'
            Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $cycleJsonPath -Label 'post-audit cycle.json'
            if ((Get-FileSha256Strict -FilePath $StatePath) -ne $preSwapStateSha -or (Get-FileSha256Strict -FilePath $cycleJsonPath) -ne $preSwapCycleSha) {
                throw "Post-audit ledger tampering detected: STATE.json or cycle.json was modified during post-promotion audit."
            }
            $statePost = Read-StateStrict -Root $Root -Path $StatePath
            $cyclePost = Read-CycleStrict -CheckoutRoot $Root -ResolvedCycleDir $resolvedCycle
            if (-not (Test-ExactString $cyclePost.phase 'phase-6-ready-for-promotion') -or -not (Test-ExactString $statePost.active_cycle.phase 'phase-6-ready-for-promotion')) {
                throw "Post-audit authorization phase drift detected (expected phase-6-ready-for-promotion)."
            }
            Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $attemptsPath -Label 'promotion-attempts.json'
            if (-not (Test-Path -LiteralPath $attemptsPath -PathType Leaf) -or (Get-FileSha256Strict -FilePath $attemptsPath) -ne $inProgAttemptsSha) {
                throw "Post-audit promotion-attempts.json tampering detected during audit."
            }
            Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $promoResultPath -Label 'promotion/promotion-result.json'
            if (-not (Test-Path -LiteralPath $promoResultPath -PathType Leaf) -or (Get-FileSha256Strict -FilePath $promoResultPath) -ne $inProgReceiptSha) {
                throw "Post-audit promotion receipt tampering detected (IN_PROGRESS transaction receipt modified during audit)."
            }
            $null = Verify-RecordedGate -CheckoutRoot $Root -ResolvedCycleDir $resolvedCycle -State $statePost -GateName 'B' -CheckLiveBranch -AllowActiveInProgressPromotion

            $auditLogSha = Get-FileSha256Strict -FilePath $auditLog
            $promotedUtc = (Get-Date).ToUniversalTime()
            $attStartDt = Parse-UtcTimestamp $attemptStartedIso
            if ($promotedUtc -lt $attStartDt) {
                throw "Chronology violation: promotion finish clock ($($promotedUtc.ToString('o'))) predates attempt start ($attemptStartedIso)."
            }
            $promotedIso = $promotedUtc.ToString('o')
            $okRec = [ordered]@{
                schema_version           = '2.0.0'
                status                   = 'PROMOTED'
                timestamp_utc            = $promotedIso
                cycle_id                 = $cyclePost.id
                attempt_id               = $attemptId
                gate_b_round             = $attemptGbRound
                gate_b_record_sha256     = $attemptGbRecordSha
                candidate_sha            = $candidateShaForRec
                promoted_sha256          = $approvedS3
                prior_sha256             = $priorHash
                backup_file              = 'promotion/prior-aether.exe.bak'
                post_audit_script        = $verifiedAudit.RelPath
                post_audit_script_sha256 = $verifiedAudit.CommittedSha
                post_audit_exit          = 0
                post_audit_summary       = $auditSummary
                post_audit_log           = 'promotion/post-promotion-audit.log'
                post_audit_log_sha256    = $auditLogSha
                astra_thread_id          = $res.Record.provenance.t3_child_thread_id
                astra_raw_sha256         = $res.Record.raw_response_sha256
            }
            $okAttempt = [ordered]@{
                schema_version       = '2.0.0'
                attempt_id           = $attemptId
                cycle_id             = $cyclePost.id
                gate_b_round         = $attemptGbRound
                gate_b_record_sha256 = $attemptGbRecordSha
                candidate_sha        = $candidateShaForRec
                attempted_sha256     = $approvedS3
                prior_sha256         = $priorHash
                started_at_utc       = $attemptStartedIso
                finished_at_utc      = $promotedIso
                outcome              = 'PROMOTED'
            }
            $attListOk = New-Object System.Collections.Generic.List[object]
            foreach ($ea in $existingAttempts) { $attListOk.Add($ea) }
            $attListOk.Add($okAttempt)

            # R4-M1 (P04) & R8-M2: Revalidate physical containment right BEFORE publication and snapshot before-images so a locked STATE.json rolls back atomically!
            Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $promoResultPath -Label 'publish promotion-result.json'
            Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $attemptsPath -Label 'publish promotion-attempts.json'
            Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $cycleJsonPath -Label 'publish cycle.json'
            Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $StatePath -Label 'publish STATE.json'
            $pubBefore = Capture-BeforeImages -Paths @($attemptsPath, $cycleJsonPath, $StatePath)
            try {
                Write-JsonAtomic -Path $promoResultPath -Obj $okRec
                Write-JsonAtomic -Path $attemptsPath -Obj @($attListOk.ToArray())
                $cyclePost.phase = 'promoted-awaiting-user-merge'
                Write-JsonAtomic -Path $cycleJsonPath -Obj $cyclePost
                $statePost.active_cycle.phase = 'promoted-awaiting-user-merge'
                Write-JsonAtomic -Path $StatePath -Obj $statePost
            } catch {
                Restore-TransactionState -BeforeImages $pubBefore -CreatedNewFiles $null
                throw
            }

            $swapped = $false # Transaction committed cleanly!
            Write-Output "[PROMOTED] Replaced $tgtFull (SHA-256=$approvedS3), verified committed audit PASS ($auditSummary), awaiting User approval for closeout/merge."
        } catch {
            $failReason = "$($_.Exception.Message)"
            if ($swapped) {
                $restoredOk = $false
                $restoredHash = 'RESTORE_FAILED'
                # R6-B5 (R09) & R6-B6 (R02): Treat EVERY restoration source independently with local error handling; prefer verified in-memory image first!
                try {
                    Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $tgtFull -Label 'rollback bin/aether.exe'
                    $restoreBytesToUse = $null
                    if ($null -ne $priorBytes) {
                        try {
                            if ((Get-BytesSha256 -Bytes $priorBytes) -eq $priorHash) {
                                $restoreBytesToUse = $priorBytes
                            }
                        } catch {}
                    }
                    if ($null -eq $restoreBytesToUse) {
                        try {
                            if ((Test-Path -LiteralPath $protectedBackupPath -PathType Leaf) -and (Get-FileSha256Strict -FilePath $protectedBackupPath) -eq $priorHash) {
                                $restoreBytesToUse = [System.IO.File]::ReadAllBytes($protectedBackupPath)
                            }
                        } catch {}
                    }
                    if ($null -eq $restoreBytesToUse) {
                        try {
                            Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $backupPath -Label 'rollback prior-aether.exe.bak'
                            if ((Test-Path -LiteralPath $backupPath -PathType Leaf) -and (Get-FileSha256Strict -FilePath $backupPath) -eq $priorHash) {
                                $restoreBytesToUse = [System.IO.File]::ReadAllBytes($backupPath)
                            }
                        } catch {}
                    }
                    if ($null -eq $restoreBytesToUse) {
                        throw "No verified prior binary backup source available."
                    }
                    $tmpRestore = "$tgtFull.restore.$PID.$([guid]::NewGuid().ToString('N'))"
                    [System.IO.File]::WriteAllBytes($tmpRestore, $restoreBytesToUse)
                    [System.IO.File]::Move($tmpRestore, $tgtFull, $true)
                    $tmpRestore = '' # Consumed cleanly by atomic Move!
                    $restoredHash = Get-FileSha256Strict -FilePath $tgtFull
                    $restoredOk = ($restoredHash -eq $priorHash)
                    # Best-effort repair of canonical on-disk backup ONLY if physical containment passes AND bytes are damaged (never writes through a junction, ignores sharing lock!)
                    if ($restoredOk -and $null -ne $restoreBytesToUse) {
                        try {
                            Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $resolvedCycle -Label 'rollback cycle dir'
                            Assert-PhysicalPathInsideRoot -BaseRoot $resolvedCycle -TargetPath $promoDir -Label 'rollback promotion dir'
                            Assert-PhysicalPathInsideRoot -BaseRoot $resolvedCycle -TargetPath $backupPath -Label 'rollback backup repair'
                            if (Test-Path -LiteralPath $promoDir -PathType Container) {
                                $needRepair = $true
                                if (Test-Path -LiteralPath $backupPath -PathType Leaf) {
                                    try {
                                        if ((Get-FileSha256Strict -FilePath $backupPath) -eq $priorHash) { $needRepair = $false }
                                    } catch {
                                        # Locked canonical backup (R09): skip repair without affecting verified restoration!
                                        $needRepair = $false
                                    }
                                }
                                if ($needRepair) {
                                    Write-BytesAtomic -Path $backupPath -Bytes $restoreBytesToUse
                                }
                            }
                        } catch {}
                    }
                } catch {
                    $restoredOk = $false
                }

                $nextFailPhase = if ($restoredOk) { 'promotion-failed-restored' } else { 'promotion-restore-corrupt' }
                $failStatus = if ($restoredOk) { 'FAILED_RESTORED' } else { 'FAILED_RESTORE_CORRUPT' }
                $failNowIso = (Get-Date).ToUniversalTime().ToString('o')
                if (-not [string]::IsNullOrEmpty($attemptStartedIso)) {
                    $stDt = Parse-UtcTimestamp $attemptStartedIso
                    $fnDt = Parse-UtcTimestamp $failNowIso
                    if ($fnDt -lt $stDt) { $failNowIso = $attemptStartedIso }
                }

                # R5-M2 (Q05) & R6-B6 (R02): Revalidate physical containment from frozen checkout BEFORE writing receipt (NEVER write through a junction!)
                $receiptPersisted = $false
                $receiptErr = ''
                try {
                    Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $resolvedCycle -Label 'rollback cycle dir'
                    Assert-PhysicalPathInsideRoot -BaseRoot $resolvedCycle -TargetPath $promoDir -Label 'rollback promotion dir'
                    Assert-PhysicalPathInsideRoot -BaseRoot $resolvedCycle -TargetPath $promoResultPath -Label 'rollback promotion-result.json'
                    if (-not (Test-Path -LiteralPath $promoDir -PathType Container)) {
                        throw "Canonical promotion directory '$promoDir' is missing or not a directory."
                    }
                    if (Test-Path -LiteralPath $promoResultPath -PathType Container) {
                        throw "Cannot write promotion-result.json: path is a directory."
                    }
                    $failRec = [ordered]@{
                        schema_version       = '2.0.0'
                        status               = $failStatus
                        timestamp_utc        = $failNowIso
                        cycle_id             = (Split-Path -Leaf $resolvedCycle)
                        attempt_id           = $attemptId
                        gate_b_round         = $attemptGbRound
                        gate_b_record_sha256 = $attemptGbRecordSha
                        candidate_sha        = $candidateShaForRec
                        attempted_sha256     = $approvedS3
                        prior_sha256         = $priorHash
                        restored_sha256      = $restoredHash
                        restored_verified    = $restoredOk
                        failure_reason       = $failReason
                        post_audit_exit      = $auditExit
                    }
                    Write-JsonAtomic -Path $promoResultPath -Obj $failRec
                    $receiptPersisted = $true
                } catch {
                    $receiptPersisted = $false
                    $receiptErr = "$($_.Exception.Message)"
                }

                # R6-B7 (R04), R7-M1 & R7-M2: Persist durable attempt outcome to cycle-root promotion-attempts.json AND track exact persistence status without swallowing I/O errors!
                $attOutcome = if (-not $restoredOk) {
                    'FAILED_RESTORE_CORRUPT'
                } elseif ($receiptPersisted) {
                    'FAILED_RESTORED'
                } else {
                    'FAILED_RESTORED_RECEIPT_UNPERSISTED'
                }
                $attemptPersisted = $false
                $attemptErr = ''
                try {
                    Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $resolvedCycle -Label 'rollback cycle dir'
                    Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $attemptsPath -Label 'rollback promotion-attempts.json'
                    $failAttempt = [ordered]@{
                        schema_version       = '2.0.0'
                        attempt_id           = $attemptId
                        cycle_id             = (Split-Path -Leaf $resolvedCycle)
                        gate_b_round         = $attemptGbRound
                        gate_b_record_sha256 = $attemptGbRecordSha
                        candidate_sha        = $candidateShaForRec
                        attempted_sha256     = $approvedS3
                        prior_sha256         = $priorHash
                        started_at_utc       = $attemptStartedIso
                        finished_at_utc      = $failNowIso
                        outcome              = $attOutcome
                        restored_verified    = $restoredOk
                        restored_sha256      = $restoredHash
                        failure_reason       = $failReason
                        post_audit_exit      = $auditExit
                    }
                    $attListFail = New-Object System.Collections.Generic.List[object]
                    foreach ($ea in $existingAttempts) { $attListFail.Add($ea) }
                    $attListFail.Add($failAttempt)
                    Write-JsonAtomic -Path $attemptsPath -Obj @($attListFail.ToArray())
                    $attemptPersisted = $true
                } catch {
                    $attemptPersisted = $false
                    $attemptErr = "$($_.Exception.Message)"
                }

                # R4-M1 (P04), R5-M2 (Q05), R6-B6 (R02) & R7-M1: Update cycle.json & STATE.json atomically ONLY when BOTH receipt & attempt persisted (or on CRITICAL corrupt), after containment check!
                if (($receiptPersisted -and $attemptPersisted) -or -not $restoredOk) {
                    $rbCyclePath = Join-Path $resolvedCycle 'cycle.json'
                    $rbBefore = $null
                    try {
                        Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $rbCyclePath -Label 'rollback cycle.json'
                        Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $StatePath -Label 'rollback STATE.json'
                        $rbBefore = Capture-BeforeImages -Paths @($rbCyclePath)
                        $cNow = Read-CycleStrict -CheckoutRoot $Root -ResolvedCycleDir $resolvedCycle
                        $sNow = Read-StateStrict -Root $Root -Path $StatePath
                        $cNow.phase = $nextFailPhase
                        Write-JsonAtomic -Path $rbCyclePath -Obj $cNow
                        if ($null -ne $sNow.active_cycle) {
                            $sNow.active_cycle.phase = $nextFailPhase
                            Write-JsonAtomic -Path $StatePath -Obj $sNow
                        }
                    } catch {
                        Restore-TransactionState -BeforeImages $rbBefore -CreatedNewFiles $null
                    }
                }

                if (-not $restoredOk) {
                    Write-Output "[CRITICAL - RESTORE CORRUPT] Promotion failed ($failReason) AND prior binary restoration failed (hash=$restoredHash != $priorHash)! Verified recovery backup preserved at: $protectedBackupPath"
                    exit 6
                }
                if (-not $receiptPersisted -and -not $attemptPersisted) {
                    Write-Output "[PROMOTION FAILED -> RESTORED (METADATA UNPERSISTED - SURVIVING IN_PROGRESS INTENT)] $failReason Restored prior binary ($restoredHash), but BOTH promotion-result.json ($receiptErr) and promotion-attempts.json ($attemptErr) failed to persist final outcome (surviving IN_PROGRESS intent blocks reuse). Clear conflict/redirection and run recover."
                    exit 5
                }
                if (-not $receiptPersisted) {
                    Write-Output "[PROMOTION FAILED -> RESTORED (RECEIPT WRITE FAILED)] $failReason Restored prior binary ($restoredHash), recorded durable attempt #$attemptId in promotion-attempts.json, but failed to persist promotion-result.json ($receiptErr). Clear conflict and run recover."
                    exit 5
                }
                if (-not $attemptPersisted) {
                    Write-Output "[PROMOTION FAILED -> RESTORED (ATTEMPT JOURNAL WRITE FAILED)] $failReason Restored prior binary ($restoredHash), persisted FAILED_RESTORED in promotion-result.json, but failed to persist final outcome in promotion-attempts.json ($attemptErr; surviving IN_PROGRESS intent blocks reuse). Release lock/conflict and run recover."
                    exit 5
                }
                Write-Output "[PROMOTION FAILED -> RESTORED] $failReason Restored prior binary and verified SHA-256=$restoredHash. Merge/closeout PROHIBITED."
                exit 5
            }
            # R8-M1: If a pre-swap write failed (e.g. read handle on prior promotion-result.json), atomically restore backup/journal/receipt to exact pre-call bytes!
            if ($null -ne $preSwapIntentBefore) {
                Restore-TransactionState -BeforeImages $preSwapIntentBefore -CreatedNewFiles $null
            }
            throw
        } finally {
            # R6-m1 (R03): ALWAYS clean up unconsumed swap & restore temporary files so working tree stays clean!
            if (-not [string]::IsNullOrWhiteSpace($tmpSwap) -and (Test-Path -LiteralPath $tmpSwap -PathType Leaf)) {
                Remove-Item -LiteralPath $tmpSwap -Force -ErrorAction SilentlyContinue
            }
            if (-not [string]::IsNullOrWhiteSpace($tmpRestore) -and (Test-Path -LiteralPath $tmpRestore -PathType Leaf)) {
                Remove-Item -LiteralPath $tmpRestore -Force -ErrorAction SilentlyContinue
            }
            if (Test-Path -LiteralPath $tmpAuditScript) { Remove-Item -LiteralPath $tmpAuditScript -Force -ErrorAction SilentlyContinue }
            # R6-B5: Preserve verified protected backup on genuine restore corruption (exit 6); delete otherwise!
            if (($restoredOk -or -not $swapped) -and (Test-Path -LiteralPath $protectedBackupPath)) {
                Remove-Item -LiteralPath $protectedBackupPath -Force -ErrorAction SilentlyContinue
            }
            Exit-FlywheelLock -LockStream $lock -LockFile $LockFile
        }
        exit 0
    }

    'closeout' {
        if ([string]::IsNullOrWhiteSpace($UserApprovalNote)) {
            throw "closeout requires non-empty -UserApprovalNote documenting human authorization."
        }
        $resolvedCycle = Resolve-CyclePath -Root $Root -DirArg $CycleDir
        $cyclePath = Join-Path $resolvedCycle 'cycle.json'
        $lock = $null
        if ($DryRun) { Assert-UnlockedForDryRun -Root $Root -LockFile $LockFile } else { $lock = Enter-FlywheelLock -Root $Root -LockFile $LockFile }
        $beforeImages = $null
        try {
            $state = Read-StateStrict -Root $Root -Path $StatePath
            $cycle = Read-CycleStrict -CheckoutRoot $Root -ResolvedCycleDir $resolvedCycle
            $histAll = Assert-FullCycleIntegrity -CheckoutRoot $Root -ResolvedCycleDir $resolvedCycle -State $state -Cycle $cycle -CheckLiveBranch
            if (-not (Test-ExactString $cycle.phase 'promoted-awaiting-user-merge')) {
                throw "Cannot closeout cycle '$($cycle.id)' from phase '$($cycle.phase)' (must be 'promoted-awaiting-user-merge')."
            }

            # R6-M4 (R06): Pre-publication chronology check before -DryRun exit or closeout!
            $closedAtUtc = (Get-Date).ToUniversalTime()
            if ($closedAtUtc -lt $histAll.LastEventTs) {
                throw "Chronology violation: current UTC clock ($($closedAtUtc.ToString('o'))) predates latest persisted cycle event ($($histAll.LastEventTs.ToString('o'))). Refusing closeout."
            }

            # R3-B6 & R4-B6 (P02): Independently re-verify Gate A + Gate B, candidate HEAD, clean tree (no hidden index flags!), canonical audit log & prior backup!
            $gbRes = Verify-RecordedGate -CheckoutRoot $Root -ResolvedCycleDir $resolvedCycle -State $state -GateName 'B' -CheckLiveBranch
            $gbDec = $gbRes.Record.decision
            $gbProv = $gbRes.Record.provenance

            $liveHead = Invoke-GitStrict -Root $Root -GitArgs @('rev-parse', 'HEAD')
            if ($liveHead.ToLowerInvariant() -ne $gbDec.candidate_sha.ToLowerInvariant()) {
                throw "Cannot closeout: live HEAD ($liveHead) != approved Gate B candidate_sha ($($gbDec.candidate_sha))."
            }
            # R8-M3: Verify tracked Git index entry for bin/aether.exe matches committed candidate mode & blob OID!
            Assert-TargetBinaryIndexIntact -Root $Root -CandidateSha $gbDec.candidate_sha
            $dirtyPost = @(Get-NonCycleDirtyFiles -Root $Root -CycleId $cycle.id -AllowPromotedTargetBinary)
            if ($dirtyPost.Count -gt 0) {
                throw "Cannot closeout: unexpected uncommitted changes outside bin/aether.exe and cycle metadata: $($dirtyPost -join '; ')"
            }

            $promoDirClose = Join-Path $resolvedCycle 'promotion'
            $promoPath = Join-Path $promoDirClose 'promotion-result.json'
            Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $promoDirClose -Label 'promotion directory'
            Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $promoPath -Label 'promotion/promotion-result.json'
            if (-not (Test-Path -LiteralPath $promoPath -PathType Leaf)) {
                throw "Promotion receipt missing: $promoPath"
            }
            $promoRaw = Get-Content -LiteralPath $promoPath -Raw -Encoding UTF8
            $promo = Parse-JsonStrict -JsonText $promoRaw -Label $promoPath
            $latestAttClose = if ($histAll.PromotionAttempts.Count -ge 1) { $histAll.PromotionAttempts[$histAll.PromotionAttempts.Count - 1] } else { $null }
            $latestGbHistClose = $histAll.HistoryB.Records[$histAll.HistoryB.MaxRound - 1]
            $null = Assert-PromotionReceiptDisjointStrict -Promo $promo -PromoRawJson $promoRaw -Cycle $cycle -GbHistRecord $latestGbHistClose -Attempt $latestAttClose
            if (-not (Test-ExactString $promo.status 'PROMOTED')) {
                throw "Cannot closeout: promotion-result.json status invalid (status=$($promo.status))."
            }
            $null = Invoke-GitStrict -Root $Root -GitArgs @('cat-file', '-e', "$($promo.candidate_sha)^{commit}")
            if (-not (Test-ExactString $promo.backup_file 'promotion/prior-aether.exe.bak')) {
                throw "Cannot closeout: promotion-result.json backup_file must be canonical 'promotion/prior-aether.exe.bak' (got '$($promo.backup_file)')."
            }
            $canonBackupPath = Join-Path $promoDirClose 'prior-aether.exe.bak'
            Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $canonBackupPath -Label 'promotion/prior-aether.exe.bak'
            if (-not (Test-Path -LiteralPath $canonBackupPath -PathType Leaf)) {
                throw "Cannot closeout: canonical prior binary backup missing: $canonBackupPath"
            }
            $liveBackupSha = Get-FileSha256Strict -FilePath $canonBackupPath
            if ($liveBackupSha -ne $promo.prior_sha256.ToUpperInvariant()) {
                throw "Cannot closeout: prior backup '$canonBackupPath' SHA-256 ($liveBackupSha) != receipt prior_sha256 ($($promo.prior_sha256))."
            }
            $liveTargetPath = Join-Path $Root 'bin\aether.exe'
            Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $liveTargetPath -Label 'bin/aether.exe'
            $liveTargetSha = Get-FileSha256Strict -FilePath $liveTargetPath
            if ($liveTargetSha -ne $gbDec.stage3_sha256.ToUpperInvariant()) {
                throw "Cannot closeout: live bin/aether.exe SHA-256 ($liveTargetSha) != approved stage3_sha256 ($($gbDec.stage3_sha256))."
            }
            $paExit = [AetherFlywheelGuardV17]::AssertExactIntAtPath($promoRaw, @('post_audit_exit'))
            if ($paExit -ne 0) {
                throw "Cannot closeout: promotion-result.json post_audit_exit is $paExit (must be 0)."
            }
            if (-not (Test-ExactString $promo.post_audit_script 'tests/audit_25.ps1')) {
                throw "Cannot closeout: unexpected post_audit_script '$($promo.post_audit_script)'."
            }
            $verAudit = Get-VerifiedCommittedAudit -CheckoutRoot $Root -CandidateSha $gbDec.candidate_sha
            if (-not (Test-HexString $promo.post_audit_script_sha256 64) -or $promo.post_audit_script_sha256.ToUpperInvariant() -ne $verAudit.CommittedSha) {
                throw "Cannot closeout: promotion-result.json post_audit_script_sha256 mismatch vs committed candidate audit."
            }
            # R4-B6 (P02), R5-B3 (Q03), R5-M1 (Q11b), R5-M7 (Q14) & R6-B2 (R01): Verify canonical physical audit log, digest, and strict anchored positive verdict!
            if (-not (Test-ExactString $promo.post_audit_log 'promotion/post-promotion-audit.log')) {
                throw "Cannot closeout: promotion-result.json post_audit_log must be canonical 'promotion/post-promotion-audit.log' (got '$($promo.post_audit_log)')."
            }
            $canonAuditLogPath = Join-Path $promoDirClose 'post-promotion-audit.log'
            Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $canonAuditLogPath -Label 'promotion/post-promotion-audit.log'
            if (-not (Test-Path -LiteralPath $canonAuditLogPath -PathType Leaf)) {
                throw "Cannot closeout: canonical post-promotion audit log missing: $canonAuditLogPath"
            }
            $liveAuditLogSha = Get-FileSha256Strict -FilePath $canonAuditLogPath
            if (-not (Test-HexString $promo.post_audit_log_sha256 64) -or $liveAuditLogSha -ne $promo.post_audit_log_sha256.ToUpperInvariant()) {
                throw "Cannot closeout: canonical post-promotion audit log hash drift ($liveAuditLogSha != $($promo.post_audit_log_sha256))."
            }
            $auditLogContent = Get-Content -LiteralPath $canonAuditLogPath -Raw -Encoding UTF8
            $verifiedAuditSummary = Assert-PostAuditLogPassed -AuditText $auditLogContent -Label $canonAuditLogPath
            if (-not (Test-ExactString $promo.post_audit_summary $verifiedAuditSummary)) {
                throw "Cannot closeout: promotion-result.json post_audit_summary ('$($promo.post_audit_summary)') disagrees with verified audit log ('$verifiedAuditSummary')."
            }
            if (-not (Test-ExactString $promo.astra_thread_id $gbProv.t3_child_thread_id) -or -not (Test-HexString $promo.astra_raw_sha256 64) -or $promo.astra_raw_sha256.ToUpperInvariant() -ne $gbRes.Record.raw_response_sha256.ToUpperInvariant()) {
                throw "Cannot closeout: promotion-result.json Astra provenance disagrees with verified Gate B record."
            }

            if ($DryRun) {
                Write-Output "[DRY-RUN] Would closeout cycle $($cycle.id) (candidate=$($gbDec.candidate_sha), promoted_sha256=$($gbDec.stage3_sha256), audit=$verifiedAuditSummary) and clear active_cycle."
                exit 0
            }

            # R3-M1 & R8-M2: Revalidate physical containment & snapshot before-images of BOTH ledgers before closeout write!
            Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $cyclePath -Label 'closeout cycle.json'
            Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $StatePath -Label 'closeout STATE.json'
            $beforeImages = Capture-BeforeImages -Paths @($cyclePath, $StatePath)

            $closedAt = $closedAtUtc.ToString('o')
            $cycle.phase = 'closed'
            $cycle | Add-Member -NotePropertyName 'closed_at_utc' -NotePropertyValue $closedAt -Force
            $cycle | Add-Member -NotePropertyName 'user_approval_note' -NotePropertyValue $UserApprovalNote -Force
            Write-JsonAtomic -Path $cyclePath -Obj $cycle

            $completedEntry = [ordered]@{
                gen                = [int]$cycle.gen
                version            = [string]$cycle.version
                commit             = [string]$gbDec.candidate_sha
                stage3_sha256      = [string]$gbDec.stage3_sha256.ToUpperInvariant()
                sha256_complete    = $true
                audit_passed       = $verifiedAuditSummary
                astra_reviewed     = $true
                astra_thread_id    = [string]$gbProv.t3_child_thread_id
                astra_raw_sha256   = [string]$gbRes.Record.raw_response_sha256.ToUpperInvariant()
                astra_scorecard    = $gbDec.scorecard
                closed_at_utc      = $closedAt
                user_approval_note = $UserApprovalNote
            }
            $compList = New-Object System.Collections.Generic.List[object]
            foreach ($ex in $state.completed_cycles) { $compList.Add($ex) }
            $compList.Add($completedEntry)
            $state.completed_cycles = @($compList.ToArray())
            $state.baseline.promoted_version = [string]$cycle.version
            $state.baseline.promoted_commit = [string]$gbDec.candidate_sha
            $state.baseline.stage3_sha256 = [string]$gbDec.stage3_sha256.ToUpperInvariant()
            # R5-M7 (Q14): Update baseline.audit_passed from verified promotion audit (NEVER retain stale count from previous version!)
            $state.baseline | Add-Member -NotePropertyName 'audit_passed' -NotePropertyValue $verifiedAuditSummary -Force
            $state.active_cycle = $null
            Write-JsonAtomic -Path $StatePath -Obj $state
            Write-Output "[CLOSED] Cycle $($cycle.id) closed cleanly (audit=$verifiedAuditSummary); STATE.json baseline updated and active_cycle cleared."
        } catch {
            Restore-TransactionState -BeforeImages $beforeImages -CreatedNewFiles $null
            throw
        } finally {
            Exit-FlywheelLock -LockStream $lock -LockFile $LockFile
        }
        exit 0
    }

    'recover' {
        if ([string]::IsNullOrWhiteSpace($UserApprovalNote)) {
            throw "recover requires non-empty -UserApprovalNote documenting human authorization."
        }
        if (-not (Test-StringIn $RecoveryAction @('abort', 'reopen-design', 'reopen-rework'))) {
            throw "recover requires -RecoveryAction abort | reopen-design | reopen-rework."
        }
        $resolvedCycle = Resolve-CyclePath -Root $Root -DirArg $CycleDir
        $cyclePath = Join-Path $resolvedCycle 'cycle.json'
        $recLogPath = Join-Path $resolvedCycle 'recovery-log.json'
        $attemptsPathRec = Join-Path $resolvedCycle 'promotion-attempts.json'
        $promoResultPathRec = Join-Path $resolvedCycle 'promotion\promotion-result.json'
        $lock = $null
        if ($DryRun) { Assert-UnlockedForDryRun -Root $Root -LockFile $LockFile } else { $lock = Enter-FlywheelLock -Root $Root -LockFile $LockFile }
        $beforeImages = $null
        try {
            $state = Read-StateStrict -Root $Root -Path $StatePath
            $cycle = Read-CycleStrict -CheckoutRoot $Root -ResolvedCycleDir $resolvedCycle
            Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $recLogPath -Label 'recovery-log.json'
            $histAll = Assert-FullCycleIntegrity -CheckoutRoot $Root -ResolvedCycleDir $resolvedCycle -State $state -Cycle $cycle -CheckLiveBranch -AllowReconcileFailedPromotion
            $effectiveFromPhase = [string]$cycle.phase
            if ((Test-ExactString $effectiveFromPhase 'phase-6-ready-for-promotion') -and $null -ne $histAll.PendingFailedAttempt) {
                $effectiveFromPhase = 'promotion-failed-restored'
            }
            if (-not (Test-StringIn $effectiveFromPhase @('escalated-to-user', 'promotion-failed-restored'))) {
                throw "Cannot run recover on phase '$effectiveFromPhase' (only 'escalated-to-user' and 'promotion-failed-restored' are recoverable; 'promotion-restore-corrupt' requires manual intervention)."
            }
            # R6-M4 (R06): Pre-publication chronology check before -DryRun exit or recovery write!
            $recoverNowUtc = (Get-Date).ToUniversalTime()
            if ($recoverNowUtc -lt $histAll.LastEventTs) {
                throw "Chronology violation: current UTC clock ($($recoverNowUtc.ToString('o'))) predates latest persisted cycle event ($($histAll.LastEventTs.ToString('o'))). Refusing to publish out-of-order recovery."
            }
            # R5-M2 (Q05), R5-M3 (Q06, Q16), R6-B7 (R04), R6-M5 (R17), R7-M1 & R8-M1: Unified strict failed-promotion, partial-rollback & pre-swap interrupted reconciliation!
            $reconcileMode = 'none'
            if (Test-ExactString $effectiveFromPhase 'promotion-failed-restored') {
                $latestGbForRec = if ($histAll.HistoryB.MaxRound -ge 1) { $histAll.HistoryB.Records[$histAll.HistoryB.MaxRound - 1] } else { $null }
                Assert-FailedPromotionReceiptStrict -Promo $histAll.PendingFailedPromoRec -PromoRawJson $histAll.PendingFailedPromoRaw -Attempt $histAll.PendingFailedAttempt -Cycle $cycle -LatestGbHist $latestGbForRec -CheckoutRoot $Root -ResolvedCycleDir $resolvedCycle -RequireFinalFailedRestored:(Test-ExactString $cycle.phase 'promotion-failed-restored') -IsPreSwapInterrupted:([bool]$histAll.IsPreSwapInterrupted)
                if ($null -ne $histAll.PendingFailedAttempt) {
                    $attOutRec = [string]$histAll.PendingFailedAttempt.outcome
                    if ([bool]$histAll.IsPreSwapInterrupted) {
                        $reconcileMode = 'from-preswap-interrupted'
                    } elseif ((Test-ExactString $attOutRec 'FAILED_RESTORED_RECEIPT_UNPERSISTED') -and ($null -eq $histAll.PendingFailedPromoRec -or (Test-ExactString $histAll.PendingFailedPromoRec.status 'IN_PROGRESS'))) {
                        $reconcileMode = 'from-attempt'
                    } elseif ((Test-ExactString $attOutRec 'IN_PROGRESS') -and $null -ne $histAll.PendingFailedPromoRec -and (Test-ExactString $histAll.PendingFailedPromoRec.status 'FAILED_RESTORED')) {
                        $reconcileMode = 'from-receipt'
                    } elseif (Test-ExactString $attOutRec 'IN_PROGRESS') {
                        # R9-M1: Coherently finalize BOTH promotion-attempts.json and promotion-result.json when locked-target pre-swap failure left both IN_PROGRESS!
                        $reconcileMode = 'from-preswap-interrupted'
                    }
                }
            }
            if ((Test-ExactString $RecoveryAction 'reopen-rework') -and ($histAll.HistoryA.MaxRound -lt 1 -or -not (Test-ExactString $cycle.gate_a_verdict 'APPROVE'))) {
                throw "Cannot reopen-rework without an approved Gate A (current Gate A round=$($histAll.HistoryA.MaxRound), verdict=$($cycle.gate_a_verdict))."
            }

            $newPhase = switch -CaseSensitive ($RecoveryAction) {
                'abort'         { 'aborted' }
                'reopen-design' { 'phase-1-neon-design-revision' }
                'reopen-rework' { 'phase-5-neon-rework' }
                default         { throw "Invalid recovery action '$RecoveryAction'." }
            }
            $existingLog = @(Read-RecoveryLogStrict -CheckoutRoot $Root -ResolvedCycleDir $resolvedCycle)
            if ($DryRun) {
                Write-Output "[DRY-RUN] Would apply recover ($RecoveryAction) to $($cycle.id): $effectiveFromPhase -> $newPhase"
                exit 0
            }

            # R3-M1, R7-M1 & R8-M2: Verify physical containment & capture before-images of ALL files mutated by recover!
            Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $recLogPath -Label 'recover recovery-log.json'
            Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $cyclePath -Label 'recover cycle.json'
            Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $StatePath -Label 'recover STATE.json'
            $snapPaths = @($recLogPath, $cyclePath, $StatePath)
            if ($reconcileMode -ne 'none') { $snapPaths += @($promoResultPathRec, $attemptsPathRec) }
            $beforeImages = Capture-BeforeImages -Paths $snapPaths

            if ($reconcileMode -eq 'from-preswap-interrupted') {
                Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $promoResultPathRec -Label 'recover promotion-result.json'
                Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $attemptsPathRec -Label 'recover promotion-attempts.json'
                $attR = $histAll.PendingFailedAttempt
                $recIso = $recoverNowUtc.ToString('o')
                $preSwapReason = 'Promotion attempt interrupted before swap completion; prior binary verified intact.'
                $reconciledRec = [ordered]@{
                    schema_version       = '2.0.0'
                    status               = 'FAILED_RESTORED'
                    timestamp_utc        = $recIso
                    cycle_id             = [string]$attR.cycle_id
                    attempt_id           = [int]$attR.attempt_id
                    gate_b_round         = [int]$attR.gate_b_round
                    gate_b_record_sha256 = [string]$attR.gate_b_record_sha256
                    candidate_sha        = [string]$attR.candidate_sha
                    attempted_sha256     = [string]$attR.attempted_sha256
                    prior_sha256         = [string]$attR.prior_sha256
                    restored_sha256      = [string]$attR.prior_sha256
                    restored_verified    = $true
                    failure_reason       = $preSwapReason
                    post_audit_exit      = -1
                }
                Write-JsonAtomic -Path $promoResultPathRec -Obj $reconciledRec
                $updAtts = New-Object System.Collections.Generic.List[object]
                foreach ($ea in $histAll.PromotionAttempts) {
                    if ([long]$ea.attempt_id -eq [long]$attR.attempt_id) {
                        $updAtts.Add([ordered]@{
                            schema_version       = '2.0.0'
                            attempt_id           = [int]$attR.attempt_id
                            cycle_id             = [string]$attR.cycle_id
                            gate_b_round         = [int]$attR.gate_b_round
                            gate_b_record_sha256 = [string]$attR.gate_b_record_sha256
                            candidate_sha        = [string]$attR.candidate_sha
                            attempted_sha256     = [string]$attR.attempted_sha256
                            prior_sha256         = [string]$attR.prior_sha256
                            started_at_utc       = [string]$attR.started_at_utc
                            finished_at_utc      = $recIso
                            outcome              = 'FAILED_RESTORED'
                            restored_verified    = $true
                            restored_sha256      = [string]$attR.prior_sha256
                            failure_reason       = $preSwapReason
                            post_audit_exit      = -1
                        })
                    } else {
                        $updAtts.Add($ea)
                    }
                }
                Write-JsonAtomic -Path $attemptsPathRec -Obj @($updAtts.ToArray())
            } elseif ($reconcileMode -eq 'from-attempt') {
                Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $promoResultPathRec -Label 'recover promotion-result.json'
                Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $attemptsPathRec -Label 'recover promotion-attempts.json'
                $attR = $histAll.PendingFailedAttempt
                $reconciledRec = [ordered]@{
                    schema_version       = '2.0.0'
                    status               = 'FAILED_RESTORED'
                    timestamp_utc        = [string]$attR.finished_at_utc
                    cycle_id             = [string]$attR.cycle_id
                    attempt_id           = [int]$attR.attempt_id
                    gate_b_round         = [int]$attR.gate_b_round
                    gate_b_record_sha256 = [string]$attR.gate_b_record_sha256
                    candidate_sha        = [string]$attR.candidate_sha
                    attempted_sha256     = [string]$attR.attempted_sha256
                    prior_sha256         = [string]$attR.prior_sha256
                    restored_sha256      = [string]$attR.restored_sha256
                    restored_verified    = $true
                    failure_reason       = [string]$attR.failure_reason
                    post_audit_exit      = [int]$attR.post_audit_exit
                }
                Write-JsonAtomic -Path $promoResultPathRec -Obj $reconciledRec
                $updAtts = New-Object System.Collections.Generic.List[object]
                foreach ($ea in $histAll.PromotionAttempts) {
                    if ([long]$ea.attempt_id -eq [long]$attR.attempt_id) {
                        $ea.outcome = 'FAILED_RESTORED'
                    }
                    $updAtts.Add($ea)
                }
                Write-JsonAtomic -Path $attemptsPathRec -Obj @($updAtts.ToArray())
            } elseif ($reconcileMode -eq 'from-receipt') {
                Assert-PhysicalPathInsideRoot -BaseRoot $Root -TargetPath $attemptsPathRec -Label 'recover promotion-attempts.json'
                $attR = $histAll.PendingFailedAttempt
                $prR = $histAll.PendingFailedPromoRec
                $updAtts = New-Object System.Collections.Generic.List[object]
                foreach ($ea in $histAll.PromotionAttempts) {
                    if ([long]$ea.attempt_id -eq [long]$attR.attempt_id) {
                        $updAtts.Add([ordered]@{
                            schema_version       = '2.0.0'
                            attempt_id           = [int]$attR.attempt_id
                            cycle_id             = [string]$attR.cycle_id
                            gate_b_round         = [int]$attR.gate_b_round
                            gate_b_record_sha256 = [string]$attR.gate_b_record_sha256
                            candidate_sha        = [string]$attR.candidate_sha
                            attempted_sha256     = [string]$attR.attempted_sha256
                            prior_sha256         = [string]$attR.prior_sha256
                            started_at_utc       = [string]$attR.started_at_utc
                            finished_at_utc      = [string]$prR.timestamp_utc
                            outcome              = 'FAILED_RESTORED'
                            restored_verified    = $true
                            restored_sha256      = [string]$prR.restored_sha256
                            failure_reason       = [string]$prR.failure_reason
                            post_audit_exit      = [int]$prR.post_audit_exit
                        })
                    } else {
                        $updAtts.Add($ea)
                    }
                }
                Write-JsonAtomic -Path $attemptsPathRec -Obj @($updAtts.ToArray())
            }

            $logArr = New-Object System.Collections.Generic.List[object]
            foreach ($e in $existingLog) { $logArr.Add($e) }
            $logArr.Add([ordered]@{
                timestamp_utc            = $recoverNowUtc.ToString('o')
                from_phase               = $effectiveFromPhase
                to_phase                 = $newPhase
                recovery_action          = $RecoveryAction
                gate_a_round_at_recovery = $histAll.HistoryA.MaxRound
                gate_b_round_at_recovery = $histAll.HistoryB.MaxRound
                user_approval_note       = $UserApprovalNote
            })
            # R3-m1: ConvertTo-Json -InputObject preserves JSON array even for 1 entry!
            Write-JsonAtomic -Path $recLogPath -Obj @($logArr.ToArray())

            if ($RecoveryAction -eq 'reopen-design') {
                $cycle.gate_a_max_rounds = [int]$cycle.gate_a_max_rounds + 1
                # R3-M2: Ensure Gate B round budget is also reachable if Gate B rounds were previously exhausted!
                if ([int]$cycle.gate_b_round -ge [int]$cycle.gate_b_max_rounds) {
                    $cycle.gate_b_max_rounds = [int]$cycle.gate_b_round + 1
                }
            } elseif ($RecoveryAction -eq 'reopen-rework') {
                if ([int]$cycle.gate_b_round -ge [int]$cycle.gate_b_max_rounds) {
                    $cycle.gate_b_max_rounds = [int]$cycle.gate_b_round + 1
                }
            }
            $cycle.phase = $newPhase
            Write-JsonAtomic -Path $cyclePath -Obj $cycle

            if ($RecoveryAction -eq 'abort') {
                $state.active_cycle = $null
            } else {
                $state.active_cycle.phase = $newPhase
            }
            Write-JsonAtomic -Path $StatePath -Obj $state
            Write-Output "[RECOVERED] Applied '$RecoveryAction' to $($cycle.id) -> phase=$newPhase"
        } catch {
            Restore-TransactionState -BeforeImages $beforeImages -CreatedNewFiles $null
            throw
        } finally {
            Exit-FlywheelLock -LockStream $lock -LockFile $LockFile
        }
        exit 0
    }
}
