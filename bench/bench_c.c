// bench/bench_c.c — Identical Pure Scalar C Baseline (MSVC /O2 /Oi /Ot /fp:precise)
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <math.h>
#define WIN32_LEAN_AND_MEAN
#include <windows.h>

static int64_t now_ns(void) {
    static LARGE_INTEGER f = {0};
    if (!f.QuadPart) QueryPerformanceFrequency(&f);
    LARGE_INTEGER c; QueryPerformanceCounter(&c);
    return (int64_t)((double)c.QuadPart * 1e9 / (double)f.QuadPart);
}

static int64_t bench_mandelbrot(void) {
    int64_t size = 2000, max_iter = 200, total = 0;
    double inv = 1.0 / (double)size;
    for (int64_t py = 0; py < size; ++py) {
        double cy = (double)py * inv * 2.4 - 1.2;
        for (int64_t px = 0; px < size; ++px) {
            double cx = (double)px * inv * 3.0 - 2.0;
            double zx = 0.0, zy = 0.0;
            int64_t it = 0;
            while (it < max_iter) {
                double zx2 = zx * zx, zy2 = zy * zy;
                if (zx2 + zy2 > 4.0) break;
                zy = 2.0 * zx * zy + cy;
                zx = zx2 - zy2 + cx;
                it++;
            }
            total += it;
        }
    }
    return total;
}

static int64_t bench_collatz(void) {
    int64_t total = 0;
    for (int64_t start = 1; start <= 2000000; ++start) {
        int64_t n = start, steps = 0;
        while (n > 1) {
            if ((n & 1) == 0) n >>= 1; else n = 3 * n + 1;
            steps++;
        }
        total += steps;
    }
    return total;
}

static int64_t bench_sieve(void) {
    int64_t limit = 50000000;
    uint8_t* flags = (uint8_t*)calloc((size_t)(limit + 1), 1);
    for (int64_t i = 2; i * i <= limit; ++i) {
        if (!flags[i]) {
            for (int64_t m = i * i; m <= limit; m += i) flags[m] = 1;
        }
    }
    int64_t count = 0;
    for (int64_t k = 2; k <= limit; ++k) if (!flags[k]) count++;
    free(flags);
    return count;
}

static void qsort_rec(int64_t* a, int64_t lo, int64_t hi) {
    if (lo >= hi) return;
    int64_t pivot = a[(lo + hi) >> 1], i = lo, j = hi;
    while (i <= j) {
        while (a[i] < pivot) i++;
        while (a[j] > pivot) j--;
        if (i <= j) { int64_t t = a[i]; a[i] = a[j]; a[j] = t; i++; j--; }
    }
    if (lo < j) qsort_rec(a, lo, j);
    if (i < hi) qsort_rec(a, i, hi);
}

static int64_t bench_quicksort(void) {
    int64_t n = 2000000;
    int64_t* a = (int64_t*)malloc((size_t)n * 8);
    int64_t s = 123456789;
    for (int64_t i = 0; i < n; ++i) {
        s = (s * 1664525LL + 1013904223LL) & 2147483647LL;
        a[i] = s;
    }
    qsort_rec(a, 0, n - 1);
    int64_t chk = 0;
    for (int64_t i = 0; i < 1000; ++i) chk = (chk + a[i * 1999]) & 2147483647LL;
    free(a);
    return chk;
}

static int64_t bench_tail_lcg(void) {
    volatile int64_t n_in = 50000000;
    int64_t n = n_in;
    int64_t s = 12345;
    for (int64_t i = 0; i < n; ++i) s = (s * 1664525LL + 1013904223LL) & 2147483647LL;
    return s;
}

static int64_t bench_nbody(void) {
    double x0=0.0, y0=0.0, vx0=0.0, vy0=0.0, m0=39.47841760435743;
    double x1=4.8414314424647209, y1=-1.1603200440274284, vx1=0.606326392995832, vy1=2.81198684491626, m1=0.03769367487038949;
    double x2=8.3433667182445799, y2=4.1247985641243048, vx2=-1.010530334365222, vy2=1.825662371230412, m2=0.011286326131968767;
    double dt = 0.01;
    for (int64_t step = 0; step < 5000000; ++step) {
        double dx01 = x0 - x1, dy01 = y0 - y1, d2_01 = dx01*dx01 + dy01*dy01, mag01 = dt / (d2_01 * sqrt(d2_01));
        vx0 -= dx01*m1*mag01; vy0 -= dy01*m1*mag01; vx1 += dx01*m0*mag01; vy1 += dy01*m0*mag01;
        double dx02 = x0 - x2, dy02 = y0 - y2, d2_02 = dx02*dx02 + dy02*dy02, mag02 = dt / (d2_02 * sqrt(d2_02));
        vx0 -= dx02*m2*mag02; vy0 -= dy02*m2*mag02; vx2 += dx02*m0*mag02; vy2 += dy02*m0*mag02;
        double dx12 = x1 - x2, dy12 = y1 - y2, d2_12 = dx12*dx12 + dy12*dy12, mag12 = dt / (d2_12 * sqrt(d2_12));
        vx1 -= dx12*m2*mag12; vy1 -= dy12*m2*mag12; vx2 += dx12*m1*mag12; vy2 += dy12*m1*mag12;
        x0 += dt*vx0; y0 += dt*vy0; x1 += dt*vx1; y1 += dt*vy1; x2 += dt*vx2; y2 += dt*vy2;
    }
    return (int64_t)((x0 + y0 + x1 + y1 + x2 + y2) * 1000000.0);
}

int main(int argc, char** argv) {
    if (argc < 2) return 1;
    int64_t t0 = now_ns(), res = 0;
    if (strcmp(argv[1], "mandelbrot") == 0) res = bench_mandelbrot();
    else if (strcmp(argv[1], "collatz") == 0) res = bench_collatz();
    else if (strcmp(argv[1], "sieve") == 0) res = bench_sieve();
    else if (strcmp(argv[1], "quicksort") == 0) res = bench_quicksort();
    else if (strcmp(argv[1], "tail_lcg") == 0) res = bench_tail_lcg();
    else if (strcmp(argv[1], "nbody") == 0) res = bench_nbody();
    int64_t us = (now_ns() - t0) / 1000;
    printf("%lld %lld\n", (long long)res, (long long)us);
    return 0;
}
