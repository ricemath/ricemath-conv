package conv

import (
	"math"
	"testing"
)

func equalSamples5[T Float, S Sample[T, S]](t *testing.T, a, b []S) {
	t.Helper()
	if len(a) != len(b) {
		t.Fatal("different lengths")
	}
	for i := range a {
		x, y := a[i].ToComplex(), b[i].ToComplex()
		if math.Float64bits(float64(x.Re)) != math.Float64bits(float64(y.Re)) || math.Float64bits(float64(x.Im)) != math.Float64bits(float64(y.Im)) {
			t.Fatalf("sample %d: %v vs %v", i, x, y)
		}
	}
}

func TestConvolveAutoCorrelateAutoReplays(t *testing.T) {
	part5ReplayKinds(t, "convolve_auto", ConvolveAuto[float64, rf], ConvolveAuto[float64, Complex[float64]], ConvolveAuto[float32, Real[float32]], ConvolveAuto[float32, Complex[float32]], Report{Rows: 81, ErrorRows: 5, XRows: 76})
	part5ReplayKinds(t, "correlate_auto", CorrelateAuto[float64, rf], CorrelateAuto[float64, Complex[float64]], CorrelateAuto[float32, Real[float32]], CorrelateAuto[float32, Complex[float32]], Report{Rows: 77, ErrorRows: 5, XRows: 72})
}

func dispatch5[T Float, S Sample[T, S]](t *testing.T) {
	t.Helper()
	for _, sizes := range [][2]int{{9, 3}, {1024, 256}, {1500, 100}} {
		x, k := signal5[T, S](sizes[0], 0.37), signal5[T, S](sizes[1], 0.21)
		for _, mode := range []Mode{ModeFull, ModeSame, ModeValid} {
			for _, corr := range []bool{false, true} {
				n := must(OutputLen(uint(len(x)), uint(len(k)), mode))
				a, b := make([]S, n+1), make([]S, n+1)
				s := make([]Complex[T], must(FftScratchLen(uint(len(x)), uint(len(k)))))
				if _, err := autoRun(x, k, mode, a, s, corr); err != nil {
					t.Fatal(err)
				}
				method := must(ChooseMethod(uint(len(x)), uint(len(k)), isComplex5[T, S](), true))
				if _, err := dispatchRun5(x, k, mode, b, s, method, corr); err != nil {
					t.Fatal(err)
				}
				equalSamples5(t, a, b)
			}
		}
	}
}

func TestConvolveAutoEqualsChosenMethodBitForBit(t *testing.T) {
	dispatch5[float64, Real[float64]](t)
	dispatch5[float32, Real[float32]](t)
	dispatch5[float64, Complex[float64]](t)
	dispatch5[float32, Complex[float32]](t)
}

func TestConvolveAutoCorrelateAutoNonfiniteLocality(t *testing.T) {
	for _, v := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
		for _, kernel := range []bool{false, true} {
			for _, corr := range []bool{false, true} {
				x, k := signal5[float64, rf](1024, 0.37), signal5[float64, rf](256, 0.21)
				if kernel {
					k[128].Value = v
				} else {
					x[512].Value = v
				}
				for _, mode := range []Mode{ModeFull, ModeSame, ModeValid} {
					n := must(OutputLen(1024, 256, mode))
					a, b := make([]rf, n), make([]rf, n)
					s := make([]Complex[float64], must(FftScratchLen(1024, 256)))
					if _, err := autoRun(x, k, mode, a, s, corr); err != nil {
						t.Fatal(err)
					}
					if _, err := directRun[float64](x, k, mode, b, corr); err != nil {
						t.Fatal(err)
					}
					equalSamples5(t, a, b)
					if mode == ModeFull && !a[0].IsFinite() {
						t.Fatal("nonfinite escaped its support")
					}
				}
			}
		}
	}
}

func TestConvolveAutoCorrelateAutoInputCheckOrder(t *testing.T) {
	for _, f := range []func([]rf, []rf, Mode, []rf, []Complex[float64]) (uint, error){ConvolveAuto[float64, rf], CorrelateAuto[float64, rf]} {
		for _, c := range []struct {
			x, k []rf
			m    Mode
			n    int
			name string
		}{
			{nil, nil, ModeFull, 0, "x"}, {reals(1), nil, ModeFull, 0, "k"}, {reals(1), reals(1, 2), ModeValid, 0, "k"}, {reals(1), reals(1), ModeFull, 0, "out"}, {reals(1), reals(1), ModeFull, 1, "scratch"}, {reals(math.NaN()), reals(1), ModeFull, 1, "scratch"},
		} {
			out := reals(7)
			if _, err := f(c.x, c.k, c.m, out[:c.n], nil); nameOf(t, err) != c.name {
				t.Fatal(err)
			}
			if out[0].Value != 7 {
				t.Fatal("write on error")
			}
		}
	}
}

func TestConvolveBatchCorrelateBatchAndAxisLayout(t *testing.T) {
	x, k := signal5[float64, rf](12, 0.37), reals(0.5, -0.25)
	for _, corr := range []bool{false, true} {
		for _, mode := range []Mode{ModeFull, ModeSame, ModeValid} {
			for axis := 0; axis < 2; axis++ {
				shape := [2]int{3, 4}
				n, other := shape[axis], shape[1-axis]
				m := int(must(OutputLen(uint(n), 2, mode)))
				out := make([]rf, m*other+1)
				out[len(out)-1].Value = 7
				s := make([]Complex[float64], must(FftScratchLen(uint(n), 2)))
				lane := make([]rf, n+m)
				if _, err := axisRun5(x, shape, axis, k, mode, out, s, lane, corr); err != nil {
					t.Fatal(err)
				}
				flat := make([]rf, len(x))
				for j := 0; j < other; j++ {
					for i := 0; i < n; i++ {
						index := j*n + i
						if axis == 0 {
							index = i*other + j
						}
						flat[j*n+i] = x[index]
					}
				}
				lens := make([]int, other)
				for i := range lens {
					lens[i] = n
				}
				batch := make([]rf, m*other)
				if _, err := batchRun5(flat, lens, k, mode, batch, s, corr); err != nil {
					t.Fatal(err)
				}
				for j := 0; j < other; j++ {
					for i := 0; i < m; i++ {
						index := j*m + i
						if axis == 0 {
							index = i*other + j
						}
						equalSamples5(t, out[index:index+1], batch[j*m+i:j*m+i+1])
					}
				}
				if out[len(out)-1].Value != 7 {
					t.Fatal("tail written")
				}
			}
		}
	}
}
