// bench/bench_rs.rs — Identical Pure Scalar Rust Baseline (rustc -C opt-level=3)
use std::time::Instant;

fn bench_mandelbrot() -> i64 {
    let size: i64 = 2000;
    let max_iter: i64 = 200;
    let inv = 1.0 / (size as f64);
    let mut total: i64 = 0;
    for py in 0..size {
        let cy = (py as f64) * inv * 2.4 - 1.2;
        for px in 0..size {
            let cx = (px as f64) * inv * 3.0 - 2.0;
            let mut zx = 0.0f64;
            let mut zy = 0.0f64;
            let mut it = 0i64;
            while it < max_iter {
                let zx2 = zx * zx;
                let zy2 = zy * zy;
                if zx2 + zy2 > 4.0 { break; }
                zy = 2.0 * zx * zy + cy;
                zx = zx2 - zy2 + cx;
                it += 1;
            }
            total += it;
        }
    }
    total
}

fn bench_collatz() -> i64 {
    let mut total: i64 = 0;
    for start in 1..=2000000i64 {
        let mut n = start;
        let mut steps = 0i64;
        while n > 1 {
            if (n & 1) == 0 { n >>= 1; } else { n = 3 * n + 1; }
            steps += 1;
        }
        total += steps;
    }
    total
}

fn bench_sieve() -> i64 {
    let limit: usize = 50_000_000;
    let mut flags = vec![0u8; limit + 1];
    let mut i: usize = 2;
    while i * i <= limit {
        if flags[i] == 0 {
            let mut m = i * i;
            while m <= limit { flags[m] = 1; m += i; }
        }
        i += 1;
    }
    let mut count: i64 = 0;
    for k in 2..=limit { if flags[k] == 0 { count += 1; } }
    count
}

fn qsort_rec(a: &mut [i64], lo: isize, hi: isize) {
    if lo >= hi { return; }
    let pivot = a[((lo + hi) >> 1) as usize];
    let mut i = lo;
    let mut j = hi;
    while i <= j {
        while a[i as usize] < pivot { i += 1; }
        while a[j as usize] > pivot { j -= 1; }
        if i <= j { a.swap(i as usize, j as usize); i += 1; j -= 1; }
    }
    if lo < j { qsort_rec(a, lo, j); }
    if i < hi { qsort_rec(a, i, hi); }
}

fn bench_quicksort() -> i64 {
    let n = 2_000_000usize;
    let mut a = Vec::with_capacity(n);
    let mut s = 123456789i64;
    for _ in 0..n {
        s = (s.wrapping_mul(1664525).wrapping_add(1013904223)) & 2147483647;
        a.push(s);
    }
    qsort_rec(&mut a, 0, (n - 1) as isize);
    let mut chk = 0i64;
    for i in 0..1000 { chk = (chk + a[i * 1999]) & 2147483647; }
    chk
}

fn bench_tail_lcg() -> i64 {
    let n = std::hint::black_box(50_000_000i64);
    let mut s = std::hint::black_box(12345i64);
    for _ in 0..n { s = (s.wrapping_mul(1664525).wrapping_add(1013904223)) & 2147483647; }
    s
}

fn bench_nbody() -> i64 {
    let (mut x0, mut y0, mut vx0, mut vy0, m0) = (0.0f64, 0.0, 0.0, 0.0, 39.47841760435743);
    let (mut x1, mut y1, mut vx1, mut vy1, m1) = (4.8414314424647209, -1.1603200440274284, 0.606326392995832, 2.81198684491626, 0.03769367487038949);
    let (mut x2, mut y2, mut vx2, mut vy2, m2) = (8.3433667182445799, 4.1247985641243048, -1.010530334365222, 1.825662371230412, 0.011286326131968767);
    let dt = 0.01f64;
    for _ in 0..5_000_000 {
        let dx01 = x0 - x1; let dy01 = y0 - y1; let d2_01 = dx01*dx01 + dy01*dy01; let mag01 = dt / (d2_01 * d2_01.sqrt());
        vx0 -= dx01*m1*mag01; vy0 -= dy01*m1*mag01; vx1 += dx01*m0*mag01; vy1 += dy01*m0*mag01;
        let dx02 = x0 - x2; let dy02 = y0 - y2; let d2_02 = dx02*dx02 + dy02*dy02; let mag02 = dt / (d2_02 * d2_02.sqrt());
        vx0 -= dx02*m2*mag02; vy0 -= dy02*m2*mag02; vx2 += dx02*m0*mag02; vy2 += dy02*m0*mag02;
        let dx12 = x1 - x2; let dy12 = y1 - y2; let d2_12 = dx12*dx12 + dy12*dy12; let mag12 = dt / (d2_12 * d2_12.sqrt());
        vx1 -= dx12*m2*mag12; vy1 -= dy12*m2*mag12; vx2 += dx12*m1*mag12; vy2 += dy12*m1*mag12;
        x0 += dt*vx0; y0 += dt*vy0; x1 += dt*vx1; y1 += dt*vy1; x2 += dt*vx2; y2 += dt*vy2;
    }
    ((x0 + y0 + x1 + y1 + x2 + y2) * 1000000.0) as i64
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 { return; }
    let t0 = Instant::now();
    let res = match args[1].as_str() {
        "mandelbrot" => bench_mandelbrot(),
        "collatz" => bench_collatz(),
        "sieve" => bench_sieve(),
        "quicksort" => bench_quicksort(),
        "tail_lcg" => bench_tail_lcg(),
        "nbody" => bench_nbody(),
        _ => 0,
    };
    let us = t0.elapsed().as_micros();
    println!("{res} {us}");
}
