package conv

import (
	"errors"
	"fmt"
	"math"
	"math/big"
	"testing"
)

// Each entry pairs a measured transform with the ordinary transform whose bits it preserves.
type measured1D[T Float] struct {
	name                string
	circular, correlate bool
	plain               func(x, k []Real[T], mode Mode, out []Real[T], scratch []Complex[T]) (uint, error)
	measured            func(x, k []Real[T], sd StdDevs[T], mode Mode, out, std, work []Real[T], scratch []Complex[T]) (uint, error)
}

func measuredForms[T Float]() []measured1D[T] {
	return []measured1D[T]{
		{"direct", false, false, func(x, k []Real[T], m Mode, o []Real[T], _ []Complex[T]) (uint, error) {
			return Convolve[T](x, k, m, o)
		}, func(x, k []Real[T], s StdDevs[T], m Mode, o, u, w []Real[T], _ []Complex[T]) (uint, error) {
			return ConvolveU(x, k, s, m, o, u, w)
		}},
		{"correlate", false, true, func(x, k []Real[T], m Mode, o []Real[T], _ []Complex[T]) (uint, error) {
			return Correlate[T](x, k, m, o)
		}, func(x, k []Real[T], s StdDevs[T], m Mode, o, u, w []Real[T], _ []Complex[T]) (uint, error) {
			return CorrelateU(x, k, s, m, o, u, w)
		}},
		{"fft", false, false, Fftconvolve[T, Real[T]], FftconvolveU[T]},
		{"fftcorrelate", false, true, Fftcorrelate[T, Real[T]], FftcorrelateU[T]},
		{"oa", false, false, Oaconvolve[T, Real[T]], OaconvolveU[T]},
		{"oacorrelate", false, true, Oacorrelate[T, Real[T]], OacorrelateU[T]},
		{"circular", true, false, func(x, k []Real[T], _ Mode, o []Real[T], _ []Complex[T]) (uint, error) {
			return CircularConvolve[T](x, k, o)
		}, func(x, k []Real[T], s StdDevs[T], _ Mode, o, u, w []Real[T], _ []Complex[T]) (uint, error) {
			return CircularConvolveU(x, k, s, o, u, w)
		}},
		{"circularcorrelate", true, true, func(x, k []Real[T], _ Mode, o []Real[T], _ []Complex[T]) (uint, error) {
			return CircularCorrelate[T](x, k, o)
		}, func(x, k []Real[T], s StdDevs[T], _ Mode, o, u, w []Real[T], _ []Complex[T]) (uint, error) {
			return CircularCorrelateU(x, k, s, o, u, w)
		}},
		{"volume", false, false, func(x, k []Real[T], m Mode, o []Real[T], _ []Complex[T]) (uint, error) {
			return Convolve3d[T](x, [3]uint{1, 1, uint(len(x))}, k, [3]uint{1, 1, uint(len(k))}, m, o)
		}, func(x, k []Real[T], sd StdDevs[T], m Mode, o, u, w []Real[T], _ []Complex[T]) (uint, error) {
			return Convolve3dU(x, [3]uint{1, 1, uint(len(x))}, k, [3]uint{1, 1, uint(len(k))}, sd, m, o, u, w)
		}},
		{"circularvolume", true, false, func(x, k []Real[T], _ Mode, o []Real[T], _ []Complex[T]) (uint, error) {
			return CircularConvolve3d[T](x, [3]uint{1, 1, uint(len(x))}, k, [3]uint{1, 1, uint(len(k))}, o)
		}, func(x, k []Real[T], sd StdDevs[T], _ Mode, o, u, w []Real[T], _ []Complex[T]) (uint, error) {
			return CircularConvolve3dU(x, [3]uint{1, 1, uint(len(x))}, k, [3]uint{1, 1, uint(len(k))}, sd, o, u, w)
		}},
	}
}

// Independent scatter sum, including the product-of-variances term for two measured inputs.
func varianceDefinition[T Float](f measured1D[T], x, k []Real[T], sd StdDevs[T], mode Mode) []float64 {
	n := len(x) + len(k) - 1
	if f.circular {
		n = len(x)
	}
	full := make([]float64, n)
	for i, a := range x {
		for j, b := range k {
			kj := j
			if f.correlate && !f.circular {
				kj = len(k) - 1 - j
			}
			at := i + kj
			if f.circular {
				if f.correlate {
					at = i - j + len(x)
				}
				at %= len(x)
			}
			sx, sk := float64(sdAt(sd.StdDev, i)), float64(sdAt(sd.StdDevK, j))
			av, bv := float64(a.Value), float64(b.Value)
			full[at] += sx*sx*bv*bv + av*av*sk*sk + sx*sx*sk*sk
		}
	}
	if f.circular {
		return full
	}
	start, nout, err := window(uint(len(x)), uint(len(k)), mode)
	if err != nil {
		panic(err)
	}
	return full[start : start+nout]
}

func checkMeasuredForms[T Float](t *testing.T) {
	t.Helper()
	for _, f := range measuredForms[T]() {
		for _, m := range []Mode{ModeFull, ModeSame, ModeValid} {
			if f.circular && m != ModeFull {
				continue
			}
			t.Run(fmt.Sprintf("%s/%s", f.name, m), func(t *testing.T) {
				x, k := make([]Real[T], 73), make([]Real[T], 5)
				for i := range x {
					x[i].Value = T(float64(i%11) - 4.25)
				}
				for i := range k {
					k[i].Value = T(float64(i) - 1.5)
				}
				n := must(OutputLen(uint(len(x)), uint(len(k)), m))
				if f.circular {
					n = uint(len(x))
				}
				wl := 2*len(x) + 2*len(k) + int(n)
				scratch := make([]Complex[T], must(FftScratchLen(uint(len(x)), uint(len(k)))))
				plain, out, std, work := make([]Real[T], n+1), make([]Real[T], n+1), make([]Real[T], n+1), make([]Real[T], wl)
				plain[n].Value, out[n].Value, std[n].Value = 99, 99, 99
				if got, err := f.plain(x, k, m, plain, scratch); err != nil || got != n {
					t.Fatal(got, err)
				}
				checkMeasuredValues(t, f, m, x, k, plain, out, std, work, scratch)
				zero := StdDevs[T]{StdDev: []Real[T]{{}}, StdDevK: []Real[T]{{}}}
				if _, err := f.measured(x, k, zero, m, out, std, work, scratch); err != nil {
					t.Fatal(err)
				}
				for _, v := range std[:n] {
					if math.Float64bits(float64(v.Value)) != 0 {
						t.Fatal("nonzero uncertainty")
					}
				}
				if out[n].Value != 99 || std[n].Value != 99 {
					t.Fatal("output tail overwritten")
				}
				checkMeasuredErrors(t, f, m, x, k, out, std, work, scratch)
				for _, tc := range []struct {
					name    string
					o, u, w []Real[T]
					s       []Complex[T]
				}{
					{"out_std", out, std[:n-1], work, scratch}, {"work", out, std, work[:wl-1], scratch}, {"out", out[:n-1], std, work, scratch},
				} {
					_, err := f.measured(x, k, zero, m, tc.o, tc.u, tc.w, tc.s)
					if uErrName(t, err) != tc.name {
						t.Fatal(tc.name, err)
					}
				}
			})
		}
	}
}

func checkMeasuredValues[T Float](t *testing.T, f measured1D[T], m Mode, x, k, plain, out, std, work []Real[T], scratch []Complex[T]) {
	t.Helper()
	n := uint(len(plain) - 1)
	for _, scalar := range []bool{false, true} {
		for _, fixedKernel := range []bool{false, true} {
			sd := StdDevs[T]{StdDev: make([]Real[T], len(x)), StdDevK: make([]Real[T], len(k))}
			for i := range sd.StdDev {
				sd.StdDev[i].Value = T(float64(i%3+1) / 16)
			}
			for i := range sd.StdDevK {
				if !fixedKernel {
					sd.StdDevK[i].Value = T(float64(i%2+1) / 32)
				}
			}
			if scalar {
				sd.StdDev = sd.StdDev[:1]
				sd.StdDevK = sd.StdDevK[:1]
			}
			if got, err := f.measured(x, k, sd, m, out, std, work, scratch); err != nil || got != n {
				t.Fatal(got, err)
			}
			want := varianceDefinition(f, x, k, sd, m)
			for i := range int(n) {
				if math.Float64bits(float64(out[i].Value)) != math.Float64bits(float64(plain[i].Value)) {
					t.Fatalf("value bits %d", i)
				}
				if d := math.Abs(float64(std[i].Value) - math.Sqrt(want[i])); d > 2e-5*(1+math.Sqrt(want[i])) {
					t.Fatalf("uncertainty %d: %g", i, d)
				}
			}
		}
	}
}

func checkMeasuredErrors[T Float](t *testing.T, f measured1D[T], m Mode, x, k, out, std, work []Real[T], scratch []Complex[T]) {
	t.Helper()
	zero := StdDevs[T]{StdDev: []Real[T]{{}}, StdDevK: []Real[T]{{}}}
	for _, bad := range [][]Real[T]{nil, make([]Real[T], 2), {{Value: -1}}, {{Value: T(math.NaN())}}, {{Value: T(math.Inf(1))}}, {{Value: T(math.Inf(-1))}}} {
		for _, kernel := range []bool{false, true} {
			sd := zero
			name := "std_dev"
			if kernel {
				sd.StdDevK = bad
				name = "std_dev_k"
			} else {
				sd.StdDev = bad
			}
			_, err := f.measured(x, k, sd, m, out, std, work, scratch)
			if uErrName(t, err) != name {
				t.Fatal(name, err)
			}
		}
	}
}

func TestOneDimensionalMeasuredFloat64(t *testing.T) { checkMeasuredForms[float64](t) }
func TestOneDimensionalMeasuredFloat32(t *testing.T) { checkMeasuredForms[float32](t) }

func TestExactLengthOverflowMatchesRust(t *testing.T) {
	if _, err := ExactScratchLen(^uint(0), 1); !errors.Is(err, ErrNoValue) {
		t.Fatalf("checked nx+nk must fail: %v", err)
	}
}

func TestExactLongMatchesIntegerDefinition(t *testing.T) {
	for _, nk := range []int{31, 32, 33, 70} {
		x, k := make([]int64, 107), make([]int64, nk)
		for i := range x {
			x[i] = int64(i%7-3) * (1 << 51)
		}
		for j := range k {
			k[j] = int64(j%5-2) * (1 << 49)
		}
		out := make([]Int128, len(x)+len(k))
		out[len(out)-1] = Int128{Lo: 99}
		scratch := make([]uint64, must(ExactScratchLen(uint(len(x)), uint(len(k)))))
		n, err := ConvolveExact(x, k, out, scratch)
		if err != nil {
			t.Fatal(err)
		}
		want := make([]big.Int, n)
		for i, a := range x {
			for j, b := range k {
				want[i+j].Add(&want[i+j], new(big.Int).Mul(big.NewInt(a), big.NewInt(b)))
			}
		}
		for i := range int(n) {
			if out[i].Big().Cmp(&want[i]) != 0 {
				t.Fatalf("%d/%d", nk, i)
			}
		}
		if out[n].Lo != 99 {
			t.Fatal("tail")
		}
	}
}

func TestAmplitudePhaseConditioning(t *testing.T) {
	for _, z := range []Complex[float64]{NewComplex(1e-200, 1e-200), NewComplex(1e200, 1e200)} {
		amp, _, as, ps, flag := AmplitudePhase(z, ComplexVariance[float64]{})
		if flag || !isFinite(amp) || math.Float64bits(as) != 0 || math.Float64bits(ps) != 0 {
			t.Fatalf("scale %v: %g %g %v", z, as, ps, flag)
		}
	}
	for _, tc := range []struct {
		z Complex[float64]
		v ComplexVariance[float64]
	}{
		{NewComplex(0.01, 0.0), ComplexVariance[float64]{VarRe: 1, VarIm: 1}},
		{NewComplex(3.0, 4.0), ComplexVariance[float64]{VarRe: 1, VarIm: 1, Cov: 2}},
	} {
		_, _, as, ps, flag := AmplitudePhase(tc.z, tc.v)
		if !flag || !math.IsNaN(as) || !math.IsNaN(ps) {
			t.Fatal("unresolved or invalid covariance must flag")
		}
	}
}
