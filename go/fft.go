package conv

import (
	"math"
	"math/bits"
)

// twiddles fills w with the twiddle factors of FFT length 2 len(w):
// w[j] = exp(-2 pi i j / n), computed in float64 for each index and rounded to T.
func twiddles[T Float](w []Complex[T]) {
	n := indexF64(len(w)) * 2.0
	for j := range w {
		t := 2 * math.Pi * (indexF64(j) / n)
		w[j] = NewComplex(fromF64[T](math.Cos(t)), fromF64[T](-math.Sin(t)))
	}
}

// fft is the in-place radix-2 FFT of data (forward: sum_t data[t] exp(-2 pi i t f / n);
// inverse: the sign +, not scaled). w holds the twiddles of n = len(data).
// Errors: InvalidInputError "data" when n is not a power of two; "w" when
// len(w) != n/2.
func fft[T Float](data, w []Complex[T], inverse bool) error {
	n := len(data)
	if n == 0 || n&(n-1) != 0 {
		return invalid("data", "the FFT length must be a power of two")
	}
	if len(w) != n/2 {
		return invalid("w", "the twiddle table must have n / 2 values")
	}
	if n == 1 {
		return nil
	}
	shift := bits.UintSize - bits.TrailingZeros(uint(n))
	for i := range n {
		if r := int(bits.Reverse(uint(i)) >> shift); i < r {
			data[i], data[r] = data[r], data[i]
		}
	}
	for m := 2; m <= n; m *= 2 {
		butterflies(data, w, m, n/m, inverse)
	}
	return nil
}

func butterflies[T Float](data, w []Complex[T], m, stride int, inverse bool) {
	half := m / 2
	for base := 0; base+m <= len(data); base += m {
		for j := range half {
			t := w[j*stride]
			if inverse {
				t = t.Conj()
			}
			p := data[base+j+half].Mul(t)
			a := data[base+j]
			data[base+j] = a.Add(p)
			data[base+j+half] = a.Sub(p)
		}
	}
}
