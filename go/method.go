package conv

import "math/bits"

func satMul5(a, b uint) uint {
	hi, lo := bits.Mul(a, b)
	if hi != 0 {
		return ^uint(0)
	}
	return lo
}

func satAdd5(a, b uint) uint {
	v, c := bits.Add(a, b, 0)
	if c != 0 {
		return ^uint(0)
	}
	return v
}

// MethodCost returns a model cost in real operations, saturated at max uint.
// Direct: d*nx*nk (d=2 real, 8 complex); FFT: 30*(L/2)*log2(L)+6*L, L=FftLen.
// Overlap-add: (1+2*b)*10*(N/2)*log2(N)+b*6*N, N=OaBlockLen, b=ceil(nx/(N-nk+1)).
// Lengths are samples. Errors: InvalidInputError for zero nx then nk;
// NoValueError for unavailable FFT lengths. Cost overflow succeeds.
func MethodCost(method Method, nx, nk uint, complexSamples bool) (uint, error) {
	if _, _, e := window(nx, nk, ModeSame); e != nil {
		return 0, e
	}
	switch method {
	case MethodDirect:
		d := uint(2)
		if complexSamples {
			d = 8
		}
		return satMul5(satMul5(d, nx), nk), nil
	case MethodFft, MethodOverlapAdd:
		length := FftLen
		if method == MethodOverlapAdd {
			length = OaBlockLen
		}
		n, e := length(nx, nk)
		if e != nil {
			return 0, e
		}
		transforms, blocks := uint(3), uint(1)
		if method == MethodOverlapAdd {
			capacity := n - nk + 1
			blocks = nx / capacity
			if nx%capacity != 0 {
				blocks++
			}
			transforms = satAdd5(1, satMul5(2, blocks))
		}
		cost := satMul5(satMul5(satMul5(transforms, 10), n/2), uint(bits.TrailingZeros(n)))
		return satAdd5(cost, satMul5(satMul5(blocks, 6), n)), nil
	}
	return 0, invalid("method", "unknown method")
}

// ChooseMethod minimizes MethodCost(nx,nk), with unitless result; ties prefer
// Direct, FFT, then OverlapAdd, skipping unavailable lengths. Nonfinite selects
// Direct. Errors: InvalidInputError for zero nx then nk, even if finite=false.
func ChooseMethod(nx, nk uint, complexSamples, finite bool) (Method, error) {
	cost, err := MethodCost(MethodDirect, nx, nk, complexSamples)
	best := MethodDirect
	if err != nil || !finite {
		return best, err
	}
	for _, m := range []Method{MethodFft, MethodOverlapAdd} {
		if c, e := MethodCost(m, nx, nk, complexSamples); e == nil && c < cost {
			best, cost = m, c
		}
	}
	return best, nil
}
