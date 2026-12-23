package conv

import (
	"math"
	"testing"
)

func oldDirect[T Float, S Sample[T, S]](x, k []S, mode Mode, out []S, correlation bool) (uint, error) {
	start, n, err := checkLinear(len(x), len(k), mode, len(out))
	if err != nil {
		return 0, err
	}
	for i := range n {
		out[i] = directSum[T](x, k, start+i, correlation)
	}
	return uint(n), nil
}

func TestDirectBlockedMatchesScalarBits(t *testing.T) {
	values := []float64{0, math.Copysign(0, -1), 0.1, -0.3, 1.25, math.SmallestNonzeroFloat64, math.Inf(1), math.Inf(-1), math.NaN()}
	for _, nx := range []int{1, 15, 16, 17, 31, 32, 33, 65, 97} {
		for _, nk := range []int{1, 2, 15, 16, 17, 32, 64, 99} {
			x, k := make([]Real[float64], nx), make([]Real[float64], nk)
			for i := range x {
				x[i].Value = values[i%len(values)]
			}
			for i := range k {
				k[i].Value = values[(i+3)%len(values)]
			}
			for _, mode := range []Mode{ModeFull, ModeSame, ModeValid} {
				if mode == ModeValid && nk > nx {
					continue
				}
				n := must(OutputLen(uint(nx), uint(nk), mode))
				for _, corr := range []bool{false, true} {
					old, got := make([]Real[float64], n), make([]Real[float64], n)
					if _, err := oldDirect[float64](x, k, mode, old, corr); err != nil {
						t.Fatal(err)
					}
					var err error
					if corr {
						_, err = Correlate[float64](x, k, mode, got)
					} else {
						_, err = Convolve[float64](x, k, mode, got)
					}
					if err != nil {
						t.Fatal(err)
					}
					for i := range old {
						if math.Float64bits(old[i].Value) != math.Float64bits(got[i].Value) {
							t.Fatalf("nx=%d nk=%d mode=%v corr=%t i=%d: %x != %x", nx, nk, mode, corr, i, math.Float64bits(old[i].Value), math.Float64bits(got[i].Value))
						}
					}
				}
			}
		}
	}
}
