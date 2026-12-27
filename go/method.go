package conv

import (
	"math"
	"math/bits"
)

func satMul5(a, b uint) uint {
	hi, lo := bits.Mul(a, b)
	if hi != 0 {
		return ^uint(0)
	}
	return lo
}

func satMul64(a, b uint64) uint64 {
	hi, lo := bits.Mul64(a, b)
	if hi != 0 {
		return math.MaxUint64
	}
	return lo
}

func satAdd64(a, b uint64) uint64 {
	v, c := bits.Add64(a, b, 0)
	if c != 0 {
		return math.MaxUint64
	}
	return v
}

// costU64 is the model cost in uint64 on every platform, so ChooseMethod does not
// depend on the width of uint. Steps saturate at math.MaxUint64.
func costU64(method Method, nx, nk uint, complexSamples bool) (uint64, error) {
	if _, _, e := window(nx, nk, ModeSame); e != nil {
		return 0, e
	}
	switch method {
	case MethodDirect:
		d := uint64(2)
		if complexSamples {
			d = 8
		}
		return satMul64(satMul64(d, uint64(nx)), uint64(nk)), nil
	case MethodFft, MethodOverlapAdd:
		length := FftLen
		if method == MethodOverlapAdd {
			length = OaBlockLen
		}
		n64, e := length(nx, nk)
		if e != nil {
			return 0, e
		}
		n := uint64(n64)
		transforms, blocks := uint64(3), uint64(1)
		if method == MethodOverlapAdd {
			capacity := n - uint64(nk) + 1
			blocks = uint64(nx) / capacity
			if uint64(nx)%capacity != 0 {
				blocks++
			}
			transforms = satAdd64(1, satMul64(2, blocks))
		}
		// n is a power of two, so its log2 is the count of halvings down to 1.
		var log2n uint64
		for v := n; v > 1; v >>= 1 {
			log2n++
		}
		cost := satMul64(satMul64(satMul64(transforms, 10), n/2), log2n)
		return satAdd64(cost, satMul64(satMul64(blocks, 6), n)), nil
	}
	return 0, invalid("method", "unknown method")
}

// MethodCost returns a model cost in real operations, saturated at max uint.
// Direct: d*nx*nk (d=2 real, 8 complex); FFT: 30*(L/2)*log2(L)+6*L, L=FftLen.
// Overlap-add: (1+2*b)*10*(N/2)*log2(N)+b*6*N, N=OaBlockLen, b=ceil(nx/(N-nk+1)).
// Lengths are samples. Errors: InvalidInputError for zero nx then nk;
// NoValueError for unavailable FFT lengths. Cost overflow succeeds.
// In WebAssembly (32-bit uint) the largest cost that MethodCost can show is 4294967295.
func MethodCost(method Method, nx, nk uint, complexSamples bool) (uint, error) {
	c, err := costU64(method, nx, nk, complexSamples)
	if err != nil {
		return 0, err
	}
	if c > uint64(^uint(0)) {
		return ^uint(0), nil
	}
	return uint(c), nil
}

// ChooseMethod minimizes MethodCost(nx,nk), with unitless result; ties prefer
// Direct, FFT, then OverlapAdd, skipping unavailable lengths. Nonfinite selects
// Direct. Errors: InvalidInputError for zero nx then nk, even if finite=false.
// Costs are compared as uint64 on every platform.
func ChooseMethod(nx, nk uint, complexSamples, finite bool) (Method, error) {
	cost, err := costU64(MethodDirect, nx, nk, complexSamples)
	best := MethodDirect
	if err != nil || !finite {
		return best, err
	}
	for _, m := range []Method{MethodFft, MethodOverlapAdd} {
		if c, e := costU64(m, nx, nk, complexSamples); e == nil && c < cost {
			best, cost = m, c
		}
	}
	return best, nil
}
