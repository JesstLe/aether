// bench/bench_go.go — Identical Pure Scalar Go 1.26 Baseline
package main

import (
	"fmt"
	"math"
	"os"
	"time"
)

func benchMandelbrot() int64 {
	const size, maxIter int64 = 2000, 200
	inv := 1.0 / float64(size)
	var total int64
	for py := int64(0); py < size; py++ {
		cy := float64(py)*inv*2.4 - 1.2
		for px := int64(0); px < size; px++ {
			cx := float64(px)*inv*3.0 - 2.0
			var zx, zy float64
			var it int64
			for it < maxIter {
				zx2, zy2 := zx*zx, zy*zy
				if zx2+zy2 > 4.0 {
					break
				}
				zy = 2.0*zx*zy + cy
				zx = zx2 - zy2 + cx
				it++
			}
			total += it
		}
	}
	return total
}

func benchCollatz() int64 {
	var total int64
	for start := int64(1); start <= 2000000; start++ {
		n, steps := start, int64(0)
		for n > 1 {
			if (n & 1) == 0 {
				n >>= 1
			} else {
				n = 3*n + 1
			}
			steps++
		}
		total += steps
	}
	return total
}

func benchSieve() int64 {
	const limit = 50000000
	flags := make([]byte, limit+1)
	for i := 2; i*i <= limit; i++ {
		if flags[i] == 0 {
			for m := i * i; m <= limit; m += i {
				flags[m] = 1
			}
		}
	}
	var count int64
	for k := 2; k <= limit; k++ {
		if flags[k] == 0 {
			count++
		}
	}
	return count
}

func qsortRec(a []int64, lo, hi int) {
	if lo >= hi {
		return
	}
	pivot := a[(lo+hi)>>1]
	i, j := lo, hi
	for i <= j {
		for a[i] < pivot {
			i++
		}
		for a[j] > pivot {
			j--
		}
		if i <= j {
			a[i], a[j] = a[j], a[i]
			i++
			j--
		}
	}
	if lo < j {
		qsortRec(a, lo, j)
	}
	if i < hi {
		qsortRec(a, i, hi)
	}
}

func benchQuicksort() int64 {
	const n = 2000000
	a := make([]int64, n)
	var s int64 = 123456789
	for i := 0; i < n; i++ {
		s = (s*1664525 + 1013904223) & 2147483647
		a[i] = s
	}
	qsortRec(a, 0, n-1)
	var chk int64
	for i := 0; i < 1000; i++ {
		chk = (chk + a[i*1999]) & 2147483647
	}
	return chk
}

func benchTailLcg() int64 {
	var s int64 = 12345
	for i := 0; i < 50000000; i++ {
		s = (s*1664525 + 1013904223) & 2147483647
	}
	return s
}

func benchNbody() int64 {
	x0, y0, vx0, vy0, m0 := 0.0, 0.0, 0.0, 0.0, 39.47841760435743
	x1, y1, vx1, vy1, m1 := 4.8414314424647209, -1.1603200440274284, 0.606326392995832, 2.81198684491626, 0.03769367487038949
	x2, y2, vx2, vy2, m2 := 8.3433667182445799, 4.1247985641243048, -1.010530334365222, 1.825662371230412, 0.011286326131968767
	dt := 0.01
	for step := 0; step < 5000000; step++ {
		dx01, dy01 := x0-x1, y0-y1
		d2_01 := dx01*dx01 + dy01*dy01
		mag01 := dt / (d2_01 * math.Sqrt(d2_01))
		vx0 -= dx01 * m1 * mag01
		vy0 -= dy01 * m1 * mag01
		vx1 += dx01 * m0 * mag01
		vy1 += dy01 * m0 * mag01

		dx02, dy02 := x0-x2, y0-y2
		d2_02 := dx02*dx02 + dy02*dy02
		mag02 := dt / (d2_02 * math.Sqrt(d2_02))
		vx0 -= dx02 * m2 * mag02
		vy0 -= dy02 * m2 * mag02
		vx2 += dx02 * m0 * mag02
		vy2 += dy02 * m0 * mag02

		dx12, dy12 := x1-x2, y1-y2
		d2_12 := dx12*dx12 + dy12*dy12
		mag12 := dt / (d2_12 * math.Sqrt(d2_12))
		vx1 -= dx12 * m2 * mag12
		vy1 -= dy12 * m2 * mag12
		vx2 += dx12 * m1 * mag12
		vy2 += dy12 * m1 * mag12

		x0 += dt * vx0
		y0 += dt * vy0
		x1 += dt * vx1
		y1 += dt * vy1
		x2 += dt * vx2
		y2 += dt * vy2
	}
	return int64((x0 + y0 + x1 + y1 + x2 + y2) * 1000000.0)
}

func main() {
	if len(os.Args) < 2 {
		return
	}
	t0 := time.Now()
	var res int64
	switch os.Args[1] {
	case "mandelbrot":
		res = benchMandelbrot()
	case "collatz":
		res = benchCollatz()
	case "sieve":
		res = benchSieve()
	case "quicksort":
		res = benchQuicksort()
	case "tail_lcg":
		res = benchTailLcg()
	case "nbody":
		res = benchNbody()
	}
	us := time.Since(t0).Microseconds()
	fmt.Printf("%d %d\n", res, us)
}
