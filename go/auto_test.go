package conv

import (
	"math"
	"path/filepath"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-conv-rust/go/internal/fixture"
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

func lanes5[T Float, S Sample[T, S]](x []S, n, other int, column bool) [][]S {
	out := make([][]S, other)
	for j := range out {
		out[j] = make([]S, n)
		for i := range n {
			index := j*n + i
			if column {
				index = i*other + j
			}
			out[j][i] = x[index]
		}
	}
	return out
}

func layoutReplay5[T Float, S Sample[T, S]](t *testing.T, f []string, axis bool, rep *Report) {
	t.Helper()
	fields := append([]string{}, f[:13]...)
	fields[10] = "-"
	fields[11] = "-"
	r := floatRowOf(fields)
	cplx := r.kind == "c"
	x, k := samplesOf[T, S](r.x, cplx), samplesOf[T, S](r.k, cplx)
	var zero S
	one := zero.FromComplex(NewComplex(T(1), T(0)))
	out := make([]S, r.out+1)
	for i := range out {
		out[i] = one
	}
	lens := []int{}
	shape := [2]int{}
	a, maxLen := 0, 1
	if axis {
		shape = [2]int{int(usizeOf(f[13])), int(usizeOf(f[14]))}
		a = int(usizeOf(f[15]))
		maxLen = max(1, min(40, shape[min(max(a, 0), 1)]))
	} else {
		for _, v := range strings.Split(f[13], ",") {
			if v != "empty" {
				n := int(usizeOf(v))
				lens = append(lens, n)
				maxLen = max(maxLen, n)
			}
		}
	}
	need, e := FftScratchLen(uint(maxLen), uint(max(1, len(k))))
	if e != nil {
		need = 2
	}
	if r.param == "short" || r.param == "scratch" {
		need--
	}
	scratch := make([]Complex[T], need)
	lane := make([]S, 128)
	if r.param == "lane" {
		lane = lane[:1]
	}
	for i := range lane {
		lane[i] = one
	}
	before := append([]S{}, lane...)
	corr := strings.HasPrefix(r.function, "correlate")
	var n uint
	if axis {
		call := ConvolveAxis[T, S]
		if corr {
			call = CorrelateAxis[T, S]
		}
		n, e = call(x, shape, a, k, modeOf(r.mode), out[:r.out], scratch, lane)
	} else {
		call := ConvolveBatch[T, S]
		if corr {
			call = CorrelateBatch[T, S]
		}
		n, e = call(x, lens, k, modeOf(r.mode), out[:r.out], scratch)
	}
	layoutExpect5(t, f, r, axis, shape, a, lens, len(k), out, scratch, lane, before, one, n, e, rep)
}

func layoutExpect5[T Float, S Sample[T, S]](t *testing.T, f []string, r floatRow, axis bool, shape [2]int, a int, lens []int, nk int, out []S, scratch []Complex[T], lane, before []S, one S, n uint, e error, rep *Report) {
	t.Helper()
	rep.Rows++
	if r.err != "" {
		rep.ErrorRows++
		if !errorMatches(r.err, e) {
			t.Fatalf("%s %s: %v want %s", r.function, r.caseName, e, r.err)
		}
		for _, v := range out {
			equalSamples5(t, []S{v}, []S{one})
		}
		equalSamples5(t, lane, before)
		for _, v := range scratch {
			if v.Re != 0 || v.Im != 0 {
				t.Fatal("scratch written on error")
			}
		}
		return
	}
	if e != nil || n != r.out {
		t.Fatalf("%s %s: %d %v", r.function, r.caseName, n, e)
	}
	equalSamples5(t, out[n:], []S{one})
	oracle, xr := samplesOf[T, S](r.o, r.kind == "c"), samplesOf[T, S](r.xr, r.kind == "c")
	outputs, oracles, externals := [][]S{}, [][]S{}, [][]S{}
	if axis {
		m := int(must(OutputLen(uint(shape[a]), uint(nk), modeOf(r.mode))))
		outputs = lanes5(out[:n], m, shape[1-a], a == 0)
		oracles = lanes5(oracle, m, shape[1-a], a == 0)
		externals = lanes5(xr, m, shape[1-a], a == 0)
	} else {
		offset := 0
		for _, length := range lens {
			m := int(must(OutputLen(uint(length), uint(nk), modeOf(r.mode))))
			outputs = append(outputs, out[offset:offset+m])
			oracles = append(oracles, oracle[offset:offset+m])
			externals = append(externals, xr[offset:offset+m])
			offset += m
		}
	}
	tols, scales := strings.Split(f[10], ";"), strings.Split(f[11], ";")
	for j, y := range outputs {
		tol, factor, _ := strings.Cut(tols[j], ":")
		row := floatRow{kind: r.kind, o: flatten5(oracles[j]), xr: flatten5(externals[j]), hasXr: true, tol: tol, factor: num(factor), scale: list(scales[j])}
		if allNanXr(row) {
			row.hasXr = false
		}
		var laneReport Report
		if failures := floatChecks[T](row, outputsOf[T](y), &laneReport, r.function+" "+r.caseName); len(failures) > 0 {
			t.Fatal(failures)
		}
	}
	rep.XRows++
}

func flatten5[T Float, S Sample[T, S]](x []S) []float64 {
	out := make([]float64, 0, 2*len(x))
	for _, v := range x {
		z := v.ToComplex()
		out = append(out, float64(z.Re))
		if isComplex5[T, S]() {
			out = append(out, float64(z.Im))
		}
	}
	return out
}

func TestConvolveBatchCorrelateBatchConvolveAxisCorrelateAxisFixtures(t *testing.T) {
	for _, axis := range []bool{false, true} {
		for _, small := range []bool{false, true} {
			name := "batch"
			if axis {
				name = "axis"
			}
			if small {
				name += "_f32"
			}
			name += ".tsv"
			tab := must(fixture.Read(filepath.Join("..", "tests", "data", name)))
			rep := Report{}
			for _, f := range append([][]string{tab.Columns}, tab.Rows...) {
				if small {
					if f[2] == "c" {
						layoutReplay5[float32, Complex[float32]](t, f, axis, &rep)
					} else {
						layoutReplay5[float32, Real[float32]](t, f, axis, &rep)
					}
				} else {
					if f[2] == "c" {
						layoutReplay5[float64, Complex[float64]](t, f, axis, &rep)
					} else {
						layoutReplay5[float64, Real[float64]](t, f, axis, &rep)
					}
				}
			}
			t.Logf("%s: %+v", name, rep)
			want := 30
			if axis {
				want = 16
			}
			if rep.Rows != want || rep.XRows == 0 || rep.ErrorRows == 0 {
				t.Fatal(rep)
			}
		}
	}
}
