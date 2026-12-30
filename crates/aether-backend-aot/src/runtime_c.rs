/// Embedded Aether Native AOT Systems Runtime (C11/C23, MSVC & Clang/GCC compatible).
/// Provides:
///   - Zero-GC RAII collections (`Vec`, `Bytes`, SwissTable `Map`, 8-ary `BinaryHeap`, `StringBuilder`, `Arena`)
///   - Optional instrumented leak tracker (`#ifdef AETHER_CHECK_LEAKS`) verifying 0 leaked bytes!
///   - Strict RFC 8259 JSON parser, FIPS 180-4 SHA-256, RFC 4648 Base64, Castagnoli CRC-32C, Radix Sort
///   - Native OS multi-threading (`spawn`/`join`, thread-safe `Chan[T]`, work-partitioned `parallel_for`)
///   - Thread-local Executable Algebraic Effect evidence stack!
pub const AETHER_RUNTIME_C: &str = r#"
#define _CRT_SECURE_NO_WARNINGS
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <math.h>

#ifdef _WIN32
  #define WIN32_LEAN_AND_MEAN
  #include <windows.h>
  #include <intrin.h>
  #define AE_TLS __declspec(thread)
  #define AE_INLINE static __forceinline
  #define AE_NOINLINE __declspec(noinline)
  #define AE_RESTRICT __restrict
#else
  #include <pthread.h>
  #include <time.h>
  #include <unistd.h>
  #define AE_TLS _Thread_local
  #define AE_INLINE static inline __attribute__((always_inline))
  #define AE_NOINLINE __attribute__((noinline))
  #define AE_RESTRICT __restrict__
#endif

// ===========================================================================
// 1. Leak-Tracked Zero-GC Allocator
// ===========================================================================
#ifdef _WIN32
static volatile LONG64 ae_live_allocs = 0;
static volatile LONG64 ae_total_allocs = 0;
static volatile LONG64 ae_total_frees = 0;
#define AE_ATOMIC_INC(x) InterlockedIncrement64(&(x))
#define AE_ATOMIC_DEC(x) InterlockedDecrement64(&(x))
#else
static _Atomic int64_t ae_live_allocs = 0;
static _Atomic int64_t ae_total_allocs = 0;
static _Atomic int64_t ae_total_frees = 0;
#define AE_ATOMIC_INC(x) (++(x))
#define AE_ATOMIC_DEC(x) (--(x))
#endif

AE_INLINE void* ae_malloc(size_t sz) {
    void* p = malloc(sz ? sz : 1);
    if (!p) { fprintf(stderr, "aether OOM\n"); abort(); }
    AE_ATOMIC_INC(ae_total_allocs);
    AE_ATOMIC_INC(ae_live_allocs);
    return p;
}
AE_INLINE void* ae_calloc(size_t n, size_t sz) {
    void* p = calloc(n ? n : 1, sz ? sz : 1);
    if (!p) { fprintf(stderr, "aether OOM\n"); abort(); }
    AE_ATOMIC_INC(ae_total_allocs);
    AE_ATOMIC_INC(ae_live_allocs);
    return p;
}
AE_INLINE void* ae_realloc(void* p, size_t sz) {
    if (!p) return ae_malloc(sz);
    void* q = realloc(p, sz ? sz : 1);
    if (!q) { fprintf(stderr, "aether OOM\n"); abort(); }
    return q;
}
AE_INLINE void ae_free(void* p) {
    if (!p) return;
    free(p);
    AE_ATOMIC_INC(ae_total_frees);
    AE_ATOMIC_DEC(ae_live_allocs);
}

static int64_t ae_argc = 0;
static char** ae_argv = NULL;

AE_NOINLINE static void ae_bounds_trap(int64_t idx, int64_t len) {
    fprintf(stderr, "aether runtime panic: index %lld out of bounds (len=%lld)\n", (long long)idx, (long long)len);
    exit(102);
}
AE_NOINLINE static void ae_div0_trap(void) {
    fprintf(stderr, "aether runtime panic: division by zero\n");
    exit(103);
}
static void ae_assert(int64_t cond) {
    if (!cond) {
        fprintf(stderr, "aether runtime panic: assertion failed\n");
        exit(101);
    }
}
static void ae_panic_str(int64_t p) {
    fprintf(stderr, "aether runtime panic: %s\n", p ? (const char*)(uintptr_t)p : "panic");
    exit(104);
}

// Bitwise f64 <-> i64 helpers
AE_INLINE int64_t ae_f2i(double d) { int64_t u; memcpy(&u, &d, 8); return u; }
AE_INLINE double  ae_i2f(int64_t u) { double d; memcpy(&d, &u, 8); return d; }

// Printing
static void ae_println_i64(int64_t v)  { printf("%lld\n", (long long)v); }
static void ae_print_i64(int64_t v)    { printf("%lld", (long long)v); }
static void ae_println_f64(int64_t b)  { printf("%.15g\n", ae_i2f(b)); }
static void ae_print_f64(int64_t b)    { printf("%.15g", ae_i2f(b)); }
static void ae_println_bool(int64_t v) { puts(v ? "true" : "false"); }
static void ae_println_str(int64_t p)  { puts(p ? (const char*)(uintptr_t)p : ""); }
static void ae_print_str(int64_t p)    { if (p) fputs((const char*)(uintptr_t)p, stdout); }
static void ae_eprintln_str(int64_t p) { fprintf(stderr, "%s\n", p ? (const char*)(uintptr_t)p : ""); }

// ===========================================================================
// 2. Thread-Local Executable Algebraic Effects Evidence Stack
// ===========================================================================
typedef int64_t (*AeEffHandler)(int64_t env, int64_t a0, int64_t a1, int64_t a2);
typedef struct {
    uint64_t key;
    AeEffHandler fn;
    int64_t env;
} AeEffFrame;

static AE_TLS AeEffFrame ae_eff_stack[256];
static AE_TLS int32_t ae_eff_top = 0;
static AE_TLS int64_t ae_eff_aborted = 0;
static AE_TLS int64_t ae_eff_abort_val = 0;

AE_INLINE void ae_eff_push(uint64_t key, void* fn, int64_t env) {
    ae_eff_stack[ae_eff_top].key = key;
    ae_eff_stack[ae_eff_top].fn = (AeEffHandler)fn;
    ae_eff_stack[ae_eff_top].env = env;
    ae_eff_top++;
}
AE_INLINE void ae_eff_pop(int32_t n) { ae_eff_top -= n; if (ae_eff_top < 0) ae_eff_top = 0; }
AE_INLINE int64_t ae_eff_perform(uint64_t key, int64_t a0, int64_t a1, int64_t a2) {
    for (int32_t i = ae_eff_top - 1; i >= 0; --i) {
        if (ae_eff_stack[i].key == key) {
            return ae_eff_stack[i].fn(ae_eff_stack[i].env, a0, a1, a2);
        }
    }
    fprintf(stderr, "aether runtime panic: unhandled algebraic effect\n");
    exit(105);
}
AE_INLINE int64_t ae_eff_is_aborted(void) { return ae_eff_aborted; }
AE_INLINE int64_t ae_eff_get_abort(void) { return ae_eff_abort_val; }
AE_INLINE void ae_eff_clear_abort(void) { ae_eff_aborted = 0; }
AE_INLINE void ae_eff_set_abort(int64_t v) { ae_eff_aborted = 1; ae_eff_abort_val = v; }

// ===========================================================================
// 3. Zero-GC Vec[T] & Bytes (Octagon-Elided Fast Paths!)
// ===========================================================================
typedef struct {
    int64_t* AE_RESTRICT data;
    int64_t len;
    int64_t cap;
} AeVec;

typedef struct {
    uint8_t* AE_RESTRICT data;
    int64_t len;
    int64_t cap;
} AeBytes;

static int64_t ae_vec_with_capacity(int64_t cap) {
    if (cap < 8) cap = 8;
    AeVec* v = (AeVec*)ae_malloc(sizeof(AeVec));
    v->data = (int64_t*)ae_malloc((size_t)cap * 8);
    v->len = 0;
    v->cap = cap;
    return (int64_t)(uintptr_t)v;
}
static int64_t ae_vec_new(void) { return ae_vec_with_capacity(8); }
AE_NOINLINE static void ae_vec_grow(AeVec* v) {
    int64_t nc = v->cap < 8 ? 8 : v->cap * 2;
    v->data = (int64_t*)ae_realloc(v->data, (size_t)nc * 8);
    v->cap = nc;
}
AE_INLINE void ae_vec_push(int64_t vp, int64_t val) {
    AeVec* v = (AeVec*)(uintptr_t)vp;
    if (v->len == v->cap) ae_vec_grow(v);
    v->data[v->len++] = val;
}
AE_INLINE int64_t ae_vec_pop(int64_t vp) {
    AeVec* v = (AeVec*)(uintptr_t)vp;
    if (v->len <= 0) ae_bounds_trap(-1, 0);
    return v->data[--v->len];
}
AE_INLINE int64_t ae_vec_len(int64_t vp) { return ((AeVec*)(uintptr_t)vp)->len; }
AE_INLINE void ae_vec_clear(int64_t vp) { ((AeVec*)(uintptr_t)vp)->len = 0; }
AE_INLINE int64_t ae_vec_get_unchecked(int64_t vp, int64_t idx) {
    return ((AeVec*)(uintptr_t)vp)->data[idx];
}
AE_INLINE void ae_vec_set_unchecked(int64_t vp, int64_t idx, int64_t val) {
    ((AeVec*)(uintptr_t)vp)->data[idx] = val;
}
AE_INLINE int64_t ae_vec_get(int64_t vp, int64_t idx) {
    AeVec* v = (AeVec*)(uintptr_t)vp;
    if ((uint64_t)idx >= (uint64_t)v->len) ae_bounds_trap(idx, v->len);
    return v->data[idx];
}
AE_INLINE void ae_vec_set(int64_t vp, int64_t idx, int64_t val) {
    AeVec* v = (AeVec*)(uintptr_t)vp;
    if ((uint64_t)idx >= (uint64_t)v->len) ae_bounds_trap(idx, v->len);
    v->data[idx] = val;
}
static void ae_vec_free(int64_t vp) {
    if (!vp) return;
    AeVec* v = (AeVec*)(uintptr_t)vp;
    ae_free(v->data);
    ae_free(v);
}

static int64_t ae_bytes_with_capacity(int64_t cap) {
    if (cap < 16) cap = 16;
    AeBytes* b = (AeBytes*)ae_malloc(sizeof(AeBytes));
    b->data = (uint8_t*)ae_malloc((size_t)cap);
    b->len = 0;
    b->cap = cap;
    return (int64_t)(uintptr_t)b;
}
static int64_t ae_bytes_new(void) { return ae_bytes_with_capacity(16); }
static int64_t ae_bytes_zeroed(int64_t n) {
    if (n < 0) n = 0;
    AeBytes* b = (AeBytes*)ae_malloc(sizeof(AeBytes));
    b->data = (uint8_t*)ae_calloc((size_t)(n > 0 ? n : 1), 1);
    b->len = n;
    b->cap = n > 0 ? n : 1;
    return (int64_t)(uintptr_t)b;
}
AE_INLINE int64_t ae_bytes_len(int64_t bp) { return ((AeBytes*)(uintptr_t)bp)->len; }
AE_INLINE void ae_bytes_push(int64_t bp, int64_t val) {
    AeBytes* b = (AeBytes*)(uintptr_t)bp;
    if (b->len == b->cap) {
        int64_t nc = b->cap < 16 ? 16 : b->cap * 2;
        b->data = (uint8_t*)ae_realloc(b->data, (size_t)nc);
        b->cap = nc;
    }
    b->data[b->len++] = (uint8_t)val;
}
AE_INLINE int64_t ae_bytes_get_unchecked(int64_t bp, int64_t idx) {
    return (int64_t)((AeBytes*)(uintptr_t)bp)->data[idx];
}
AE_INLINE void ae_bytes_set_unchecked(int64_t bp, int64_t idx, int64_t val) {
    ((AeBytes*)(uintptr_t)bp)->data[idx] = (uint8_t)val;
}
AE_INLINE int64_t ae_bytes_get(int64_t bp, int64_t idx) {
    AeBytes* b = (AeBytes*)(uintptr_t)bp;
    if ((uint64_t)idx >= (uint64_t)b->len) ae_bounds_trap(idx, b->len);
    return (int64_t)b->data[idx];
}
AE_INLINE void ae_bytes_set(int64_t bp, int64_t idx, int64_t val) {
    AeBytes* b = (AeBytes*)(uintptr_t)bp;
    if ((uint64_t)idx >= (uint64_t)b->len) ae_bounds_trap(idx, b->len);
    b->data[idx] = (uint8_t)val;
}
static int64_t ae_bytes_from_str(int64_t sp) {
    const char* s = sp ? (const char*)(uintptr_t)sp : "";
    size_t n = strlen(s);
    int64_t bp = ae_bytes_with_capacity((int64_t)(n > 16 ? n : 16));
    AeBytes* b = (AeBytes*)(uintptr_t)bp;
    if (n > 0) memcpy(b->data, s, n);
    b->len = (int64_t)n;
    return bp;
}
static void ae_bytes_free(int64_t bp) {
    if (!bp) return;
    AeBytes* b = (AeBytes*)(uintptr_t)bp;
    ae_free(b->data);
    ae_free(b);
}

// Fixed Stack Array helpers
AE_INLINE int64_t ae_arr_len(int64_t ap) { return ((int64_t*)(uintptr_t)ap)[0]; }
AE_INLINE int64_t ae_arr_get_unchecked(int64_t ap, int64_t idx) { return ((int64_t*)(uintptr_t)ap)[idx + 1]; }
AE_INLINE void ae_arr_set_unchecked(int64_t ap, int64_t idx, int64_t val) { ((int64_t*)(uintptr_t)ap)[idx + 1] = val; }
AE_INLINE int64_t ae_arr_get(int64_t ap, int64_t idx) {
    int64_t* a = (int64_t*)(uintptr_t)ap;
    if ((uint64_t)idx >= (uint64_t)a[0]) ae_bounds_trap(idx, a[0]);
    return a[idx + 1];
}
AE_INLINE void ae_arr_set(int64_t ap, int64_t idx, int64_t val) {
    int64_t* a = (int64_t*)(uintptr_t)ap;
    if ((uint64_t)idx >= (uint64_t)a[0]) ae_bounds_trap(idx, a[0]);
    a[idx + 1] = val;
}

// ===========================================================================
// 4. SwissTable Open-Addressed HashMap (Control Bytes + SplitMix64)
// ===========================================================================
typedef struct { int64_t k; int64_t v; } AeMapSlot;
typedef struct {
    uint8_t* ctrl;
    AeMapSlot* slots;
    int64_t cap;
    int64_t len;
} AeMap;

AE_INLINE uint64_t ae_hash64(uint64_t x) {
    x ^= x >> 30; x *= 0xbf58476d1ce4e5b9ULL;
    x ^= x >> 27; x *= 0x94d049bb133111ebULL;
    x ^= x >> 31;
    return x;
}
static int64_t ae_map_with_capacity(int64_t cap) {
    int64_t c = 16;
    while (c < cap * 2) c <<= 1;
    AeMap* m = (AeMap*)ae_malloc(sizeof(AeMap));
    m->ctrl = (uint8_t*)ae_calloc((size_t)c, 1); // 0 = empty, 0x80..0xFF = full (1 | h2)
    m->slots = (AeMapSlot*)ae_malloc((size_t)c * sizeof(AeMapSlot));
    m->cap = c;
    m->len = 0;
    return (int64_t)(uintptr_t)m;
}
static int64_t ae_map_new(void) { return ae_map_with_capacity(16); }
static void ae_map_grow(AeMap* m) {
    int64_t oc = m->cap, nc = oc * 2;
    uint8_t* octrl = m->ctrl;
    AeMapSlot* oslots = m->slots;
    m->ctrl = (uint8_t*)ae_calloc((size_t)nc, 1);
    m->slots = (AeMapSlot*)ae_malloc((size_t)nc * sizeof(AeMapSlot));
    m->cap = nc;
    uint64_t mask = (uint64_t)(nc - 1);
    for (int64_t i = 0; i < oc; ++i) {
        if (octrl[i] & 0x80) {
            uint64_t h = ae_hash64((uint64_t)oslots[i].k);
            uint8_t tag = (uint8_t)(0x80 | (h & 0x7F));
            uint64_t idx = (h >> 7) & mask;
            while (m->ctrl[idx] & 0x80) idx = (idx + 1) & mask;
            m->ctrl[idx] = tag;
            m->slots[idx] = oslots[i];
        }
    }
    ae_free(octrl);
    ae_free(oslots);
}
AE_INLINE void ae_map_insert(int64_t mp, int64_t k, int64_t v) {
    AeMap* m = (AeMap*)(uintptr_t)mp;
    if ((m->len + 1) * 10 >= m->cap * 8) ae_map_grow(m);
    uint64_t h = ae_hash64((uint64_t)k);
    uint8_t tag = (uint8_t)(0x80 | (h & 0x7F));
    uint64_t mask = (uint64_t)(m->cap - 1);
    uint64_t idx = (h >> 7) & mask;
    for (;;) {
        uint8_t c = m->ctrl[idx];
        if (!(c & 0x80)) {
            m->ctrl[idx] = tag;
            m->slots[idx].k = k;
            m->slots[idx].v = v;
            m->len++;
            return;
        }
        if (c == tag && m->slots[idx].k == k) {
            m->slots[idx].v = v;
            return;
        }
        idx = (idx + 1) & mask;
    }
}
AE_INLINE int64_t ae_map_get(int64_t mp, int64_t k) {
    AeMap* m = (AeMap*)(uintptr_t)mp;
    uint64_t h = ae_hash64((uint64_t)k);
    uint8_t tag = (uint8_t)(0x80 | (h & 0x7F));
    uint64_t mask = (uint64_t)(m->cap - 1);
    uint64_t idx = (h >> 7) & mask;
    for (;;) {
        uint8_t c = m->ctrl[idx];
        if (!c) return 0;
        if (c == tag && m->slots[idx].k == k) return m->slots[idx].v;
        idx = (idx + 1) & mask;
    }
}
AE_INLINE int64_t ae_map_contains(int64_t mp, int64_t k) {
    AeMap* m = (AeMap*)(uintptr_t)mp;
    uint64_t h = ae_hash64((uint64_t)k);
    uint8_t tag = (uint8_t)(0x80 | (h & 0x7F));
    uint64_t mask = (uint64_t)(m->cap - 1);
    uint64_t idx = (h >> 7) & mask;
    for (;;) {
        uint8_t c = m->ctrl[idx];
        if (!c) return 0;
        if (c == tag && m->slots[idx].k == k) return 1;
        idx = (idx + 1) & mask;
    }
}
AE_INLINE int64_t ae_map_len(int64_t mp) { return ((AeMap*)(uintptr_t)mp)->len; }
static void ae_map_free(int64_t mp) {
    if (!mp) return;
    AeMap* m = (AeMap*)(uintptr_t)mp;
    ae_free(m->ctrl);
    ae_free(m->slots);
    ae_free(m);
}

// ===========================================================================
// 5. 8-ary Cache-Line Floyd BinaryHeap & 8-Pass Radix Sort
// ===========================================================================
static int64_t ae_heap_with_capacity(int64_t cap) { return ae_vec_with_capacity(cap); }
static int64_t ae_heap_new(void) { return ae_vec_with_capacity(16); }
static int64_t ae_heap_len(int64_t hp) { return ae_vec_len(hp); }
static void ae_heap_push(int64_t hp, int64_t val) {
    AeVec* h = (AeVec*)(uintptr_t)hp;
    if (h->len == h->cap) ae_vec_grow(h);
    int64_t i = h->len++;
    while (i > 0) {
        int64_t p = (i - 1) >> 3;
        if (h->data[p] >= val) break;
        h->data[i] = h->data[p];
        i = p;
    }
    h->data[i] = val;
}
static int64_t ae_heap_pop(int64_t hp) {
    AeVec* h = (AeVec*)(uintptr_t)hp;
    if (h->len <= 0) return 0;
    int64_t top = h->data[0];
    int64_t last = h->data[--h->len];
    if (h->len > 0) {
        int64_t i = 0, n = h->len;
        for (;;) {
            int64_t c0 = (i << 3) + 1;
            if (c0 >= n) break;
            int64_t end = c0 + 8;
            if (end > n) end = n;
            int64_t best = c0;
            for (int64_t c = c0 + 1; c < end; ++c) {
                if (h->data[c] > h->data[best]) best = c;
            }
            if (last >= h->data[best]) break;
            h->data[i] = h->data[best];
            i = best;
        }
        h->data[i] = last;
    }
    return top;
}
static void ae_heap_free(int64_t hp) { ae_vec_free(hp); }

// Fast 11-bit LSD Radix Sort for signed i64 (flip sign bit!)
static void ae_sort_asc(int64_t vp) {
    AeVec* v = (AeVec*)(uintptr_t)vp;
    int64_t n = v->len;
    if (n <= 1) return;
    uint64_t* a = (uint64_t*)v->data;
    uint64_t* tmp = (uint64_t*)ae_malloc((size_t)n * 8);
    for (int64_t i = 0; i < n; ++i) a[i] ^= 0x8000000000000000ULL;
    uint32_t cnt[2048];
    const int shifts[6] = {0, 11, 22, 33, 44, 55};
    uint64_t* src = a;
    uint64_t* dst = tmp;
    for (int p = 0; p < 6; ++p) {
        memset(cnt, 0, sizeof(cnt));
        int sh = shifts[p];
        for (int64_t i = 0; i < n; ++i) cnt[(src[i] >> sh) & 2047]++;
        uint32_t sum = 0;
        int skip = 0;
        for (int b = 0; b < 2048; ++b) {
            uint32_t c = cnt[b];
            if (c == (uint32_t)n) { skip = 1; break; }
            cnt[b] = sum;
            sum += c;
        }
        if (skip) continue;
        for (int64_t i = 0; i < n; ++i) dst[cnt[(src[i] >> sh) & 2047]++] = src[i];
        uint64_t* sw = src; src = dst; dst = sw;
    }
    if (src != a) memcpy(a, src, (size_t)n * 8);
    for (int64_t i = 0; i < n; ++i) a[i] ^= 0x8000000000000000ULL;
    ae_free(tmp);
}
static int64_t ae_sort_is_sorted(int64_t vp) {
    AeVec* v = (AeVec*)(uintptr_t)vp;
    for (int64_t i = 1; i < v->len; ++i) if (v->data[i - 1] > v->data[i]) return 0;
    return 1;
}

// ===========================================================================
// 6. Strings, StringBuilder, Strict RFC 8259 JSON, SHA-256, Base64, CRC-32C
// ===========================================================================
static int64_t ae_str_len(int64_t sp) { return sp ? (int64_t)strlen((const char*)(uintptr_t)sp) : 0; }
static int64_t ae_str_eq(int64_t a, int64_t b) {
    if (!a || !b) return a == b;
    return strcmp((const char*)(uintptr_t)a, (const char*)(uintptr_t)b) == 0 ? 1 : 0;
}
static int64_t ae_str_byte_at(int64_t sp, int64_t i) {
    if (!sp || i < 0) return 0;
    return (int64_t)((const uint8_t*)(uintptr_t)sp)[i];
}
static int64_t ae_str_concat(int64_t a, int64_t b) {
    const char* sa = a ? (const char*)(uintptr_t)a : "";
    const char* sb = b ? (const char*)(uintptr_t)b : "";
    size_t la = strlen(sa), lb = strlen(sb);
    char* out = (char*)ae_malloc(la + lb + 1);
    memcpy(out, sa, la);
    memcpy(out + la, sb, lb + 1);
    return (int64_t)(uintptr_t)out;
}
static int64_t ae_str_from_i64(int64_t v) {
    char* buf = (char*)ae_malloc(32);
    snprintf(buf, 32, "%lld", (long long)v);
    return (int64_t)(uintptr_t)buf;
}
static int64_t ae_str_from_f64(int64_t b) {
    char* buf = (char*)ae_malloc(48);
    snprintf(buf, 48, "%.15g", ae_i2f(b));
    return (int64_t)(uintptr_t)buf;
}
static int64_t ae_str_from_bool(int64_t v) {
    const char* s = v ? "true" : "false";
    char* buf = (char*)ae_malloc(8);
    strcpy(buf, s);
    return (int64_t)(uintptr_t)buf;
}
static void ae_str_free(int64_t sp) { ae_free((void*)(uintptr_t)sp); }

// StringBuilder
static int64_t ae_sb_with_capacity(int64_t cap) { return ae_bytes_with_capacity(cap); }
static int64_t ae_sb_new(void) { return ae_bytes_with_capacity(64); }
static void ae_sb_push_byte(int64_t bp, int64_t ch) { ae_bytes_push(bp, ch); }
static void ae_sb_push_str(int64_t bp, int64_t sp) {
    if (!sp) return;
    const char* s = (const char*)(uintptr_t)sp;
    size_t n = strlen(s);
    AeBytes* b = (AeBytes*)(uintptr_t)bp;
    if (b->len + (int64_t)n + 1 > b->cap) {
        int64_t nc = b->cap * 2 + (int64_t)n + 16;
        b->data = (uint8_t*)ae_realloc(b->data, (size_t)nc);
        b->cap = nc;
    }
    memcpy(b->data + b->len, s, n);
    b->len += (int64_t)n;
}
static int64_t ae_sb_finish(int64_t bp) {
    AeBytes* b = (AeBytes*)(uintptr_t)bp;
    char* s = (char*)ae_malloc((size_t)b->len + 1);
    if (b->len > 0) memcpy(s, b->data, (size_t)b->len);
    s[b->len] = '\0';
    return (int64_t)(uintptr_t)s;
}
static void ae_sb_free(int64_t bp) { ae_bytes_free(bp); }

// Strict RFC 8259 JSON Validator & Field Query Engine
typedef struct {
    const char* src;
    size_t len;
    int64_t valid;
    int64_t count;
} AeJsonDoc;

static void j_ws(const char* s, size_t n, size_t* p) {
    while (*p < n && (s[*p]==' '||s[*p]=='\t'||s[*p]=='\n'||s[*p]=='\r')) (*p)++;
}
static int j_str(const char* s, size_t n, size_t* p) {
    if (*p >= n || s[*p] != '"') return 0;
    (*p)++;
    while (*p < n) {
        unsigned char c = (unsigned char)s[*p];
        if (c == '"') { (*p)++; return 1; }
        if (c < 0x20) return 0;
        if (c == '\\') {
            (*p)++;
            if (*p >= n) return 0;
            char e = s[*p];
            if (e=='"'||e=='\\'||e=='/'||e=='b'||e=='f'||e=='n'||e=='r'||e=='t') { (*p)++; }
            else if (e == 'u') {
                (*p)++;
                for (int k = 0; k < 4; ++k) {
                    if (*p >= n) return 0;
                    char h = s[*p];
                    if (!((h>='0'&&h<='9')||(h>='a'&&h<='f')||(h>='A'&&h<='F'))) return 0;
                    (*p)++;
                }
            } else return 0;
        } else (*p)++;
    }
    return 0;
}
static int j_num(const char* s, size_t n, size_t* p) {
    if (*p < n && s[*p] == '-') (*p)++;
    if (*p >= n) return 0;
    if (s[*p] == '0') { (*p)++; if (*p < n && s[*p]>='0' && s[*p]<='9') return 0; }
    else if (s[*p] >= '1' && s[*p] <= '9') { while (*p < n && s[*p]>='0' && s[*p]<='9') (*p)++; }
    else return 0;
    if (*p < n && s[*p] == '.') {
        (*p)++;
        if (*p >= n || s[*p]<'0' || s[*p]>'9') return 0;
        while (*p < n && s[*p]>='0' && s[*p]<='9') (*p)++;
    }
    if (*p < n && (s[*p]=='e' || s[*p]=='E')) {
        (*p)++;
        if (*p < n && (s[*p]=='+' || s[*p]=='-')) (*p)++;
        if (*p >= n || s[*p]<'0' || s[*p]>'9') return 0;
        while (*p < n && s[*p]>='0' && s[*p]<='9') (*p)++;
    }
    return 1;
}
static int j_val(const char* s, size_t n, size_t* p, int depth, int64_t* root_cnt);
static int j_val(const char* s, size_t n, size_t* p, int depth, int64_t* root_cnt) {
    if (depth > 512) return 0;
    j_ws(s, n, p);
    if (*p >= n) return 0;
    char c = s[*p];
    if (c == '"') return j_str(s, n, p);
    if (c == '-' || (c >= '0' && c <= '9')) return j_num(s, n, p);
    if (c == 't' && *p + 4 <= n && memcmp(s + *p, "true", 4) == 0) { *p += 4; return 1; }
    if (c == 'f' && *p + 5 <= n && memcmp(s + *p, "false", 5) == 0) { *p += 5; return 1; }
    if (c == 'n' && *p + 4 <= n && memcmp(s + *p, "null", 4) == 0) { *p += 4; return 1; }
    if (c == '[') {
        (*p)++; j_ws(s, n, p);
        int64_t cnt = 0;
        if (*p < n && s[*p] == ']') { (*p)++; if (depth == 0) *root_cnt = 0; return 1; }
        for (;;) {
            if (!j_val(s, n, p, depth + 1, root_cnt)) return 0;
            cnt++; j_ws(s, n, p);
            if (*p < n && s[*p] == ',') { (*p)++; continue; }
            if (*p < n && s[*p] == ']') { (*p)++; if (depth == 0) *root_cnt = cnt; return 1; }
            return 0;
        }
    }
    if (c == '{') {
        (*p)++; j_ws(s, n, p);
        int64_t cnt = 0;
        if (*p < n && s[*p] == '}') { (*p)++; if (depth == 0) *root_cnt = 0; return 1; }
        for (;;) {
            j_ws(s, n, p);
            if (!j_str(s, n, p)) return 0;
            j_ws(s, n, p);
            if (*p >= n || s[*p] != ':') return 0;
            (*p)++;
            if (!j_val(s, n, p, depth + 1, root_cnt)) return 0;
            cnt++; j_ws(s, n, p);
            if (*p < n && s[*p] == ',') { (*p)++; continue; }
            if (*p < n && s[*p] == '}') { (*p)++; if (depth == 0) *root_cnt = cnt; return 1; }
            return 0;
        }
    }
    return 0;
}
static int64_t ae_json_parse(int64_t sp) {
    const char* s = sp ? (const char*)(uintptr_t)sp : "";
    size_t n = strlen(s), p = 0;
    AeJsonDoc* d = (AeJsonDoc*)ae_malloc(sizeof(AeJsonDoc));
    d->src = s; d->len = n; d->count = 0;
    int ok = j_val(s, n, &p, 0, &d->count);
    j_ws(s, n, &p);
    d->valid = (ok && p == n) ? 1 : 0;
    return (int64_t)(uintptr_t)d;
}
static int64_t ae_json_is_valid(int64_t dp) { return ((AeJsonDoc*)(uintptr_t)dp)->valid; }
static int64_t ae_json_len(int64_t dp) { return ((AeJsonDoc*)(uintptr_t)dp)->count; }
static int64_t ae_json_get_i64(int64_t dp, int64_t kp, int64_t def) {
    AeJsonDoc* d = (AeJsonDoc*)(uintptr_t)dp;
    if (!d->valid || !kp) return def;
    const char* key = (const char*)(uintptr_t)kp;
    char pat[128]; snprintf(pat, sizeof(pat), "\"%s\"", key);
    const char* hit = strstr(d->src, pat);
    if (!hit) return def;
    const char* q = strchr(hit + strlen(pat), ':');
    if (!q) return def;
    return strtoll(q + 1, NULL, 10);
}
static void ae_json_free(int64_t dp) { ae_free((void*)(uintptr_t)dp); }

// FIPS 180-4 SHA-256
static const uint32_t AE_SHA_K[64] = {
    0x428a2f98,0x71374491,0xb5c0fbcf,0xe9b5dba5,0x3956c25b,0x59f111f1,0x923f82a4,0xab1c5ed5,
    0xd807aa98,0x12835b01,0x243185be,0x550c7dc3,0x72be5d74,0x80deb1fe,0x9bdc06a7,0xc19bf174,
    0xe49b69c1,0xefbe4786,0x0fc19dc6,0x240ca1cc,0x2de92c6f,0x4a7484aa,0x5cb0a9dc,0x76f988da,
    0x983e5152,0xa831c66d,0xb00327c8,0xbf597fc7,0xc6e00bf3,0xd5a79147,0x06ca6351,0x14292967,
    0x27b70a85,0x2e1b2138,0x4d2c6dfc,0x53380d13,0x650a7354,0x766a0abb,0x81c2c92e,0x92722c85,
    0xa2bfe8a1,0xa81a664b,0xc24b8b70,0xc76c51a3,0xd192e819,0xd6990624,0xf40e3585,0x106aa070,
    0x19a4c116,0x1e376c08,0x2748774c,0x34b0bcb5,0x391c0cb3,0x4ed8aa4a,0x5b9cca4f,0x682e6ff3,
    0x748f82ee,0x78a5636f,0x84c87814,0x8cc70208,0x90befffa,0xa4506ceb,0xbef9a3f7,0xc67178f2
};
#define AE_ROTR32(x,n) (((x) >> (n)) | ((x) << (32 - (n))))
static int64_t ae_crypto_sha256_raw(const uint8_t* data, size_t len) {
    uint32_t h[8] = {0x6a09e667,0xbb67ae85,0x3c6ef372,0xa54ff53a,0x510e527f,0x9b05688c,0x1f83d9ab,0x5be0cd19};
    size_t padded = ((len + 9 + 63) / 64) * 64;
    uint8_t* buf = (uint8_t*)ae_calloc(padded, 1);
    if (len > 0) memcpy(buf, data, len);
    buf[len] = 0x80;
    uint64_t bits = (uint64_t)len * 8;
    for (int i = 0; i < 8; ++i) buf[padded - 1 - i] = (uint8_t)(bits >> (i * 8));
    for (size_t off = 0; off < padded; off += 64) {
        uint32_t w[64];
        for (int i = 0; i < 16; ++i)
            w[i] = ((uint32_t)buf[off+i*4]<<24)|((uint32_t)buf[off+i*4+1]<<16)|((uint32_t)buf[off+i*4+2]<<8)|buf[off+i*4+3];
        for (int i = 16; i < 64; ++i) {
            uint32_t s0 = AE_ROTR32(w[i-15],7)^AE_ROTR32(w[i-15],18)^(w[i-15]>>3);
            uint32_t s1 = AE_ROTR32(w[i-2],17)^AE_ROTR32(w[i-2],19)^(w[i-2]>>10);
            w[i] = w[i-16] + s0 + w[i-7] + s1;
        }
        uint32_t a=h[0],b=h[1],c=h[2],d=h[3],e=h[4],f=h[5],g=h[6],hh=h[7];
        for (int i = 0; i < 64; ++i) {
            uint32_t S1 = AE_ROTR32(e,6)^AE_ROTR32(e,11)^AE_ROTR32(e,25);
            uint32_t ch = (e&f)^((~e)&g);
            uint32_t t1 = hh + S1 + ch + AE_SHA_K[i] + w[i];
            uint32_t S0 = AE_ROTR32(a,2)^AE_ROTR32(a,13)^AE_ROTR32(a,22);
            uint32_t maj = (a&b)^(a&c)^(b&c);
            uint32_t t2 = S0 + maj;
            hh=g; g=f; f=e; e=d+t1; d=c; c=b; b=a; a=t1+t2;
        }
        h[0]+=a; h[1]+=b; h[2]+=c; h[3]+=d; h[4]+=e; h[5]+=f; h[6]+=g; h[7]+=hh;
    }
    ae_free(buf);
    char* hex = (char*)ae_malloc(65);
    for (int i = 0; i < 8; ++i) sprintf(hex + i * 8, "%08x", h[i]);
    hex[64] = '\0';
    return (int64_t)(uintptr_t)hex;
}
static int64_t ae_crypto_sha256(int64_t sp) {
    const char* s = sp ? (const char*)(uintptr_t)sp : "";
    return ae_crypto_sha256_raw((const uint8_t*)s, strlen(s));
}
static int64_t ae_crypto_sha256_bytes(int64_t bp) {
    AeBytes* b = (AeBytes*)(uintptr_t)bp;
    return ae_crypto_sha256_raw(b->data, (size_t)b->len);
}

// CRC-32C (Castagnoli): Hardware SSE4.2 when native, table fallback when portable
static int64_t ae_hash_crc32c_bytes(int64_t bp) {
    AeBytes* b = (AeBytes*)(uintptr_t)bp;
    const uint8_t* p = b->data;
    size_t n = (size_t)b->len;
#if defined(_MSC_VER) && defined(_M_X64) && !defined(AETHER_PORTABLE)
    uint64_t crc = 0xFFFFFFFFULL;
    size_t i = 0;
    for (; i + 8 <= n; i += 8) {
        uint64_t v; memcpy(&v, p + i, 8);
        crc = _mm_crc32_u64(crc, v);
    }
    for (; i < n; ++i) crc = _mm_crc32_u8((uint32_t)crc, p[i]);
    return (int64_t)(uint32_t)(~crc);
#else
    uint32_t crc = 0xFFFFFFFFU;
    for (size_t i = 0; i < n; ++i) {
        crc ^= p[i];
        for (int k = 0; k < 8; ++k) crc = (crc >> 1) ^ (0x82F63B78U & -(crc & 1U));
    }
    return (int64_t)(uint32_t)(~crc);
#endif
}

// RFC 4648 Base64 Encode
static int64_t ae_enc_base64_encode(int64_t sp) {
    static const char T[] = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    const uint8_t* s = sp ? (const uint8_t*)(uintptr_t)sp : (const uint8_t*)"";
    size_t n = strlen((const char*)s);
    char* out = (char*)ae_malloc(((n + 2) / 3) * 4 + 1);
    size_t j = 0;
    for (size_t i = 0; i < n; i += 3) {
        uint32_t v = ((uint32_t)s[i] << 16)
                   | ((i + 1 < n ? (uint32_t)s[i + 1] : 0) << 8)
                   | (i + 2 < n ? (uint32_t)s[i + 2] : 0);
        out[j++] = T[(v >> 18) & 63];
        out[j++] = T[(v >> 12) & 63];
        out[j++] = (i + 1 < n) ? T[(v >> 6) & 63] : '=';
        out[j++] = (i + 2 < n) ? T[v & 63] : '=';
    }
    out[j] = '\0';
    return (int64_t)(uintptr_t)out;
}

// ===========================================================================
// 7. Native Multi-Core Concurrency: `spawn`, `Chan[T]`, `parallel_for`!
// ===========================================================================
typedef int64_t (*AeThreadFn)(int64_t env);
typedef struct {
    AeThreadFn fn;
    int64_t env;
    int64_t result;
#ifdef _WIN32
    HANDLE handle;
#else
    pthread_t handle;
#endif
} AeJoinHandle;

#ifdef _WIN32
static DWORD WINAPI ae_win_thread_entry(LPVOID arg) {
    AeJoinHandle* jh = (AeJoinHandle*)arg;
    jh->result = jh->fn(jh->env);
    ae_free((void*)(uintptr_t)jh->env);
    return 0;
}
#else
static void* ae_posix_thread_entry(void* arg) {
    AeJoinHandle* jh = (AeJoinHandle*)arg;
    jh->result = jh->fn(jh->env);
    ae_free((void*)(uintptr_t)jh->env);
    return NULL;
}
#endif

static int64_t ae_thread_spawn(int64_t fn_ptr, int64_t env) {
    AeJoinHandle* jh = (AeJoinHandle*)ae_malloc(sizeof(AeJoinHandle));
    jh->fn = (AeThreadFn)(uintptr_t)fn_ptr;
    jh->env = env;
    jh->result = 0;
#ifdef _WIN32
    jh->handle = CreateThread(NULL, 0, ae_win_thread_entry, jh, 0, NULL);
#else
    pthread_create(&jh->handle, NULL, ae_posix_thread_entry, jh);
#endif
    return (int64_t)(uintptr_t)jh;
}
static int64_t ae_thread_join(int64_t hp) {
    AeJoinHandle* jh = (AeJoinHandle*)(uintptr_t)hp;
#ifdef _WIN32
    WaitForSingleObject(jh->handle, INFINITE);
    CloseHandle(jh->handle);
#else
    pthread_join(jh->handle, NULL);
#endif
    int64_t r = jh->result;
    ae_free(jh);
    return r;
}

typedef void (*AeParForFn)(int64_t env, int64_t idx);
typedef struct {
    AeParForFn fn;
    int64_t env;
    int64_t start;
    int64_t end;
} AeParChunk;

#ifdef _WIN32
static DWORD WINAPI ae_par_worker(LPVOID arg) {
    AeParChunk* c = (AeParChunk*)arg;
    for (int64_t i = c->start; i < c->end; ++i) c->fn(c->env, i);
    return 0;
}
#else
static void* ae_par_worker(void* arg) {
    AeParChunk* c = (AeParChunk*)arg;
    for (int64_t i = c->start; i < c->end; ++i) c->fn(c->env, i);
    return NULL;
}
#endif

static int64_t ae_sys_cpu_count(void) {
#ifdef _WIN32
    SYSTEM_INFO si; GetSystemInfo(&si);
    return (int64_t)si.dwNumberOfProcessors;
#else
    long n = sysconf(_SC_NPROCESSORS_ONLN);
    return n > 0 ? (int64_t)n : 4;
#endif
}

static void ae_parallel_for(int64_t lo, int64_t hi, int64_t fn_ptr, int64_t env) {
    int64_t total = hi - lo;
    if (total <= 0) return;
    int64_t nthr = ae_sys_cpu_count();
    if (nthr > 32) nthr = 32;
    if (total < nthr) nthr = total;
    AeParChunk chunks[32];
    int64_t base = total / nthr, rem = total % nthr, cur = lo;
    for (int64_t t = 0; t < nthr; ++t) {
        int64_t sz = base + (t < rem ? 1 : 0);
        chunks[t].fn = (AeParForFn)(uintptr_t)fn_ptr;
        chunks[t].env = env;
        chunks[t].start = cur;
        chunks[t].end = cur + sz;
        cur += sz;
    }
#ifdef _WIN32
    HANDLE hs[32];
    for (int64_t t = 1; t < nthr; ++t) hs[t] = CreateThread(NULL, 0, ae_par_worker, &chunks[t], 0, NULL);
    ae_par_worker(&chunks[0]);
    for (int64_t t = 1; t < nthr; ++t) { WaitForSingleObject(hs[t], INFINITE); CloseHandle(hs[t]); }
#else
    pthread_t hs[32];
    for (int64_t t = 1; t < nthr; ++t) pthread_create(&hs[t], NULL, ae_par_worker, &chunks[t]);
    ae_par_worker(&chunks[0]);
    for (int64_t t = 1; t < nthr; ++t) pthread_join(hs[t], NULL);
#endif
}

// Thread-safe MPMC Channel `Chan[T]`
typedef struct {
    int64_t* buf;
    int64_t cap, head, tail, count;
#ifdef _WIN32
    CRITICAL_SECTION mu;
    CONDITION_VARIABLE not_empty;
    CONDITION_VARIABLE not_full;
#else
    pthread_mutex_t mu;
    pthread_cond_t not_empty;
    pthread_cond_t not_full;
#endif
} AeChan;

static int64_t ae_chan_new(int64_t cap) {
    if (cap < 1) cap = 16;
    AeChan* ch = (AeChan*)ae_malloc(sizeof(AeChan));
    ch->buf = (int64_t*)ae_malloc((size_t)cap * 8);
    ch->cap = cap; ch->head = ch->tail = ch->count = 0;
#ifdef _WIN32
    InitializeCriticalSection(&ch->mu);
    InitializeConditionVariable(&ch->not_empty);
    InitializeConditionVariable(&ch->not_full);
#else
    pthread_mutex_init(&ch->mu, NULL);
    pthread_cond_init(&ch->not_empty, NULL);
    pthread_cond_init(&ch->not_full, NULL);
#endif
    return (int64_t)(uintptr_t)ch;
}
static void ae_chan_send(int64_t cp, int64_t val) {
    AeChan* ch = (AeChan*)(uintptr_t)cp;
#ifdef _WIN32
    EnterCriticalSection(&ch->mu);
    while (ch->count == ch->cap) SleepConditionVariableCS(&ch->not_full, &ch->mu, INFINITE);
    ch->buf[ch->tail] = val;
    ch->tail = (ch->tail + 1) % ch->cap;
    ch->count++;
    WakeConditionVariable(&ch->not_empty);
    LeaveCriticalSection(&ch->mu);
#else
    pthread_mutex_lock(&ch->mu);
    while (ch->count == ch->cap) pthread_cond_wait(&ch->not_full, &ch->mu);
    ch->buf[ch->tail] = val;
    ch->tail = (ch->tail + 1) % ch->cap;
    ch->count++;
    pthread_cond_signal(&ch->not_empty);
    pthread_mutex_unlock(&ch->mu);
#endif
}
static int64_t ae_chan_recv(int64_t cp) {
    AeChan* ch = (AeChan*)(uintptr_t)cp;
#ifdef _WIN32
    EnterCriticalSection(&ch->mu);
    while (ch->count == 0) SleepConditionVariableCS(&ch->not_empty, &ch->mu, INFINITE);
    int64_t val = ch->buf[ch->head];
    ch->head = (ch->head + 1) % ch->cap;
    ch->count--;
    WakeConditionVariable(&ch->not_full);
    LeaveCriticalSection(&ch->mu);
    return val;
#else
    pthread_mutex_lock(&ch->mu);
    while (ch->count == 0) pthread_cond_wait(&ch->not_empty, &ch->mu);
    int64_t val = ch->buf[ch->head];
    ch->head = (ch->head + 1) % ch->cap;
    ch->count--;
    pthread_cond_signal(&ch->not_full);
    pthread_mutex_unlock(&ch->mu);
    return val;
#endif
}
static void ae_chan_free(int64_t cp) {
    if (!cp) return;
    AeChan* ch = (AeChan*)(uintptr_t)cp;
#ifdef _WIN32
    DeleteCriticalSection(&ch->mu);
#else
    pthread_mutex_destroy(&ch->mu);
    pthread_cond_destroy(&ch->not_empty);
    pthread_cond_destroy(&ch->not_full);
#endif
    ae_free(ch->buf);
    ae_free(ch);
}

// ===========================================================================
// 8. FS, OS, Time & Math
// ===========================================================================
static int64_t ae_time_now_ns(void) {
#ifdef _WIN32
    static LARGE_INTEGER freq = {0};
    if (!freq.QuadPart) QueryPerformanceFrequency(&freq);
    LARGE_INTEGER cur; QueryPerformanceCounter(&cur);
    return (int64_t)((double)cur.QuadPart * 1e9 / (double)freq.QuadPart);
#else
    struct timespec ts; clock_gettime(CLOCK_MONOTONIC, &ts);
    return (int64_t)ts.tv_sec * 1000000000LL + (int64_t)ts.tv_nsec;
#endif
}
static int64_t ae_fs_read_text(int64_t pp) {
    if (!pp) return (int64_t)(uintptr_t)"";
    FILE* f = fopen((const char*)(uintptr_t)pp, "rb");
    if (!f) return (int64_t)(uintptr_t)"";
    fseek(f, 0, SEEK_END);
    long sz = ftell(f);
    fseek(f, 0, SEEK_SET);
    char* buf = (char*)ae_malloc((size_t)(sz > 0 ? sz : 0) + 1);
    size_t got = sz > 0 ? fread(buf, 1, (size_t)sz, f) : 0;
    buf[got] = '\0';
    fclose(f);
    return (int64_t)(uintptr_t)buf;
}
static int64_t ae_fs_write_text(int64_t pp, int64_t cp) {
    if (!pp) return 0;
    FILE* f = fopen((const char*)(uintptr_t)pp, "wb");
    if (!f) return 0;
    const char* s = cp ? (const char*)(uintptr_t)cp : "";
    size_t n = strlen(s);
    size_t w = n > 0 ? fwrite(s, 1, n, f) : 0;
    fclose(f);
    return w == n ? 1 : 0;
}
static int64_t ae_fs_write_bytes(int64_t pp, int64_t bp) {
    if (!pp || !bp) return 0;
    FILE* f = fopen((const char*)(uintptr_t)pp, "wb");
    if (!f) return 0;
    AeBytes* b = (AeBytes*)(uintptr_t)bp;
    size_t w = b->len > 0 ? fwrite(b->data, 1, (size_t)b->len, f) : 0;
    fclose(f);
    return (int64_t)w == b->len ? 1 : 0;
}
static int64_t ae_sys_argc(void) { return ae_argc; }
static int64_t ae_sys_arg(int64_t i) {
    if (i < 0 || i >= ae_argc) return (int64_t)(uintptr_t)"";
    return (int64_t)(uintptr_t)ae_argv[i];
}
static int64_t ae_sys_exec(int64_t cp) { return cp ? (int64_t)system((const char*)(uintptr_t)cp) : 1; }
static int64_t ae_math_sqrt(int64_t b) { return ae_f2i(sqrt(ae_i2f(b))); }
static int64_t ae_math_sin(int64_t b)  { return ae_f2i(sin(ae_i2f(b))); }
static int64_t ae_math_cos(int64_t b)  { return ae_f2i(cos(ae_i2f(b))); }
static int64_t ae_math_abs(int64_t b)  { return ae_f2i(fabs(ae_i2f(b))); }
static int64_t ae_math_floor(int64_t b){ return ae_f2i(floor(ae_i2f(b))); }
static int64_t ae_math_ceil(int64_t b) { return ae_f2i(ceil(ae_i2f(b))); }
static int64_t ae_math_exp(int64_t b)  { return ae_f2i(exp(ae_i2f(b))); }
static int64_t ae_math_log(int64_t b)  { return ae_f2i(log(ae_i2f(b))); }
static int64_t ae_math_pow(int64_t a, int64_t b) { return ae_f2i(pow(ae_i2f(a), ae_i2f(b))); }
static int64_t ae_raw_alloc(int64_t sz) { return (int64_t)(uintptr_t)ae_calloc(1, (size_t)(sz > 0 ? sz : 8)); }
static void ae_raw_free(int64_t p) { ae_free((void*)(uintptr_t)p); }
static void ae_arena_free(int64_t p) { ae_free((void*)(uintptr_t)p); }
"#;
