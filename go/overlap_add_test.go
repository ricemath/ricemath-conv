package conv

import (
	"math"
	"testing"
)

func part5ReplayKinds(t *testing.T, name string,
	r func([]Real[float64], []Real[float64], Mode, []Real[float64], []Complex[float64]) (uint, error),
	z func([]Complex[float64], []Complex[float64], Mode, []Complex[float64], []Complex[float64]) (uint, error),
	r32 func([]Real[float32], []Real[float32], Mode, []Real[float32], []Complex[float32]) (uint, error),
	z32 func([]Complex[float32], []Complex[float32], Mode, []Complex[float32], []Complex[float32]) (uint, error), want Report,
) {
	t.Helper()
	counts := [3]int{want.Rows, want.ErrorRows, want.XRows}
	replayLinear(t, name, counts, withScratch(r), withScratch(z))
	replayLinear(t, name, counts, withScratch(r32), withScratch(z32))
}

func TestOaconvolveOacorrelateReplays(t *testing.T) {
	for _, c := range []struct {
		name     string
		rows, xr int
	}{{"oaconvolve", 77, 72}, {"oacorrelate", 75, 70}} {
		r, z := Oaconvolve[float64, Real[float64]], Oaconvolve[float64, Complex[float64]]
		r32, z32 := Oaconvolve[float32, Real[float32]], Oaconvolve[float32, Complex[float32]]
		if c.name == "oacorrelate" {
			r, z = Oacorrelate[float64, Real[float64]], Oacorrelate[float64, Complex[float64]]
			r32, z32 = Oacorrelate[float32, Real[float32]], Oacorrelate[float32, Complex[float32]]
		}
		// replayFloat visits both sample kinds through separate callbacks below.
		part5ReplayKinds(t, c.name, r, z, r32, z32, Report{Rows: c.rows, ErrorRows: 5, XRows: c.xr})
	}
}

func signal5[T Float, S Sample[T, S]](n int, phase float64) []S {
	var zero S
	out := make([]S, n)
	for i := range out {
		v := math.Sin(phase * float64(i))
		out[i] = zero.FromComplex(NewComplex(T(v+0.25), T(v*0.5)))
	}
	return out
}

func overlapEquality5[T Float, S Sample[T, S]](t *testing.T) {
	t.Helper()
	k := signal5[T, S](9, 1.1)
	for _, nx := range []int{10, 119, 120, 121, 239, 240, 241, 359, 360, 361, 400, 480, 481} {
		x := signal5[T, S](nx, 0.37)
		block := must(OaBlockLen(uint(nx), 9))
		for _, mode := range []Mode{ModeFull, ModeSame, ModeValid} {
			n := must(OutputLen(uint(nx), 9, mode))
			a, b := make([]S, n+1), make([]S, n)
			var zero S
			sentinel := zero.FromComplex(NewComplex(T(7), T(0)))
			a[n] = sentinel
			s := make([]Complex[T], must(FftScratchLen(uint(nx), 9)))
			if got, err := Oaconvolve(x, k, mode, a, s); err != nil || got != n {
				t.Fatal(got, err)
			}
			if a[n].ToComplex() != sentinel.ToComplex() {
				t.Fatal("tail written")
			}
			bound := 8 * float64(epsilon[T]()) * math.Max(1, math.Log2(float64(block))) * sampleNorm5(x) * sampleNorm5(k)
			for _, f := range []linearFn[T, S]{withScratch(Fftconvolve[T, S]), Convolve[T, S]} {
				if _, err := f(x, k, mode, b); err != nil {
					t.Fatal(err)
				}
				d := 0.0
				for i := range b {
					v := a[i].ToComplex().Sub(b[i].ToComplex())
					d += float64(v.Re)*float64(v.Re) + float64(v.Im)*float64(v.Im)
				}
				if math.Sqrt(d) > bound {
					t.Fatalf("nx=%d mode=%v difference=%g bound=%g", nx, mode, math.Sqrt(d), bound)
				}
			}
		}
	}
}

func sampleNorm5[T Float, S Sample[T, S]](x []S) float64 {
	v := 0.0
	for _, s := range x {
		a := float64(s.Modulus())
		v += a * a
	}
	return math.Sqrt(v)
}

func TestOaconvolveEqualsFftAndDirectOneToFiveBlocks(t *testing.T) {
	overlapEquality5[float64, Real[float64]](t)
	overlapEquality5[float32, Real[float32]](t)
	overlapEquality5[float64, Complex[float64]](t)
	overlapEquality5[float32, Complex[float32]](t)
}

func TestOacorrelateReversedConjugateBits(t *testing.T) {
	x, k := signal5[float64, Complex[float64]](241, 0.37), signal5[float64, Complex[float64]](9, 1.1)
	kr := make([]Complex[float64], len(k))
	for i := range kr {
		kr[i] = k[len(k)-1-i].Conj()
	}
	for _, m := range []Mode{ModeFull, ModeSame, ModeValid} {
		n := must(OutputLen(241, 9, m))
		a, b := make([]Complex[float64], n), make([]Complex[float64], n)
		s := make([]Complex[float64], must(OaScratchLen(241, 9)))
		if _, err := Oacorrelate(x, k, m, a, s); err != nil {
			t.Fatal(err)
		}
		if _, err := Oaconvolve(x, kr, m, b, s); err != nil {
			t.Fatal(err)
		}
		equalSamples5(t, a, b)
	}
}

func TestOaconvolveOacorrelateNonfiniteAndScratchFirst(t *testing.T) {
	for _, f := range []func([]rf, []rf, Mode, []rf, []Complex[float64]) (uint, error){Oaconvolve[float64, rf], Oacorrelate[float64, rf]} {
		for _, kernel := range []bool{false, true} {
			for _, mode := range []Mode{ModeFull, ModeSame, ModeValid} {
				x, k := signal5[float64, rf](241, 0.5), signal5[float64, rf](9, 1.1)
				if kernel {
					k[4].Value = math.Inf(1)
				} else {
					x[120].Value = math.Inf(1)
				}
				n := must(OutputLen(241, 9, mode))
				out := make([]rf, n+1)
				for i := range out {
					out[i].Value = 7
				}
				s := make([]Complex[float64], must(OaScratchLen(241, 9)))
				if _, err := f(x, k, mode, out, s[:len(s)-1]); nameOf(t, err) != "scratch" {
					t.Fatal(err)
				}
				for _, v := range out {
					if v.Value != 7 {
						t.Fatal("write on error")
					}
				}
				if _, err := f(x, k, mode, out, s); err != nil {
					t.Fatal(err)
				}
				for _, v := range out[:n] {
					if !math.IsNaN(v.Value) {
						t.Fatal("expected NaN")
					}
				}
				if out[n].Value != 7 {
					t.Fatal("tail written")
				}
			}
		}
	}
}
